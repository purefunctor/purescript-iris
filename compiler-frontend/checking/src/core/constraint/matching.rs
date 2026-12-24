use std::iter;
use std::sync::Arc;

use building_types::QueryResult;
use itertools::{EitherOrBoth, Itertools};
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::instances::InstanceCandidate;
use crate::core::constraint::{CanonicalConstraint, CanonicalConstraintId};
use crate::core::fd::{
    Fd, Positions, compute_closure, get_all_determined, get_functional_dependencies,
    positions_cover_all,
};
use crate::core::substitute::{NameToType, SubstituteName};
use crate::core::unification::align_services;
use crate::core::walk::{TypeWalker, WalkAction, walk_type};
use crate::core::{
    ApplicationArgument, Name, RowField, RowTypeId, ServiceSetId, Type, TypeFlags, TypeId,
    normalise, toolkit,
};
use crate::source::types;
use crate::state::CheckState;

#[derive(Clone, Copy)]
pub enum MatchPattern<'a> {
    Given,
    Quantified(&'a FxHashSet<Name>),
}

impl MatchPattern<'_> {
    fn contains(self, name: &Name) -> bool {
        match self {
            MatchPattern::Given => false,
            MatchPattern::Quantified(names) => names.contains(name),
        }
    }
}

#[derive(PartialEq, Eq)]
pub enum MatchType {
    Match { bindings: Vec<(Name, TypeId)> },
    Apart,
    Stuck { stuck: Vec<u32>, skolem: bool },
}

impl MatchType {
    pub fn combine(self, other: MatchType) -> MatchType {
        match (self, other) {
            (MatchType::Match { bindings: mut left }, MatchType::Match { bindings: right }) => {
                left.extend(right);
                MatchType::Match { bindings: left }
            }

            (MatchType::Apart, _) | (_, MatchType::Apart) => MatchType::Apart,

            (
                MatchType::Stuck { stuck: mut left, skolem: left_skolem },
                MatchType::Stuck { stuck: right, skolem: right_skolem },
            ) => {
                left.extend(right);
                MatchType::Stuck { stuck: left, skolem: left_skolem || right_skolem }
            }

            (MatchType::Stuck { stuck, skolem }, _) | (_, MatchType::Stuck { stuck, skolem }) => {
                MatchType::Stuck { stuck, skolem }
            }
        }
    }

    /// Combines with the result of `other`, which is not computed when this
    /// result is already apart since combining with it would stay apart.
    pub fn and_then(
        self,
        other: impl FnOnce() -> QueryResult<MatchType>,
    ) -> QueryResult<MatchType> {
        if self.is_apart() { Ok(MatchType::Apart) } else { Ok(self.combine(other()?)) }
    }

    pub fn is_match(&self) -> bool {
        matches!(self, MatchType::Match { .. })
    }

    pub fn is_apart(&self) -> bool {
        matches!(self, MatchType::Apart)
    }

    pub fn is_unknown(&self) -> bool {
        matches!(self, MatchType::Stuck { .. })
    }
}

