use building_types::QueryResult;
use files::FileId;
use indexing::TypeItemId;
use rustc_hash::FxHashSet;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::{CanonicalConstraintId, ConstraintInScope, canonical, matching};
use crate::core::fold::{FoldAction, TypeFold, fold_type};
use crate::core::walk::{TypeWalker, WalkAction, walk_type};
use crate::core::{Type, TypeId, normalise, toolkit};
use crate::error::{ErrorCrumb, ServiceBundleErrorKind};
use crate::source::synonym;
use crate::state::CheckState;

pub fn bundle_members<Q>(context: &CheckContext<Q>, id: TypeId) -> Option<[TypeId; 2]>
where
    Q: ExternalQueries,
{
    let Type::Application(function, right) = *context.lookup_type(id) else {
        return None;
    };
    let Type::Application(constructor, left) = *context.lookup_type(function) else {
        return None;
    };
    (constructor == context.iris_effect.bundle).then_some([left, right])
}

fn written_application<Q>(context: &CheckContext<Q>, mut id: TypeId) -> (TypeId, Vec<TypeId>)
where
    Q: ExternalQueries,
{
    let mut arguments = vec![];
    loop {
        match *context.lookup_type(id) {
            Type::Application(function, argument) => {
                arguments.push(argument);
                id = function;
            }
            Type::KindApplication(function, _) => id = function,
            _ => break,
        }
    }
    arguments.reverse();
    (id, arguments)
}

fn is_has<Q>(context: &CheckContext<Q>, id: TypeId) -> bool
where
    Q: ExternalQueries,
{
    *context.lookup_type(id)
        == Type::Constructor(context.iris_effect.file_id, context.iris_effect.has)
}

fn is_variable<Q>(context: &CheckContext<Q>, id: TypeId) -> bool
where
    Q: ExternalQueries,
{
    matches!(context.lookup_type(id), Type::Rigid(..) | Type::Unification(_) | Type::Free(_))
}

fn contains_bundle<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    struct ContainsBundle {
        contains: bool,
        synonyms: FxHashSet<(FileId, TypeItemId)>,
    }

    impl TypeWalker for ContainsBundle {
        fn visit<Q: ExternalQueries>(
            &mut self,
            state: &mut CheckState,
            context: &CheckContext<Q>,
            id: TypeId,
            t: &Type,
        ) -> QueryResult<WalkAction> {
            match *t {
                Type::Constructor(..) if id == context.iris_effect.bundle => self.contains = true,
                Type::Synonym(file_id, type_id) if self.synonyms.insert((file_id, type_id)) => {
                    let synonym = toolkit::lookup_file_synonym(state, context, file_id, type_id)?;
                    if let Some(synonym) = synonym {
                        walk_type(state, context, synonym.expansion, self)?;
                    }
                }
                _ => (),
            }

            if self.contains { Ok(WalkAction::Break) } else { Ok(WalkAction::Continue) }
        }
    }

    let mut walker = ContainsBundle { contains: false, synonyms: FxHashSet::default() };
    walk_type(state, context, id, &mut walker)?;
    Ok(walker.contains)
}

fn expand<Q>(state: &mut CheckState, context: &CheckContext<Q>, id: TypeId) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    if let Type::Synonym(file_id, type_id) =
        *context.lookup_type(written_application(context, id).0)
        && synonym::is_recursive_synonym(context, file_id, type_id)?
    {
        return Ok(id);
    }
    normalise::expand(state, context, id)
}

fn flatten<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    service: TypeId,
) -> QueryResult<Vec<TypeId>>
where
    Q: ExternalQueries,
{
    let expanded = expand(state, context, service)?;
    if bundle_members(context, expanded).is_none() {
        return Ok(Vec::new());
    }

    let mut pending = vec![(service, vec![])];
    let mut members = Vec::new();

    while let Some((service, mut origins)) = pending.pop() {
        let expanded = expand(state, context, service)?;
        if let Some([left, right]) = bundle_members(context, expanded) {
            if expanded != service {
                origins.push(written_application(context, service).0);
            }
            pending.push((right, origins.clone()));
            pending.push((left, origins));
            continue;
        }

        let member = origins
            .into_iter()
            .rfold(service, |member, origin| context.intern_constraint_origin(member, origin));
        members.push(member);
    }

    Ok(members)
}

