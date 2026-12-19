use std::rc::Rc;

use building_types::QueryResult;
use files::FileId;
use indexing::TypeItemId;
use smol_str::SmolStr;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::canonical::{CanonicalConstraint, CanonicalConstraintId};
use crate::core::constraint::matching;
use crate::core::{ApplicationArgument, RowField, Type, TypeId, normalise};
use crate::error::ServiceErrorKind;
use crate::state::CheckState;

use super::{CompilerMatch, CompilerResolution, RowView, extract_services, intern_symbol};

pub enum ServiceKey {
    Known(SmolStr),
    Stuck { stuck: Vec<u32>, skolem: bool },
    Invalid,
}

pub fn service_key<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    service: TypeId,
) -> QueryResult<ServiceKey>
where
    Q: ExternalQueries,
{
    let mut head = normalise::expand(state, context, service)?;
    loop {
        match *context.lookup_type(head) {
            Type::Application(function, _)
            | Type::KindApplication(function, _)
            | Type::Kinded(function, _) => head = normalise::expand(state, context, function)?,
            Type::Constructor(file_id, type_id) if head != context.prim.record => {
                return Ok(ServiceKey::Known(constructor_key(context, file_id, type_id)?.into()));
            }
            Type::Unification(unification) => {
                return Ok(ServiceKey::Stuck { stuck: vec![unification], skolem: false });
            }
            Type::Rigid(..) => return Ok(ServiceKey::Stuck { stuck: Vec::new(), skolem: true }),
            _ => return Ok(ServiceKey::Invalid),
        }
    }
}

fn tail_stuck<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    tail: TypeId,
) -> QueryResult<CompilerMatch>
where
    Q: ExternalQueries,
{
    let tail = normalise::expand(state, context, tail)?;
    Ok(match *context.lookup_type(tail) {
        Type::Unification(unification) => {
            CompilerMatch::Stuck { stuck: vec![unification], skolem: false }
        }
        _ => CompilerMatch::Stuck { stuck: Vec::new(), skolem: true },
    })
}

fn unnamed<Q>(context: &CheckContext<Q>, service: TypeId, outputs: &[TypeId]) -> CompilerMatch
where
    Q: ExternalQueries,
{
    let unknown = context.unknown("unnamed service");
    let unifications = outputs.iter().map(|&output| (output, unknown)).collect();
    let kind = ServiceErrorKind::UnnamedService { service };
    let resolution = CompilerResolution::Failure(kind.into());
    CompilerMatch::Match { unifications, constraints: Vec::new(), resolution }
}

fn delegate(
    state: &mut CheckState,
    context: &CheckContext<impl ExternalQueries>,
    class: TypeItemId,
    arguments: [TypeId; 2],
) -> CanonicalConstraintId {
    let arguments = arguments.map(ApplicationArgument::Type);
    state.canonicals.intern(CanonicalConstraint {
        file_id: context.iris_effect.file_id,
        type_id: class,
        arguments: Rc::from(arguments),
    })
}

fn member<'a>(view: &'a RowView, key: &str) -> Option<&'a RowField> {
    view.fields().iter().find(|field| field.label == key)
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

    let key = match service_key(state, context, service)? {
        ServiceKey::Known(key) => key,
        ServiceKey::Stuck { stuck, skolem } => {
            return Ok(Some(CompilerMatch::Stuck { stuck, skolem }));
        }
        ServiceKey::Invalid => return Ok(Some(unnamed(context, service, &[]))),
    };

    let view = extract_services(state, context, services)?;

    if let Some(field) = member(&view, &key) {
        let unifications = vec![(service, field.id)];
        let resolution = CompilerResolution::Synthesized;
        return Ok(Some(CompilerMatch::Match {
            unifications,
            constraints: Vec::new(),
            resolution,
        }));
    }

    Ok(Some(match view {
        RowView::Closed { .. } => {
            let kind = ServiceErrorKind::ServiceNotDeclared { service, services };
            CompilerMatch::resolved(CompilerResolution::Failure(kind.into()))
        }
        RowView::EmptyOpen { tail } => tail_stuck(state, context, tail)?,
        RowView::Open { tail, .. } => {
            let delegated = delegate(state, context, context.iris_effect.has, [service, tail]);
            CompilerMatch::resolved(CompilerResolution::Delegated(delegated))
        }
    }))
}

pub fn has_evidence<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    service: TypeId,
) -> QueryResult<SmolStr>
where
    Q: ExternalQueries,
{
    let ServiceKey::Known(key) = service_key(state, context, service)? else {
        unreachable!("invariant violated: solved Has constraint has no service key");
    };
    Ok(key)
}