pub fn types_match<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    pattern: MatchPattern<'_>,
    left: TypeId,
    right: TypeId,
) -> QueryResult<MatchType>
where
    Q: ExternalQueries,
{
    let left = normalise::expand(state, context, left)?;
    let right = normalise::expand(state, context, right)?;

    let left_core = context.lookup_type(left);
    let right_core = context.lookup_type(right);

    match (left_core, right_core) {
        (Type::Kinded(left, _), _) => types_match(state, context, pattern, *left, right),
        (_, Type::Kinded(right, _)) => types_match(state, context, pattern, left, *right),

        (Type::Unification(left), Type::Unification(right)) => {
            if left == right {
                Ok(MatchType::Match { bindings: Vec::new() })
            } else {
                Ok(MatchType::Stuck { stuck: vec![*left, *right], skolem: false })
            }
        }

        (Type::Rigid(left, _, _), Type::Rigid(right, _, _))
            if !pattern.contains(left) && !pattern.contains(right) && left == right =>
        {
            Ok(MatchType::Match { bindings: Vec::new() })
        }

        (_, Type::Rigid(right, _, _)) if pattern.contains(right) => {
            Ok(MatchType::Match { bindings: vec![(*right, left)] })
        }

        (Type::Unification(unification), _) | (_, Type::Unification(unification)) => {
            Ok(MatchType::Stuck { stuck: vec![*unification], skolem: false })
        }

        (Type::Rigid(name, _, _), _) | (_, Type::Rigid(name, _, _)) if !pattern.contains(name) => {
            Ok(MatchType::Stuck { stuck: Vec::new(), skolem: true })
        }

        (
            Type::Constructor(left_file, left_item) | Type::Synonym(left_file, left_item),
            Type::Constructor(right_file, right_item) | Type::Synonym(right_file, right_item),
        ) if (left_file, left_item) == (right_file, right_item) => {
            Ok(MatchType::Match { bindings: Vec::new() })
        }

        (Type::String(_, left), Type::String(_, right)) if left == right => {
            Ok(MatchType::Match { bindings: Vec::new() })
        }

        (Type::Integer(left), Type::Integer(right)) if left == right => {
            Ok(MatchType::Match { bindings: Vec::new() })
        }

        (
            Type::Application(left_function, left_argument),
            Type::Application(right_function, right_argument),
        ) => {
            let function = types_match(state, context, pattern, *left_function, *right_function)?;
            function
                .and_then(|| types_match(state, context, pattern, *left_argument, *right_argument))
        }

        (Type::Application(_, _), Type::Function(right_argument, right_result)) => {
            let right = context.intern_function_application(*right_argument, *right_result);
            types_match(state, context, pattern, left, right)
        }

        (Type::Function(left_argument, left_result), Type::Application(_, _)) => {
            let left = context.intern_function_application(*left_argument, *left_result);
            types_match(state, context, pattern, left, right)
        }

        (
            Type::KindApplication(left_function, left_argument),
            Type::KindApplication(right_function, right_argument),
        ) => {
            let function = types_match(state, context, pattern, *left_function, *right_function)?;
            function
                .and_then(|| types_match(state, context, pattern, *left_argument, *right_argument))
        }

        (
            Type::Function(left_argument, left_result),
            Type::Function(right_argument, right_result),
        ) => {
            let argument = types_match(state, context, pattern, *left_argument, *right_argument)?;
            argument.and_then(|| types_match(state, context, pattern, *left_result, *right_result))
        }

        (Type::Forall(left_binder, left_inner), Type::Forall(right_binder, right_inner))
            if matches!(pattern, MatchPattern::Given) =>
        {
            let left_binder = context.lookup_forall_binder(*left_binder);
            let right_binder = context.lookup_forall_binder(*right_binder);

            let kind = types_match(state, context, pattern, left_binder.kind, right_binder.kind)?;
            kind.and_then(|| {
                let skolem = state.fresh_rigid(context.queries, left_binder.kind);

                let left_name = left_binder.name;
                let left = SubstituteName::one(state, context, left_name, skolem, *left_inner)?;

                let right_name = right_binder.name;
                let right = SubstituteName::one(state, context, right_name, skolem, *right_inner)?;

                types_match(state, context, pattern, left, right)
            })
        }

        (
            Type::Constrained(left_constraint, left_constrained),
            Type::Constrained(right_constraint, right_constrained),
        ) if matches!(pattern, MatchPattern::Given) => {
            let constraint =
                types_match(state, context, pattern, *left_constraint, *right_constraint)?;
            constraint.and_then(|| {
                types_match(state, context, pattern, *left_constrained, *right_constrained)
            })
        }

        (Type::Row(left), Type::Row(right)) => compare_row_types_with(
            state,
            context,
            *left,
            *right,
            &mut |state, context, left, right| types_match(state, context, pattern, left, right),
        ),

        (Type::Services(left), Type::Services(right)) => {
            compare_services_with(state, context, *left, *right, |state, context, left, right| {
                types_match(state, context, pattern, left, right)
            })
        }

        (_, _) => Ok(MatchType::Apart),
    }
}