pub(crate) fn bundle<Q>(
    context: &CheckContext<Q>,
    members: impl DoubleEndedIterator<Item = TypeId>,
) -> TypeId
where
    Q: ExternalQueries,
{
    let bundle = members.rev().reduce(|right, left| {
        let function = context.intern_application(context.iris_effect.bundle, left);
        context.intern_application(function, right)
    });
    bundle.expect("invariant violated: empty service group")
}

pub(crate) fn deduplicate<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let (has, arguments) = toolkit::extract_type_application(state, context, constraint)?;
    let &[service, services] = arguments.as_slice() else { return Ok(constraint) };
    if !is_has(context, has) {
        return Ok(constraint);
    }

    let members = flatten(state, context, service)?;
    let count = members.len();
    let mut unique = Vec::new();

    'members: for member in members {
        if is_variable(context, expand(state, context, member)?) {
            return Ok(constraint);
        }
        for &previous in &unique {
            if matching::types_equal(state, context, previous, member)?.is_match() {
                continue 'members;
            }
        }
        unique.push(member);
    }

    if unique.len() == count {
        return Ok(constraint);
    }

    let function = context.intern_application(has, bundle(context, unique.into_iter()));
    Ok(context.intern_application(function, services))
}

pub(super) fn arguments<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    constraint: CanonicalConstraintId,
) -> Option<[TypeId; 2]>
where
    Q: ExternalQueries,
{
    let class = &state.canonicals[constraint];
    if (class.file_id, class.type_id) != (context.iris_effect.file_id, context.iris_effect.has) {
        return None;
    }
    class.expect_type_arguments()
}

pub(super) fn collect_origins<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: &mut ConstraintInScope,
) where
    Q: ExternalQueries,
{
    let Some([mut service, services]) = arguments(state, context, constraint.key.wanted) else {
        return;
    };
    if !matches!(context.lookup_type(service), Type::ConstraintOrigin(..)) {
        return;
    }

    let mut crumbs = constraint.evidence.crumbs.to_vec();
    while let Type::ConstraintOrigin(inner, origin) = *context.lookup_type(service) {
        crumbs.push(ErrorCrumb::ServiceBundle(origin));
        service = inner;
    }
    constraint.evidence.crumbs = crumbs.into();
    constraint.key.wanted = has_constraint(state, context, service, services);
}

pub(super) fn members<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: CanonicalConstraintId,
) -> QueryResult<Vec<CanonicalConstraintId>>
where
    Q: ExternalQueries,
{
    let Some([service, services]) = arguments(state, context, constraint) else {
        return Ok(Vec::new());
    };
    let members = flatten(state, context, service)?
        .into_iter()
        .map(|service| has_constraint(state, context, service, services))
        .collect();
    Ok(members)
}

pub(crate) fn has_constraint<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    service: TypeId,
    services: TypeId,
) -> CanonicalConstraintId
where
    Q: ExternalQueries,
{
    use crate::core::ApplicationArgument;
    let file_id = context.iris_effect.file_id;
    let type_id = context.iris_effect.has;
    let arguments = [service, services].map(ApplicationArgument::Type).into();
    state.canonicals.intern(canonical::CanonicalConstraint { file_id, type_id, arguments })
}

pub(crate) fn inferred_service<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: &ConstraintInScope,
) -> QueryResult<Option<[TypeId; 2]>>
where
    Q: ExternalQueries,
{
    let Some([service, row]) = arguments(state, context, constraint.key.wanted) else {
        return Ok(None);
    };
    if is_variable(context, expand(state, context, service)?) {
        return Ok(None);
    }

    let crumbs = constraint.evidence.crumbs.iter().rev();
    let service = crumbs.fold(service, |service, crumb| {
        if let ErrorCrumb::ServiceBundle(origin) = *crumb {
            context.intern_constraint_origin(service, origin)
        } else {
            service
        }
    });

    Ok(Some([service, row]))
}