pub fn match_fresh<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    arguments: &[TypeId],
) -> QueryResult<Option<CompilerMatch>>
where
    Q: ExternalQueries,
{
    let &[service, services] = arguments else { return Ok(None) };

    let key = match service_key(state, context, service)? {
        ServiceKey::Known(key) => key,
        ServiceKey::Stuck { stuck, skolem } => {
            return Ok(Some(CompilerMatch::Stuck { stuck, skolem }));
        }
        ServiceKey::Invalid => return Ok(Some(unnamed(context, service, &[]))),
    };

    let view = extract_services(state, context, services)?;

    if let Some(field) = member(&view, &key) {
        let provided = field.id;
        let kind = ServiceErrorKind::ServiceAlreadyProvided { services, service, provided };
        return Ok(Some(CompilerMatch::resolved(CompilerResolution::Failure(kind.into()))));
    }

    Ok(Some(match view {
        RowView::Closed { .. } => CompilerMatch::resolved(CompilerResolution::Trivial),
        RowView::EmptyOpen { tail } => tail_stuck(state, context, tail)?,
        RowView::Open { tail, .. } => {
            let delegated = delegate(state, context, context.iris_effect.fresh, [service, tail]);
            CompilerMatch::resolved(CompilerResolution::Delegated(delegated))
        }
    }))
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

    let RowView::Closed { fields: added_fields } = extract_services(state, context, added)? else {
        let blocking = matching::blocking_constraint(state, context, &[added])?;
        return Ok(Some(CompilerMatch::from_instance(blocking, CompilerResolution::Trivial)));
    };

    let services_view = extract_services(state, context, services)?;

    let provided = added_fields.iter().find_map(|field| {
        member(&services_view, &field.label).map(|provided| (field.id, provided.id))
    });
    let fresh = added_fields.iter().filter(|field| member(&services_view, &field.label).is_none());
    let fields = fresh.chain(services_view.fields()).cloned();
    let result = context.intern_services(fields, services_view.tail());
    let unifications = vec![(extended, result)];

    if let Some((service, provided)) = provided {
        let kind = ServiceErrorKind::ServiceAlreadyProvided { services, service, provided };
        let resolution = CompilerResolution::Failure(kind.into());
        return Ok(Some(CompilerMatch::Match {
            unifications,
            constraints: Vec::new(),
            resolution,
        }));
    }

    let constraints = match services_view.tail() {
        Some(tail) => {
            let constraints = added_fields
                .iter()
                .map(|field| delegate(state, context, context.iris_effect.fresh, [field.id, tail]));
            constraints.collect()
        }
        None => Vec::new(),
    };

    let resolution = CompilerResolution::Trivial;
    Ok(Some(CompilerMatch::Match { unifications, constraints, resolution }))
}

pub fn match_subset<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    arguments: &[TypeId],
) -> QueryResult<Option<CompilerMatch>>
where
    Q: ExternalQueries,
{
    let &[subset, services] = arguments else { return Ok(None) };

    let RowView::Closed { fields } = extract_services(state, context, subset)? else {
        let blocking = matching::blocking_constraint(state, context, &[subset])?;
        return Ok(Some(CompilerMatch::from_instance(blocking, CompilerResolution::Trivial)));
    };

    let constraints = fields
        .iter()
        .map(|field| delegate(state, context, context.iris_effect.has, [field.id, services]))
        .collect();

    let resolution = CompilerResolution::Trivial;
    Ok(Some(CompilerMatch::Match { unifications: Vec::new(), constraints, resolution }))
}

pub fn match_singleton<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    arguments: &[TypeId],
) -> QueryResult<Option<CompilerMatch>>
where
    Q: ExternalQueries,
{
    let &[service, services] = arguments else { return Ok(None) };

    Ok(Some(match service_key(state, context, service)? {
        ServiceKey::Known(label) => {
            let singleton = context.intern_services([RowField { label, id: service }], None);
            let unifications = vec![(services, singleton)];
            let resolution = CompilerResolution::Trivial;
            CompilerMatch::Match { unifications, constraints: Vec::new(), resolution }
        }
        ServiceKey::Stuck { stuck, skolem } => CompilerMatch::Stuck { stuck, skolem },
        ServiceKey::Invalid => unnamed(context, service, &[services]),
    }))
}

pub fn match_service_key<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    arguments: &[TypeId],
) -> QueryResult<Option<CompilerMatch>>
where
    Q: ExternalQueries,
{
    let &[service, key] = arguments else { return Ok(None) };

    Ok(Some(match service_key(state, context, service)? {
        ServiceKey::Known(name) => {
            let unifications = vec![(key, intern_symbol(context, &name))];
            let resolution = CompilerResolution::Trivial;
            CompilerMatch::Match { unifications, constraints: Vec::new(), resolution }
        }
        ServiceKey::Stuck { stuck, skolem } => CompilerMatch::Stuck { stuck, skolem },
        ServiceKey::Invalid => unnamed(context, service, &[key]),
    }))
}

pub fn constructor_key<Q>(
    context: &CheckContext<Q>,
    file_id: FileId,
    type_id: TypeItemId,
) -> QueryResult<String>
where
    Q: ExternalQueries,
{
    let indexed = context.queries.indexed(file_id)?;
    let name = indexed.items[type_id].name.as_deref().unwrap_or("<Unknown>");
    let content = context.queries.content(file_id)?;
    let (parsed, _) = context.queries.parsed(file_id)?;
    Ok(match parsed.module_name(&content) {
        Some(module) => format!("{module}.{name}"),
        None => name.to_string(),
    })
}