fn compare_services_with<Q, Compare>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    left: ServiceSetId,
    right: ServiceSetId,
    mut compare: Compare,
) -> QueryResult<MatchType>
where
    Q: ExternalQueries,
    Compare: FnMut(&mut CheckState, &CheckContext<Q>, TypeId, TypeId) -> QueryResult<MatchType>,
{
    let left = context.lookup_service_set(left);
    let right = context.lookup_service_set(right);
    let mut result = MatchType::Match { bindings: Vec::new() };
    let mut left_only = Vec::new();
    let mut right_only = Vec::new();

    for group in align_services(left, right) {
        match group {
            EitherOrBoth::Left(group) => left_only.extend(group.members()),
            EitherOrBoth::Right(group) => right_only.extend(group.members()),
            EitherOrBoth::Both(left, right) => {
                for (left, right) in left.pairs(&right) {
                    result = result.combine(compare(state, context, left, right)?);
                    if result.is_apart() {
                        return Ok(result);
                    }
                }
            }
        }
    }

    let (left, right) = match (left.tail, right.tail) {
        (None, None) if left_only.is_empty() && right_only.is_empty() => return Ok(result),
        (Some(tail), right_tail) if left_only.is_empty() => {
            (tail, context.intern_services(right_only, right_tail))
        }
        (left_tail, Some(tail)) if right_only.is_empty() => {
            (context.intern_services(left_only, left_tail), tail)
        }
        _ => return Ok(MatchType::Apart),
    };
    Ok(result.combine(compare(state, context, left, right)?))
}

fn compare_row_types_with<Q, Compare>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    left: RowTypeId,
    right: RowTypeId,
    compare: &mut Compare,
) -> QueryResult<MatchType>
where
    Q: ExternalQueries,
    Compare: FnMut(&mut CheckState, &CheckContext<Q>, TypeId, TypeId) -> QueryResult<MatchType>,
{
    let left = context.lookup_row_type(left);
    let right = context.lookup_row_type(right);

    let mut row_result = MatchType::Match { bindings: Vec::new() };
    let mut left_fields = Vec::new();
    let mut right_fields = Vec::new();

    for field in itertools::merge_join_by(left.fields.iter(), right.fields.iter(), |left, right| {
        left.label.cmp(&right.label)
    }) {
        match field {
            EitherOrBoth::Left(left) => {
                left_fields.push(left.clone());
            }
            EitherOrBoth::Both(left, right) => {
                let field_result = compare(state, context, left.id, right.id)?;
                row_result = row_result.combine(field_result);
                if row_result.is_apart() {
                    return Ok(MatchType::Apart);
                }
            }
            EitherOrBoth::Right(right) => {
                right_fields.push(right.clone());
            }
        }
    }

    let left = (left_fields, left.tail);
    let right = (right_fields, right.tail);
    let tail_result = compare_row_tails_with(state, context, left, right, compare)?;

    Ok(row_result.combine(tail_result))
}

fn compare_row_tails_with<Q, Compare>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (left_fields, left_tail): (Vec<RowField>, Option<TypeId>),
    (right_fields, right_tail): (Vec<RowField>, Option<TypeId>),
    compare: &mut Compare,
) -> QueryResult<MatchType>
where
    Q: ExternalQueries,
    Compare: FnMut(&mut CheckState, &CheckContext<Q>, TypeId, TypeId) -> QueryResult<MatchType>,
{
    let left_tail = context.intern_row(left_fields, left_tail);
    let right_tail = context.intern_row(right_fields, right_tail);

    if let (Type::Row(left_row), Type::Row(right_row)) =
        (context.lookup_type(left_tail), context.lookup_type(right_tail))
    {
        let left_row = context.lookup_row_type(*left_row);
        let right_row = context.lookup_row_type(*right_row);

        if left_row.fields.is_empty()
            && left_row.tail.is_none()
            && right_row.fields.is_empty()
            && right_row.tail.is_none()
        {
            Ok(MatchType::Match { bindings: Vec::new() })
        } else {
            Ok(MatchType::Apart)
        }
    } else {
        compare(state, context, left_tail, right_tail)
    }
}

