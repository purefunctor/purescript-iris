use std::rc::Rc;

use building_types::QueryResult;
use files::FileId;
use indexing::TypeItemId;
use smol_str::SmolStr;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::canonical::{CanonicalConstraint, CanonicalConstraintId};
use crate::core::constraint::matching;
use crate::core::pretty::services_in_display_order;
use crate::core::{ApplicationArgument, ServiceMember, Type, TypeId, normalise, toolkit};
use crate::error::ServiceErrorKind;
use crate::state::CheckState;

use super::{CompilerMatch, CompilerResolution, intern_symbol, recursively_normalise};

enum ServiceKey {
    Known((FileId, TypeItemId)),
    Stuck { stuck: Vec<u32>, skolem: bool },
    Invalid,
}

fn service_key<Q>(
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
                return Ok(ServiceKey::Known((file_id, type_id)));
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

struct ServiceView<'a> {
    members: &'a [ServiceMember],
    tail: Option<TypeId>,
}

impl ServiceView<'_> {
    fn member(&self, constructor: (FileId, TypeItemId)) -> Option<TypeId> {
        let index = self.members.partition_point(|member| member.constructor < constructor);
        let member = self.members.get(index)?;
        (member.constructor == constructor).then_some(member.service)
    }
}

fn extract_services<'a, Q>(
    state: &mut CheckState,
    context: &'a CheckContext<Q>,
    id: TypeId,
) -> QueryResult<ServiceView<'a>>
where
    Q: ExternalQueries,
{
    let id = recursively_normalise(state, context, id)?;
    Ok(if let Type::Services(id) = *context.lookup_type(id) {
        let set = context.lookup_service_set(id);
        ServiceView { members: &set.members, tail: set.tail }
    } else {
        ServiceView { members: &[], tail: Some(id) }
    })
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

    if let Some(provided) = view.member(key) {
        let unifications = vec![(service, provided)];
        let resolution = CompilerResolution::Synthesized;
        return Ok(Some(CompilerMatch::Match {
            unifications,
            constraints: Vec::new(),
            resolution,
        }));
    }

    Ok(Some(match view.tail {
        None => {
            let kind = ServiceErrorKind::ServiceNotDeclared { service, services };
            CompilerMatch::resolved(CompilerResolution::Failure(kind.into()))
        }
        Some(tail) if view.members.is_empty() => tail_stuck(state, context, tail)?,
        Some(tail) => {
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
    toolkit::service_name(context.queries, key)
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

    if let Some(provided) = view.member(key) {
        let kind = ServiceErrorKind::ServiceAlreadyProvided { services, service, provided };
        return Ok(Some(CompilerMatch::resolved(CompilerResolution::Failure(kind.into()))));
    }

    Ok(Some(match view.tail {
        None => CompilerMatch::resolved(CompilerResolution::Trivial),
        Some(tail) if view.members.is_empty() => tail_stuck(state, context, tail)?,
        Some(tail) => {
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

    let ServiceView { members, tail: None } = extract_services(state, context, added)? else {
        let blocking = matching::blocking_constraint(state, context, &[added])?;
        return Ok(Some(CompilerMatch::from_instance(blocking, CompilerResolution::Trivial)));
    };

    let view = extract_services(state, context, services)?;

    let provided = members.iter().find_map(|member| {
        view.member(member.constructor).map(|provided| (member.service, provided))
    });
    let fresh = members.iter().filter(|member| view.member(member.constructor).is_none());
    let result = context.intern_services(fresh.chain(view.members).copied(), view.tail);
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

    let constraints = match view.tail {
        Some(tail) => {
            let services = services_in_display_order(context.queries, members)?;
            let constraints = services.into_iter().map(|service| {
                delegate(state, context, context.iris_effect.fresh, [service, tail])
            });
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

    let ServiceView { members, tail: None } = extract_services(state, context, subset)? else {
        let blocking = matching::blocking_constraint(state, context, &[subset])?;
        return Ok(Some(CompilerMatch::from_instance(blocking, CompilerResolution::Trivial)));
    };

    let constraints = services_in_display_order(context.queries, members)?
        .into_iter()
        .map(|service| delegate(state, context, context.iris_effect.has, [service, services]))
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
        ServiceKey::Known(constructor) => {
            let singleton = context.intern_services([ServiceMember { constructor, service }], None);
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
        ServiceKey::Known(constructor) => {
            let name = toolkit::service_name(context.queries, constructor)?;
            let unifications = vec![(key, intern_symbol(context, &name))];
            let resolution = CompilerResolution::Trivial;
            CompilerMatch::Match { unifications, constraints: Vec::new(), resolution }
        }
        ServiceKey::Stuck { stuck, skolem } => CompilerMatch::Stuck { stuck, skolem },
        ServiceKey::Invalid => unnamed(context, service, &[key]),
    }))
}