#[inline(never)]
pub fn validate<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    allow_bundle: bool,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    if !contains_bundle(state, context, id)? {
        return Ok(id);
    }
    let mut validation = Validation::default();
    validation.validate(state, context, id, allow_bundle)?;
    if validation.invalid.is_empty() {
        Ok(id)
    } else {
        fold_type(state, context, id, &mut validation)
    }
}

#[derive(Default)]
struct Validation {
    visited: FxHashSet<(TypeId, bool)>,
    invalid: FxHashSet<TypeId>,
}

impl Validation {
    fn validate<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        allow_bundle: bool,
    ) -> QueryResult<()>
    where
        Q: ExternalQueries,
    {
        if !self.visited.insert((id, allow_bundle)) {
            return Ok(());
        }

        let expanded = expand(state, context, id)?;
        let (constructor, arguments) = written_application(context, expanded);

        if let Some(members) = bundle_members(context, expanded) {
            if !allow_bundle {
                state.insert_error(ServiceBundleErrorKind::InvalidServiceBundlePosition {
                    bundle: id,
                });
                self.invalid.insert(id);
                return Ok(());
            }
            for member in members {
                if is_variable(context, expand(state, context, member)?) {
                    state.insert_error(ServiceBundleErrorKind::InvalidServiceBundleMember {
                        member,
                    });
                } else {
                    self.validate(state, context, member, true)?;
                }
            }
            return Ok(());
        }

        if constructor == context.iris_effect.bundle {
            state.insert_error(ServiceBundleErrorKind::InvalidServiceBundlePosition { bundle: id });
            self.invalid.insert(id);
            return Ok(());
        }

        if is_has(context, constructor)
            && let &[service, services] = arguments.as_slice()
        {
            self.validate(state, context, service, true)?;
            return self.validate(state, context, services, false);
        }

        match *context.lookup_type(id) {
            Type::Application(left, right)
            | Type::KindApplication(left, right)
            | Type::Constrained(left, right)
            | Type::Function(left, right) => {
                self.validate(state, context, left, false)?;
                self.validate(state, context, right, false)?;
            }
            Type::Kinded(inner, kind) => {
                self.validate(state, context, inner, allow_bundle)?;
                self.validate(state, context, kind, false)?;
            }
            Type::ConstraintOrigin(constraint, _) => {
                self.validate(state, context, constraint, false)?;
            }
            Type::Forall(binder_id, inner) => {
                let kind = context.lookup_forall_binder(binder_id).kind;
                self.validate(state, context, kind, false)?;
                self.validate(state, context, inner, false)?;
            }
            Type::Row(row_id) => {
                let row = context.lookup_row_type(row_id);
                for field in row.fields.iter() {
                    self.validate(state, context, field.id, false)?;
                }
                if let Some(tail) = row.tail {
                    self.validate(state, context, tail, false)?;
                }
            }
            Type::Services(set_id) => {
                let set = context.lookup_service_set(set_id);
                for member in set.members.iter() {
                    self.validate(state, context, member.service, false)?;
                }
                if let Some(tail) = set.tail {
                    self.validate(state, context, tail, false)?;
                }
            }
            Type::Constructor(..)
            | Type::Synonym(..)
            | Type::Rigid(..)
            | Type::Unification(_)
            | Type::Free(_)
            | Type::Unknown(_)
            | Type::Integer(_)
            | Type::String(..) => (),
        }

        if expanded != id {
            self.validate(state, context, expanded, allow_bundle)?;
        }

        Ok(())
    }
}

impl TypeFold for Validation {
    fn transform<Q>(
        &mut self,
        _state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        _t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        if self.invalid.contains(&id) {
            Ok(FoldAction::Replace(context.unknown("invalid service bundle position")))
        } else {
            Ok(FoldAction::Continue)
        }
    }
}