pub fn types_equal<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    left: TypeId,
    right: TypeId,
) -> QueryResult<MatchType>
where
    Q: ExternalQueries,
{
    let left = normalise::expand(state, context, left)?;
    let right = normalise::expand(state, context, right)?;

    let left_core = context.lookup_type(left);
    let right_core = context.lookup_type(right);

    match (left_core, right_core) {
        (Type::Kinded(left, _), _) => types_equal(state, context, *left, right),
        (_, Type::Kinded(right, _)) => types_equal(state, context, left, *right),

        (Type::Unification(left), Type::Unification(right)) => {
            if left == right {
                Ok(MatchType::Match { bindings: Vec::new() })
            } else {
                Ok(MatchType::Stuck { stuck: vec![*left, *right], skolem: false })
            }
        }

        (Type::Rigid(left, _, _), Type::Rigid(right, _, _)) => {
            if left == right {
                Ok(MatchType::Match { bindings: Vec::new() })
            } else {
                Ok(MatchType::Stuck { stuck: Vec::new(), skolem: true })
            }
        }

        (Type::Unification(left), _) => {
            if toolkit::contains_unification(state, context, right, *left)? {
                Ok(MatchType::Apart)
            } else {
                Ok(MatchType::Stuck { stuck: vec![*left], skolem: false })
            }
        }

        (_, Type::Unification(right)) => {
            if toolkit::contains_unification(state, context, left, *right)? {
                Ok(MatchType::Apart)
            } else {
                Ok(MatchType::Stuck { stuck: vec![*right], skolem: false })
            }
        }

        (Type::Rigid(left, _, _), _) => {
            if toolkit::contains_rigid(state, context, right, *left)? {
                Ok(MatchType::Apart)
            } else {
                Ok(MatchType::Stuck { stuck: Vec::new(), skolem: true })
            }
        }

        (_, Type::Rigid(right, _, _)) => {
            if toolkit::contains_rigid(state, context, left, *right)? {
                Ok(MatchType::Apart)
            } else {
                Ok(MatchType::Stuck { stuck: Vec::new(), skolem: true })
            }
        }

        (
            Type::Constructor(left_file, left_item) | Type::Synonym(left_file, left_item),
            Type::Constructor(right_file, right_item) | Type::Synonym(right_file, right_item),
        ) if (left_file, left_item) == (right_file, right_item) => {
            Ok(MatchType::Match { bindings: Vec::new() })
        }

        (Type::String(_, left), Type::String(_, right)) if left == right => {
            Ok(MatchType::Match { bindings: Vec::new() })
        }

        (Type::Integer(left), Type::Integer(right)) if left == right => {
            Ok(MatchType::Match { bindings: Vec::new() })
        }

        (
            Type::Application(left_function, left_argument),
            Type::Application(right_function, right_argument),
        ) => {
            let function = types_equal(state, context, *left_function, *right_function)?;
            function.and_then(|| types_equal(state, context, *left_argument, *right_argument))
        }

        (Type::Application(_, _), Type::Function(right_argument, right_result)) => {
            let right = context.intern_function_application(*right_argument, *right_result);
            types_equal(state, context, left, right)
        }

        (Type::Function(left_argument, left_result), Type::Application(_, _)) => {
            let left = context.intern_function_application(*left_argument, *left_result);
            types_equal(state, context, left, right)
        }

        (
            Type::KindApplication(left_function, left_argument),
            Type::KindApplication(right_function, right_argument),
        ) => {
            let function = types_equal(state, context, *left_function, *right_function)?;
            function.and_then(|| types_equal(state, context, *left_argument, *right_argument))
        }

        (
            Type::Function(left_argument, left_result),
            Type::Function(right_argument, right_result),
        ) => {
            let argument = types_equal(state, context, *left_argument, *right_argument)?;
            argument.and_then(|| types_equal(state, context, *left_result, *right_result))
        }

        (Type::Row(left), Type::Row(right)) => compare_row_types_with(
            state,
            context,
            *left,
            *right,
            &mut |state, context, left, right| types_equal(state, context, left, right),
        ),

        (Type::Services(left), Type::Services(right)) => {
            compare_services_with(state, context, *left, *right, types_equal)
        }

        (_, _) => Ok(MatchType::Apart),
    }
}

pub fn verify_substitution<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    bindings: Vec<(Name, TypeId)>,
) -> QueryResult<MatchType>
where
    Q: ExternalQueries,
{
    let mut map: FxHashMap<_, Vec<_>> = FxHashMap::default();
    for &(name, substitution) in &bindings {
        map.entry(name).or_default().push(substitution);
    }

    let mut outcome = MatchType::Match { bindings };
    for substitution in map.values() {
        for [&left, &right] in substitution.iter().array_combinations() {
            outcome = outcome.combine(types_equal(state, context, left, right)?);
        }
    }

    Ok(outcome)
}

