use std::rc::Rc;

use building_types::QueryResult;
use itertools::Itertools;
use smol_str::SmolStr;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::canonical::{CanonicalConstraint, CanonicalConstraintId};
use crate::core::constraint::matching::{self, MatchType};
use crate::core::{ApplicationArgument, RowField, Type, TypeId, normalise};
use crate::error::{ErrorKind, ServiceErrorKind};
use crate::state::CheckState;

use super::{CompilerMatch, CompilerResolution, RowView, extract_row, intern_symbol};

pub enum ServiceSelection {
    Unique(SmolStr),
    Missing,
    Shadowed { role: SmolStr, visible: TypeId },
    Ambiguous(Vec<SmolStr>),
    Delegated { tail: TypeId, labels: Vec<SmolStr> },
    Stuck { stuck: Vec<u32>, skolem: bool },
}

pub fn select_service<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    service: TypeId,
    services: TypeId,
) -> QueryResult<Option<ServiceSelection>>
where
    Q: ExternalQueries,
{
    let Some(row) = extract_row(state, context, services)? else {
        return Ok(None);
    };

    let mut roles = Vec::new();
    let mut labels = Vec::new();
    let mut shadowed = None;
    let mut stuck = Vec::new();
    let mut skolem = false;
    let mut current: Option<&RowField> = None;

    for field in row.fields() {
        if let Some(visible) = current
            && visible.label == field.label
        {
            if shadowed.is_none()
                && let MatchType::Match { .. } =
                    matching::types_equal(state, context, service, field.id)?
            {
                shadowed = Some((SmolStr::clone(&field.label), visible.id));
            }
            continue;
        }
        current = Some(field);
        labels.push(SmolStr::clone(&field.label));
        match matching::types_equal(state, context, service, field.id)? {
            MatchType::Match { .. } => roles.push(SmolStr::clone(&field.label)),
            MatchType::Stuck { stuck: field_stuck, skolem: field_skolem } => {
                stuck.extend(field_stuck);
                skolem |= field_skolem;
            }
            MatchType::Apart => (),
        }
    }

    if roles.len() > 1 {
        return Ok(Some(ServiceSelection::Ambiguous(roles)));
    }

    if !stuck.is_empty() || skolem {
        return Ok(Some(ServiceSelection::Stuck { stuck, skolem }));
    }

    if let Some(role) = roles.pop() {
        return Ok(Some(ServiceSelection::Unique(role)));
    }

    let Some(tail) = row.tail() else {
        return Ok(Some(match shadowed {
            Some((role, visible)) => ServiceSelection::Shadowed { role, visible },
            None => ServiceSelection::Missing,
        }));
    };

    if !labels.is_empty() {
        return Ok(Some(ServiceSelection::Delegated { tail, labels }));
    }

    let tail = normalise::expand(state, context, tail)?;
    Ok(Some(match *context.lookup_type(tail) {
        Type::Unification(unification) => {
            ServiceSelection::Stuck { stuck: vec![unification], skolem: false }
        }
        _ => ServiceSelection::Stuck { stuck: Vec::new(), skolem: true },
    }))
}

pub fn match_has<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    arguments: &[TypeId],
) -> QueryResult<Option<CompilerMatch>>
where
    Q: ExternalQueries,
{
    let &[service, services] = arguments else { return Ok(None) };

    let Some(selection) = select_service(state, context, service, services)? else {
        return Ok(None);
    };

    let resolution = match selection {
        ServiceSelection::Unique(_) => CompilerResolution::Synthesized,
        ServiceSelection::Missing => CompilerResolution::Failure(
            ServiceErrorKind::ServiceNotDeclared { service, services }.into(),
        ),
        ServiceSelection::Shadowed { role, visible } => CompilerResolution::Failure(
            ServiceErrorKind::ShadowedService { service, services, role, visible }.into(),
        ),
        ServiceSelection::Ambiguous(roles) => {
            let roles = roles.into();
            CompilerResolution::Failure(
                ServiceErrorKind::AmbiguousService { service, services, roles }.into(),
            )
        }
        ServiceSelection::Delegated { tail, labels } => {
            let arguments = [ApplicationArgument::Type(service), ApplicationArgument::Type(tail)];
            let delegate = state.canonicals.intern(CanonicalConstraint {
                file_id: context.iris_effect.file_id,
                type_id: context.iris_effect.has,
                arguments: Rc::from(arguments),
            });
            let constraints = labels.iter().map(|label| lacks(state, context, label, tail));
            let constraints = constraints.collect();
            let resolution = CompilerResolution::Delegated(delegate);
            return Ok(Some(CompilerMatch::Match {
                unifications: Vec::new(),
                constraints,
                resolution,
            }));
        }
        ServiceSelection::Stuck { stuck, skolem } => {
            return Ok(Some(CompilerMatch::Stuck { stuck, skolem }));
        }
    };

    Ok(Some(CompilerMatch::resolved(resolution)))
}