pub fn match_instance<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    pattern: MatchPattern<'_>,
    wanted: &Wanted,
    given_arguments: &[TypeId],
) -> QueryResult<MatchType>
where
    Q: ExternalQueries,
{
    let Wanted { functional_dependencies, determined, expanded_arguments, .. } = wanted;
    let mut arguments = Vec::new();

    for (index, (&wanted, &given)) in iter::zip(expanded_arguments, given_arguments).enumerate() {
        let argument = types_match(state, context, pattern, wanted, given)?;
        // An apart argument that is not determined by functional dependencies
        // is combined into the outcome whether or not the matches cover it.
        if argument.is_apart() && !determined.contains(index) {
            return Ok(MatchType::Apart);
        }
        arguments.push(argument);
    }

    if !covers(functional_dependencies, &arguments)? {
        return Ok(combine_arguments(arguments));
    }

    let arguments = arguments.into_iter().enumerate().filter_map(|(index, argument)| {
        let non_determined = !determined.contains(index);
        non_determined.then_some(argument)
    });

    let outcome = combine_arguments(arguments);
    if let MatchType::Match { bindings } = outcome {
        return verify_substitution(state, context, bindings);
    }

    Ok(outcome)
}

fn combine_arguments(arguments: impl IntoIterator<Item = MatchType>) -> MatchType {
    let seed = MatchType::Match { bindings: Vec::new() };
    arguments.into_iter().fold(seed, MatchType::combine)
}

fn covers(fd: &[Fd], types: &[MatchType]) -> QueryResult<bool> {
    let match_indices: Positions = types
        .iter()
        .enumerate()
        .filter_map(|(index, argument)| argument.is_match().then_some(index))
        .collect();

    let determined = compute_closure(fd, &match_indices);
    Ok(types.iter().enumerate().all(|(index, _)| determined.contains(index)))
}

pub enum MatchInstance<Constraint = CanonicalConstraintId> {
    Match { unifications: Vec<(TypeId, TypeId)>, constraints: Vec<Constraint> },
    Apart,
    Stuck { stuck: Vec<u32>, skolem: bool },
}

impl MatchInstance {
    pub fn empty() -> MatchInstance {
        MatchInstance::Match { unifications: Vec::new(), constraints: Vec::new() }
    }

    pub fn from_unifications(unifications: Vec<(TypeId, TypeId)>) -> MatchInstance {
        MatchInstance::Match { unifications, constraints: Vec::new() }
    }

    pub fn from_constraints(constraints: Vec<CanonicalConstraintId>) -> MatchInstance {
        MatchInstance::Match { unifications: Vec::new(), constraints }
    }

    pub fn from_parts(
        unifications: Vec<(TypeId, TypeId)>,
        constraints: Vec<CanonicalConstraintId>,
    ) -> MatchInstance {
        MatchInstance::Match { unifications, constraints }
    }
}

struct CollectBlocking {
    blocking: Vec<u32>,
}

impl TypeWalker for CollectBlocking {
    fn visit<Q: ExternalQueries>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<WalkAction> {
        if let Type::Unification(id) = t {
            self.blocking.push(*id);
        }
        Ok(WalkAction::Continue)
    }

    fn may_visit(&self, flags: TypeFlags) -> bool {
        flags.has_unification()
    }
}

pub fn collect_blocking<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: &[TypeId],
) -> QueryResult<Vec<u32>>
where
    Q: ExternalQueries,
{
    let mut walker = CollectBlocking { blocking: Vec::new() };

    for &id in id {
        walk_type(state, context, id, &mut walker)?;
    }

    Ok(walker.blocking)
}

/// Whether a type contains an unsolved unification variable.
pub fn is_blocked<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    struct HasBlocking {
        blocked: bool,
    }

    impl TypeWalker for HasBlocking {
        fn visit<Q: ExternalQueries>(
            &mut self,
            _state: &mut CheckState,
            _context: &CheckContext<Q>,
            _id: TypeId,
            t: &Type,
        ) -> QueryResult<WalkAction> {
            if let Type::Unification(_) = t {
                self.blocked = true;
                Ok(WalkAction::Break)
            } else {
                Ok(WalkAction::Continue)
            }
        }

        fn may_visit(&self, flags: TypeFlags) -> bool {
            flags.has_unification()
        }
    }

    let mut walker = HasBlocking { blocked: false };
    walk_type(state, context, id, &mut walker)?;
    Ok(walker.blocked)
}

pub fn blocking_constraint<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: &[TypeId],
) -> QueryResult<MatchInstance>
where
    Q: ExternalQueries,
{
    let stuck = collect_blocking(state, context, id)?;
    if !stuck.is_empty() {
        Ok(MatchInstance::Stuck { stuck, skolem: false })
    } else {
        Ok(MatchInstance::Apart)
    }
}

pub struct Wanted {
    pub id: CanonicalConstraintId,
    pub functional_dependencies: Arc<[Fd]>,
    pub determined: Positions,
    pub type_arguments: Vec<TypeId>,
    pub expanded_arguments: SmallVec<[TypeId; 4]>,
}

impl Wanted {
    pub fn new<Q>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: CanonicalConstraintId,
    ) -> QueryResult<Wanted>
    where
        Q: ExternalQueries,
    {
        let CanonicalConstraint { file_id, type_id, arguments } = &state.canonicals[id];
        let functional_dependencies =
            get_functional_dependencies(state, context, *file_id, *type_id)?;
        let determined = get_all_determined(&functional_dependencies);
        let type_arguments = type_arguments(arguments);

        let mut expanded_arguments = SmallVec::from_slice(&type_arguments);

        for argument in &mut expanded_arguments {
            *argument = normalise::expand(state, context, *argument)?;
        }

        Ok(Wanted { id, functional_dependencies, determined, type_arguments, expanded_arguments })
    }

    #[inline]
    fn constructors_apart<Q>(
        &self,
        context: &CheckContext<Q>,
        declared_arguments: &[TypeId],
    ) -> bool
    where
        Q: ExternalQueries,
    {
        let mut arguments = iter::zip(&self.expanded_arguments, declared_arguments).enumerate();
        arguments.any(|(index, (&wanted, &declared))| {
            constructors_apart(context, wanted, declared) && !self.determined.contains(index)
        })
    }
}

fn constructors_apart<Q>(context: &CheckContext<Q>, wanted: TypeId, declared: TypeId) -> bool
where
    Q: ExternalQueries,
{
    if wanted == declared {
        return false;
    }

    match context.lookup_type(declared) {
        Type::Constructor(_, _) => matches!(
            context.lookup_type(wanted),
            Type::Constructor(_, _) | Type::Application(_, _) | Type::Function(_, _)
        ),
        Type::Application(_, _) | Type::KindApplication(_, _) => {
            let Some(declared_head) = spine_constructor(context, declared) else {
                return false;
            };

            let Some(wanted_head) = spine_constructor(context, wanted) else {
                return false;
            };

            wanted_head != declared_head
        }
        _ => false,
    }
}

fn spine_constructor<Q>(context: &CheckContext<Q>, mut id: TypeId) -> Option<TypeId>
where
    Q: ExternalQueries,
{
    loop {
        match context.lookup_type(id) {
            Type::Application(function, _) | Type::KindApplication(function, _) => id = *function,
            Type::Constructor(_, _) => return Some(id),
            _ => return None,
        }
    }
}

pub fn match_provided<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    wanted: &Wanted,
    provided: CanonicalConstraintId,
) -> QueryResult<MatchInstance>
where
    Q: ExternalQueries,
{
    let wanted_canonical = &state.canonicals[wanted.id];
    let provided = &state.canonicals[provided];

    if (wanted_canonical.file_id, wanted_canonical.type_id) != (provided.file_id, provided.type_id)
        || wanted_canonical.arguments.len() != provided.arguments.len()
    {
        return Ok(MatchInstance::Apart);
    }

    let provided_arguments = type_arguments(&provided.arguments);

    match match_instance(state, context, MatchPattern::Given, wanted, &provided_arguments)? {
        MatchType::Match { .. } => {
            let wanted_arguments = wanted.type_arguments.iter().copied();
            let unifications = iter::zip(wanted_arguments, provided_arguments).collect_vec();
            Ok(MatchInstance::Match { unifications, constraints: Vec::new() })
        }
        MatchType::Apart => Ok(MatchInstance::Apart),
        MatchType::Stuck { stuck, skolem } => Ok(MatchInstance::Stuck { stuck, skolem }),
    }
}