pub fn match_extend<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    arguments: &[TypeId],
) -> QueryResult<Option<CompilerMatch>>
where
    Q: ExternalQueries,
{
    let &[services, added, extended] = arguments else { return Ok(None) };

    let Some(added_row) = extract_row(state, context, added)? else {
        return Ok(None);
    };
    let RowView::Closed { fields: added_fields } = added_row else {
        let blocking = matching::blocking_constraint(state, context, &[added])?;
        return Ok(Some(CompilerMatch::from_instance(blocking, CompilerResolution::Trivial)));
    };

    let Some(services_row) = extract_row(state, context, services)? else {
        return Ok(None);
    };

    let fields = added_fields.iter().chain(services_row.fields()).cloned();
    let result = context.intern_row(fields, services_row.tail());
    let unifications = vec![(extended, result)];

    let failure = extend_failure(state, context, services, &services_row, added, &added_fields)?;
    let (constraints, resolution) = match (failure, services_row.tail()) {
        (Some(failure), _) => (Vec::new(), CompilerResolution::Failure(failure)),
        (None, Some(tail)) => {
            let constraints = added_fields.iter();
            let constraints = constraints.map(|field| lacks(state, context, &field.label, tail));
            (constraints.collect(), CompilerResolution::Trivial)
        }
        (None, None) => (Vec::new(), CompilerResolution::Trivial),
    };

    Ok(Some(CompilerMatch::Match { unifications, constraints, resolution }))
}

fn extend_failure<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    services: TypeId,
    services_row: &RowView,
    added: TypeId,
    added_fields: &[RowField],
) -> QueryResult<Option<ErrorKind>>
where
    Q: ExternalQueries,
{
    let visible = services_row.fields().iter().dedup_by(|left, right| left.label == right.label);
    let visible = visible.map(|field| (field, services)).collect_vec();

    for (index, field) in added_fields.iter().enumerate() {
        let earlier = added_fields.iter().take(index).map(|field| (field, added));
        let earlier = visible.iter().copied().chain(earlier);
        for (provided, services) in earlier {
            if provided.label == field.label {
                let role = SmolStr::clone(&field.label);
                let kind = ServiceErrorKind::ServiceAlreadyProvided {
                    services,
                    role,
                    provided: provided.id,
                };
                return Ok(Some(kind.into()));
            }
            if let MatchType::Match { .. } =
                matching::types_equal(state, context, field.id, provided.id)?
            {
                let roles = [SmolStr::clone(&provided.label), SmolStr::clone(&field.label)];
                let service = field.id;
                let kind =
                    ServiceErrorKind::AmbiguousService { service, services, roles: roles.into() };
                return Ok(Some(kind.into()));
            }
        }
    }

    Ok(None)
}

fn lacks<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    label: &SmolStr,
    tail: TypeId,
) -> CanonicalConstraintId
where
    Q: ExternalQueries,
{
    let arguments = [
        ApplicationArgument::Kind(context.prim.t),
        ApplicationArgument::Type(intern_symbol(context, label)),
        ApplicationArgument::Type(tail),
    ];
    state.canonicals.intern(CanonicalConstraint {
        file_id: context.prim_row.file_id,
        type_id: context.prim_row.lacks,
        arguments: Rc::from(arguments),
    })
}