pub fn match_declared<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    wanted: &Wanted,
    candidate: &InstanceCandidate,
) -> QueryResult<MatchInstance<TypeId>>
where
    Q: ExternalQueries,
{
    #[cfg(debug_assertions)]
    {
        let crate::core::CheckedInstance { matchable, resolution, .. } = candidate.instance;
        let recomputed = super::instances::instance_head(state, context, matchable, resolution)?;
        debug_assert_eq!(
            recomputed.as_ref(),
            candidate.instance.head.as_deref(),
            "invariant violated: stale instance head",
        );
    }

    let Some(declared) = &candidate.instance.head else {
        return Ok(MatchInstance::Apart);
    };

    let declared_arguments = &declared.type_arguments;

    let pattern = MatchPattern::Quantified(&declared.pattern_variables);

    if wanted.constructors_apart(context, declared_arguments) {
        #[cfg(debug_assertions)]
        {
            let matched = match_instance(state, context, pattern, wanted, declared_arguments)?;
            debug_assert!(
                matched.is_apart(),
                "invariant violated: constructors are apart but the instance is not",
            );
        }

        return Ok(MatchInstance::Apart);
    }

    match match_instance(state, context, pattern, wanted, declared_arguments)? {
        MatchType::Match { bindings } => {
            let matched_names: FxHashSet<_> = bindings.iter().map(|(name, _)| *name).collect();

            let mut substitution = NameToType::default();
            for (name, bound) in bindings {
                if !substitution.contains_key(&name) {
                    substitution.insert(name, bound);
                }
            }

            for binder in &declared.binders {
                if substitution.contains_key(&binder.name) {
                    continue;
                }
                let binder_kind = SubstituteName::many(state, context, &substitution, binder.kind)?;
                let binder_id = context.intern_forall_binder(*binder);
                let binder_type =
                    state.fresh_unification_from_binder(context.queries, binder_kind, binder_id);
                substitution.insert(binder.name, binder_type);
            }

            let mut unifications = Vec::new();
            for binder in &declared.binders {
                if !matched_names.contains(&binder.name) {
                    continue;
                }
                let expected_kind =
                    SubstituteName::many(state, context, &substitution, binder.kind)?;
                let actual_kind =
                    types::elaborate_kind(state, context, substitution[&binder.name])?;
                unifications.push((actual_kind, expected_kind));
            }

            for (&wanted, &declared) in iter::zip(&wanted.type_arguments, declared_arguments) {
                let wanted = SubstituteName::many(state, context, &substitution, wanted)?;
                let declared = SubstituteName::many(state, context, &substitution, declared)?;
                unifications.push((wanted, declared));
            }

            let constraints = declared.constraints.iter();
            let constraints = constraints
                .map(|&constraint| SubstituteName::many(state, context, &substitution, constraint));
            let constraints = constraints.collect::<QueryResult<Vec<_>>>()?;

            Ok(MatchInstance::Match { unifications, constraints })
        }
        MatchType::Apart => Ok(MatchInstance::Apart),
        MatchType::Stuck { stuck, skolem } => Ok(MatchInstance::Stuck { stuck, skolem }),
    }
}

pub fn declared_instances_overlap<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    functional_dependencies: &[Fd],
    left_arguments: &[TypeId],
    right_arguments: &[TypeId],
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    if left_arguments.len() != right_arguments.len() {
        return Ok(false);
    }

    instances_overlap(state, context, functional_dependencies, left_arguments, right_arguments)
}

pub(crate) fn type_arguments(arguments: &[ApplicationArgument]) -> Vec<TypeId> {
    arguments
        .iter()
        .filter_map(
            |argument| {
                if let ApplicationArgument::Type(id) = argument { Some(*id) } else { None }
            },
        )
        .collect_vec()
}

fn instances_overlap<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    functional_dependencies: &[Fd],
    left_arguments: &[TypeId],
    right_arguments: &[TypeId],
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let all_positions = Positions::all(left_arguments.len());
    let mut known_non_apart = Positions::default();
    let mut possibly_non_apart = all_positions.clone();

    // Closure monotonicity lets these bounds decide whether the final non-apart positions contain
    // a covering set before every argument has been compared.
    if positions_cover_all(functional_dependencies, &known_non_apart, &all_positions) {
        return Ok(true);
    }

    for position in 0..left_arguments.len() {
        let apart = types_apart(
            state,
            context,
            left_arguments[position],
            right_arguments[position],
            false,
        )?
        .is_apart();

        if apart {
            possibly_non_apart.remove(position);
            if !positions_cover_all(functional_dependencies, &possibly_non_apart, &all_positions) {
                return Ok(false);
            }
        } else {
            known_non_apart.insert(position);
            if positions_cover_all(functional_dependencies, &known_non_apart, &all_positions) {
                return Ok(true);
            }
        }
    }

    Ok(positions_cover_all(functional_dependencies, &known_non_apart, &all_positions))
}

fn types_apart<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    left: TypeId,
    right: TypeId,
    comparing_kind_argument: bool,
) -> QueryResult<MatchType>
where
    Q: ExternalQueries,
{
    // Declaration-time overlap checking follows PureScript's conservative
    // head-apartness approximation rather than solver unification. In
    // particular, kinded applications may be separated by their explicit
    // kind arguments even when their value-level arguments could still unify;
    // any remaining ambiguity is reported at instance-search sites.
    let left = normalise::expand(state, context, left)?;
    let right = normalise::expand(state, context, right)?;

    let left_core = context.lookup_type(left);
    let right_core = context.lookup_type(right);

    match (left_core, right_core) {
        (Type::Kinded(left, _), _) => {
            types_apart(state, context, *left, right, comparing_kind_argument)
        }
        (_, Type::Kinded(right, _)) => {
            types_apart(state, context, left, *right, comparing_kind_argument)
        }

        (Type::Rigid(_, _, _), Type::Rigid(_, _, _))
        | (Type::Unification(_), Type::Unification(_)) => {
            Ok(MatchType::Match { bindings: Vec::new() })
        }

        (Type::Rigid(_, _, _) | Type::Unification(_), _)
        | (_, Type::Rigid(_, _, _) | Type::Unification(_)) => Ok(if comparing_kind_argument {
            MatchType::Apart
        } else {
            MatchType::Match { bindings: Vec::new() }
        }),

        (
            Type::Constructor(left_file, left_item) | Type::Synonym(left_file, left_item),
            Type::Constructor(right_file, right_item) | Type::Synonym(right_file, right_item),
        ) => Ok(if (left_file, left_item) != (right_file, right_item) {
            MatchType::Apart
        } else {
            MatchType::Match { bindings: Vec::new() }
        }),

        (Type::String(_, left), Type::String(_, right)) => Ok(if left != right {
            MatchType::Apart
        } else {
            MatchType::Match { bindings: Vec::new() }
        }),
        (Type::Integer(left), Type::Integer(right)) => Ok(if left != right {
            MatchType::Apart
        } else {
            MatchType::Match { bindings: Vec::new() }
        }),

        (
            Type::Application(left_function, left_argument),
            Type::Application(right_function, right_argument),
        ) => types_apart(state, context, *left_function, *right_function, false)?
            .and_then(|| types_apart(state, context, *left_argument, *right_argument, false)),

        (Type::Application(_, _), Type::Function(right_argument, right_result)) => {
            let right = context.intern_function_application(*right_argument, *right_result);
            types_apart(state, context, left, right, comparing_kind_argument)
        }

        (Type::Function(left_argument, left_result), Type::Application(_, _)) => {
            let left = context.intern_function_application(*left_argument, *left_result);
            types_apart(state, context, left, right, comparing_kind_argument)
        }

        (
            Type::KindApplication(left_function, left_argument),
            Type::KindApplication(right_function, right_argument),
        ) => types_apart(state, context, *left_function, *right_function, false)?
            .and_then(|| types_apart(state, context, *left_argument, *right_argument, true)),

        (
            Type::Function(left_argument, left_result),
            Type::Function(right_argument, right_result),
        ) => types_apart(state, context, *left_argument, *right_argument, false)?
            .and_then(|| types_apart(state, context, *left_result, *right_result, false)),

        (Type::Row(left), Type::Row(right)) => compare_row_types_with(
            state,
            context,
            *left,
            *right,
            &mut |state, context, left, right| types_apart(state, context, left, right, false),
        ),

        (Type::Services(left), Type::Services(right)) => {
            compare_services_with(state, context, *left, *right, |state, context, left, right| {
                types_apart(state, context, left, right, false)
            })
        }

        (_, _) => Ok(MatchType::Apart),
    }
}
