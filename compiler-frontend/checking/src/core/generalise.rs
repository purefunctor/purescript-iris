//! Implements generalisation algorithms for the core representation.
//!
//! Simply put, generalisation is an operation that takes some inferred
//! type full of unsolved [unification variables] and replaces them with
//! [universally quantified] [rigid type variables]. For example:
//!
//! ```purescript
//! id :: ?0 -> ?0
//! ```
//!
//! this will generalise into the following:
//!
//! ```purescript
//! id :: forall (t0 :: Type). t0 -> t0
//! ```
//!
//! [unification variables]: crate::core::Type::Unification
//! [universally quantified]: crate::core::Type::Forall
//! [rigid type variables]: crate::core::Type::Rigid

use std::{iter, mem};

use building_types::QueryResult;
use itertools::Itertools;
use petgraph::algo;
use petgraph::prelude::DiGraphMap;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::{
    CanonicalConstraintId, ConstraintInScope, bundles, compiler, elaborate, matching,
};
use crate::core::fold::{FoldAction, TypeFold, fold_type};
use crate::core::signature::{DecomposeSignatureMode, DecomposedAbstraction, DecomposedSignature};
use crate::core::walk::{TypeWalker, WalkAction, walk_type};
use crate::core::{
    Depth, ForallBinder, Name, Type, TypeFlags, TypeId, normalise, signature, toolkit, zonk,
};
use crate::error::{ConstraintErrorKind, ErrorKind};
use crate::evidence::{Evidence, EvidenceBinderId, EvidenceVarId};
use crate::state::{CheckState, UnificationEntry, UnificationState};

type UniGraph = DiGraphMap<u32, ()>;

fn collect_unification_into<Q>(
    graph: &mut UniGraph,
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    fn aux<Q>(
        graph: &mut UniGraph,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        dependent: Option<u32>,
        visited_kinds: &mut FxHashSet<u32>,
    ) -> QueryResult<()>
    where
        Q: ExternalQueries,
    {
        if !context.lookup_type_flags(id).has_unification() {
            return Ok(());
        }

        let id = normalise::normalise(state, context, id);
        let t = context.lookup_type(id);

        match *t {
            Type::Application(function, argument) | Type::KindApplication(function, argument) => {
                aux(graph, state, context, function, dependent, visited_kinds)?;
                aux(graph, state, context, argument, dependent, visited_kinds)?;
            }
            Type::Forall(binder_id, inner) => {
                let binder = context.lookup_forall_binder(binder_id);
                aux(graph, state, context, binder.kind, dependent, visited_kinds)?;
                aux(graph, state, context, inner, dependent, visited_kinds)?;
            }
            Type::Constrained(constraint, inner) | Type::ConstraintOrigin(constraint, inner) => {
                aux(graph, state, context, constraint, dependent, visited_kinds)?;
                aux(graph, state, context, inner, dependent, visited_kinds)?;
            }
            Type::Function(argument, result) => {
                aux(graph, state, context, argument, dependent, visited_kinds)?;
                aux(graph, state, context, result, dependent, visited_kinds)?;
            }
            Type::Kinded(inner, kind) => {
                aux(graph, state, context, inner, dependent, visited_kinds)?;
                aux(graph, state, context, kind, dependent, visited_kinds)?;
            }
            Type::Row(row_id) => {
                let row = context.lookup_row_type(row_id);
                for field in row.fields.iter() {
                    aux(graph, state, context, field.id, dependent, visited_kinds)?;
                }
                if let Some(tail) = row.tail {
                    aux(graph, state, context, tail, dependent, visited_kinds)?;
                }
            }
            Type::Services(set_id) => {
                let set = context.lookup_service_set(set_id);
                for member in set.members.iter() {
                    aux(graph, state, context, member.service, dependent, visited_kinds)?;
                }
                if let Some(tail) = set.tail {
                    aux(graph, state, context, tail, dependent, visited_kinds)?;
                }
            }
            Type::Rigid(_, _, kind) => {
                aux(graph, state, context, kind, dependent, visited_kinds)?;
            }
            Type::Unification(unification_id) => {
                graph.add_node(unification_id);

                if let Some(dependent_id) = dependent {
                    graph.add_edge(dependent_id, unification_id, ());
                }

                if visited_kinds.insert(unification_id) {
                    let entry = state.unifications.get(unification_id);
                    aux(graph, state, context, entry.kind, Some(unification_id), visited_kinds)?;
                }
            }
            Type::Constructor(_, _)
            | Type::Synonym(_, _)
            | Type::Integer(_)
            | Type::String(_, _)
            | Type::Free(_)
            | Type::Unknown(_) => {}
        }

        Ok(())
    }

    let mut visited_kinds = FxHashSet::default();
    aux(graph, state, context, id, None, &mut visited_kinds)
}

/// Collect the unsolved unification variables in a type.
///
/// This function returns the unification variables topologically sorted
/// based on their dependencies, such as when unification variables appear
/// in another unification variable's kind.
pub fn unsolved_unifications<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<Vec<u32>>
where
    Q: ExternalQueries,
{
    let mut graph = UniGraph::new();
    collect_unification_into(&mut graph, state, context, id)?;

    if graph.node_count() == 0 {
        return Ok(Vec::new());
    }

    let Ok(unsolved) = algo::toposort(&graph, None) else {
        return Ok(Vec::new());
    };

    Ok(unsolved)
}

fn collect_unification<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<UniGraph>
where
    Q: ExternalQueries,
{
    let mut graph = UniGraph::new();
    collect_unification_into(&mut graph, state, context, id)?;
    Ok(graph)
}

/// Generalise a type with the given unification variables.
///
/// The `unsolved` parameter should be sourced from [`unsolved_unifications`].
/// This split is necessary for generalisation on mutually-recursive bindings.
/// Note that while this function expects unsolved unification variables, it
/// also handles solved ones gracefully in the event that they become solved
/// before being generalised.
pub fn generalise_unsolved<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    unsolved: &[u32],
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let generalised = generalise_unsolved_with_parameters(state, context, id, unsolved)?;
    Ok(generalised.type_id)
}

pub fn generalise_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    unsolved: &[u32],
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    if unsolved.is_empty() {
        return Ok(id);
    }

    let mut unbind = UnbindEscapingNames::default();
    let id = unbind.fold_signature(state, context, id)?;

    let ScopedBinders { scoped, outermost } = scope_binders(state, context, id, unsolved)?;
    for &unification_id in &outermost {
        let kind = state.unifications.get(unification_id).kind;
        let kind = unbind.fold_inferred_kind(state, context, kind)?;
        state.unifications.get_mut(unification_id).kind = kind;
    }

    if scoped.is_empty() {
        return generalise_unsolved(state, context, id, &outermost);
    }

    let mut quantify = QuantifyScoped { next_forall: 0, scoped, introduced: FxHashSet::default() };
    let id = fold_type(state, context, id, &mut quantify)?;

    let QuantifyScoped { scoped, .. } = quantify;
    assert!(scoped.is_empty(), "invariant violated: scoped variables without a forall");

    let id = generalise_unsolved(state, context, id, &outermost)?;

    zonk::zonk(state, context, id)
}

struct ScopedBinders {
    scoped: FxHashMap<usize, Vec<u32>>,
    outermost: Vec<u32>,
}

#[derive(Default)]
struct UnbindEscapingNames {
    kept: Vec<Name>,
    bound: Vec<Name>,
    unbound: FxHashMap<Name, Name>,
}

impl UnbindEscapingNames {
    fn fold_signature<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let mode = DecomposeSignatureMode::Full;
        let DecomposedSignature { mut abstractions, result } =
            signature::decompose_signature(state, context, id, mode)?;

        let mut leading = Vec::new();
        let mut mentioned = FxHashSet::default();

        for abstraction in &abstractions {
            let DecomposedAbstraction::Type { binder } = *abstraction else { continue };
            let ForallBinder { name, kind, .. } = context.lookup_forall_binder(binder);

            let names = free_rigids(state, context, kind)?;
            mentioned.extend(names.into_iter().filter(|name| !leading.contains(name)));
            leading.push(name);
        }

        let kept = leading.iter().copied().filter(|name| mentioned.contains(name));
        self.kept.extend(kept);

        let mut scope = Vec::new();
        for abstraction in &mut abstractions {
            match abstraction {
                DecomposedAbstraction::Type { binder } => {
                    let mut opened = context.lookup_forall_binder(*binder);
                    opened.kind = self.fold_within(state, context, &leading, opened.kind)?;

                    *binder = context.intern_forall_binder(opened);
                    scope.push(opened.name);
                }
                DecomposedAbstraction::Constraint { .. } => {}
                DecomposedAbstraction::Argument { argument } => {
                    *argument = self.fold_argument(state, context, &scope, *argument)?;
                }
            }
        }

        let result = self.fold_argument(state, context, &scope, result)?;

        Ok(abstractions.into_iter().rfold(result, |result, abstraction| match abstraction {
            DecomposedAbstraction::Type { binder } => context.intern_forall(binder, result),
            DecomposedAbstraction::Constraint { constraint } => {
                context.intern_constrained(constraint, result)
            }
            DecomposedAbstraction::Argument { argument } => {
                context.intern_function(argument, result)
            }
        }))
    }

    fn fold_argument<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        scope: &[Name],
        argument: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let mut nested = NestedBinders::default();
        walk_type(state, context, argument, &mut nested)?;

        let NestedBinders { names } = nested;
        let bound = scope.iter().chain(&self.kept).copied();
        let bound = bound.filter(|name| !names.contains(name)).collect_vec();

        self.fold_within(state, context, &bound, argument)
    }

    fn fold_inferred_kind<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        kind: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let kept = Vec::clone(&self.kept);
        self.fold_within(state, context, &kept, kind)
    }

    fn fold_within<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        bound: &[Name],
        id: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        self.bound.extend(bound);
        let id = fold_type(state, context, id, self)?;
        self.bound.clear();

        Ok(id)
    }
}

#[derive(Default)]
struct NestedBinders {
    names: FxHashSet<Name>,
}

impl TypeWalker for NestedBinders {
    fn visit<Q>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _id: TypeId,
        _t: &Type,
    ) -> QueryResult<WalkAction>
    where
        Q: ExternalQueries,
    {
        Ok(WalkAction::Continue)
    }

    fn visit_binder(&mut self, binder: &ForallBinder) {
        self.names.insert(binder.name);
    }

    fn may_visit(&self, flags: TypeFlags) -> bool {
        flags.has_variables()
    }
}

impl TypeFold for UnbindEscapingNames {
    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.has_variables()
    }

    fn transform<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        let Type::Rigid(name, _, kind) = *t else {
            return Ok(FoldAction::Continue);
        };

        if self.bound.contains(&name) {
            return Ok(FoldAction::Replace(id));
        }

        let kind = fold_type(state, context, kind, self)?;
        let unbound = *self.unbound.entry(name).or_insert_with(|| state.names.fresh());

        if let Some(text) = toolkit::lookup_name(state, context, name)? {
            state.checked.names.insert(unbound, text);
        }

        let rigid = context.intern_rigid(unbound, state.depth, kind);

        Ok(FoldAction::Replace(rigid))
    }

    fn fold_forall_body<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        name: Name,
        body: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        self.bound.push(name);
        let body = fold_type(state, context, body, self)?;
        self.bound.pop();

        Ok(body)
    }
}

fn scope_binders<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    unsolved: &[u32],
) -> QueryResult<ScopedBinders>
where
    Q: ExternalQueries,
{
    let mut dependencies = Vec::with_capacity(unsolved.len());
    for &unification_id in unsolved {
        let kind = state.unifications.get(unification_id).kind;
        let names = free_rigids(state, context, kind)?;
        dependencies.push((unification_id, kind, names));
    }

    let mut scoped = FxHashMap::<usize, Vec<u32>>::default();
    let mut outermost = Vec::new();

    if dependencies.iter().all(|(_, _, names)| names.is_empty()) {
        outermost.extend(unsolved);

        return Ok(ScopedBinders { scoped, outermost });
    }

    let mut collect = CollectScopes::default();
    fold_type(state, context, id, &mut collect)?;

    let CollectScopes { foralls, mut uses, .. } = collect;

    for (unification_id, kind, names) in dependencies {
        let scopes = uses.remove(&unification_id).unwrap_or_default();
        let binding = scopes.iter().map(|&scope| binding_forall(&foralls, scope, &names));
        let binding = binding.collect::<Option<FxHashSet<usize>>>().unwrap_or_default();

        let is_repeated = binding.iter().map(|&forall| foralls[forall].name).all_equal();
        let in_kind = binding.iter().any(|&forall| foralls[forall].in_kind);
        let binding = if is_repeated || !in_kind { binding } else { FxHashSet::default() };

        for &forall in &binding {
            scoped.entry(forall).or_default().push(unification_id);
        }

        let binding = if binding.is_empty() {
            outermost.push(unification_id);

            FxHashSet::from_iter([None])
        } else {
            binding.into_iter().map(Some).collect()
        };

        for dependency in unsolved_unifications(state, context, kind)? {
            uses.entry(dependency).or_default().extend(&binding);
        }
    }

    Ok(ScopedBinders { scoped, outermost })
}

fn binding_forall(
    foralls: &[ForallScope],
    scope: Option<usize>,
    names: &FxHashSet<Name>,
) -> Option<usize> {
    let mut enclosing = iter::successors(scope, |&forall| foralls[forall].parent);

    enclosing.find(|&forall| names.contains(&foralls[forall].name))
}

struct ForallScope {
    name: Name,
    parent: Option<usize>,
    in_kind: bool,
}

pub fn free_rigids<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<FxHashSet<Name>>
where
    Q: ExternalQueries,
{
    let mut free = FreeRigids::default();
    fold_type(state, context, id, &mut free)?;

    let FreeRigids { names, .. } = free;

    Ok(names)
}

#[derive(Default)]
struct FreeRigids {
    bound: Vec<Name>,
    names: FxHashSet<Name>,
}

impl TypeFold for FreeRigids {
    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.has_variables()
    }

    fn transform<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        match *t {
            Type::Rigid(name, _, _) if !self.bound.contains(&name) => {
                self.names.insert(name);
            }
            Type::Unification(unification_id) => {
                let kind = state.unifications.get(unification_id).kind;
                fold_type(state, context, kind, self)?;
            }
            _ => {}
        }

        Ok(FoldAction::Continue)
    }

    fn fold_forall_body<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        name: Name,
        body: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        self.bound.push(name);
        let body = fold_type(state, context, body, self)?;
        self.bound.pop();

        Ok(body)
    }
}

#[derive(Default)]
struct CollectScopes {
    foralls: Vec<ForallScope>,
    current: Option<usize>,
    in_kind: bool,
    uses: FxHashMap<u32, FxHashSet<Option<usize>>>,
}

impl CollectScopes {
    fn collect_kind<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        kind: TypeId,
    ) -> QueryResult<()>
    where
        Q: ExternalQueries,
    {
        let in_kind = mem::replace(&mut self.in_kind, true);
        fold_type(state, context, kind, self)?;
        self.in_kind = in_kind;

        Ok(())
    }
}

impl TypeFold for CollectScopes {
    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.has_unification()
    }

    fn transform<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        match *t {
            Type::Unification(unification_id) => {
                self.uses.entry(unification_id).or_default().insert(self.current);

                Ok(FoldAction::Continue)
            }
            Type::Forall(binder_id, inner) => {
                let ForallBinder { name, kind, .. } = context.lookup_forall_binder(binder_id);
                self.collect_kind(state, context, kind)?;
                self.fold_forall_body(state, context, name, inner)?;

                Ok(FoldAction::Replace(id))
            }
            Type::Rigid(_, _, kind) => {
                self.collect_kind(state, context, kind)?;

                Ok(FoldAction::Replace(id))
            }
            _ => Ok(FoldAction::Continue),
        }
    }

    fn fold_forall_body<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        name: Name,
        body: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let parent = self.current;
        self.current = Some(self.foralls.len());
        self.foralls.push(ForallScope { name, parent, in_kind: self.in_kind });

        let body = fold_type(state, context, body, self)?;
        self.current = parent;

        Ok(body)
    }
}

struct QuantifyScoped {
    next_forall: usize,
    scoped: FxHashMap<usize, Vec<u32>>,
    introduced: FxHashSet<TypeId>,
}

impl TypeFold for QuantifyScoped {
    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.has_unification()
    }

    fn transform<Q>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        id: TypeId,
        _t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        if self.introduced.contains(&id) {
            Ok(FoldAction::Replace(id))
        } else {
            Ok(FoldAction::Continue)
        }
    }

    fn fold_forall_body<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        _name: Name,
        body: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let forall = self.next_forall;
        self.next_forall += 1;

        let body = fold_type(state, context, body, self)?;
        let Some(unsolved) = self.scoped.remove(&forall) else {
            return Ok(body);
        };

        let GeneralisedType { type_id, parameters } =
            generalise_unsolved_with_parameters(state, context, body, &unsolved)?;
        self.introduced.extend(parameters.iter().map(|parameter| parameter.rigid));

        Ok(type_id)
    }
}

pub struct GeneralisedType {
    pub type_id: TypeId,
    pub parameters: Vec<GeneralisedParameter>,
}

pub struct GeneralisedParameter {
    pub binder: crate::core::ForallBinderId,
    pub rigid: TypeId,
}

pub fn generalise_unsolved_with_parameters<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    unsolved: &[u32],
) -> QueryResult<GeneralisedType>
where
    Q: ExternalQueries,
{
    if unsolved.is_empty() {
        return Ok(GeneralisedType { type_id: id, parameters: Vec::new() });
    }

    let mut quantified = id;
    let mut parameters = Vec::with_capacity(unsolved.len());

    // All rigid type variables in a single generalisation share the same
    // depth, one level deeper than the ambient scope. Note that the depth
    // refers to the nesting level of forall scopes with respect to higher
    // rank types, not the number of bindings introduced. For example,
    //
    //   forall a b. a -> b -> a
    //
    // has `a` and `b` on the same depth, whereas,
    //
    //   forall a. (forall r. ST r a) -> a
    //   forall a. a -> (forall b. b -> a)
    //
    // have `r` and `b` one level deeper. Note that the latter example is
    // actually still a Rank-1 type; a forall can be floated trivially when
    // it occurs to the right of the function arrow.
    //
    //   forall a. a -> (forall b. b -> a)
    //   forall a b. a -> b -> a
    //
    // See also: https://wiki.haskell.org/Rank-N_types
    let depth = state.depth.increment();

    for &unification_id in unsolved.iter() {
        let entry = *state.unifications.get(unification_id);
        let kind = entry.kind;

        let (rigid, name, kind) = match entry.state() {
            UnificationState::Unsolved => {
                let name = state.names.fresh();
                if let Some(binder_id) = entry.origin() {
                    let binder = context.lookup_forall_binder(binder_id);
                    if let Some(text) = toolkit::lookup_name(state, context, binder.name)? {
                        state.checked.names.insert(name, text);
                    }
                }
                let rigid = context.intern_rigid(name, depth, kind);
                state.unifications.solve(unification_id, rigid);
                (rigid, name, kind)
            }
            UnificationState::Solved(solution) => {
                let solution = normalise::expand(state, context, solution)?;
                let Type::Rigid(name, _, kind) = *context.lookup_type(solution) else {
                    continue;
                };
                (solution, name, kind)
            }
        };

        let binder = ForallBinder { visible: false, name, kind };
        let binder = context.intern_forall_binder(binder);
        quantified = context.intern_forall(binder, quantified);
        parameters.push(GeneralisedParameter { binder, rigid });
    }

    parameters.reverse();
    let type_id = zonk::zonk(state, context, quantified)?;
    Ok(GeneralisedType { type_id, parameters })
}

/// Generalises a given type. See also module-level documentation.
pub fn generalise<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let unsolved = unsolved_unifications(state, context, id)?;
    generalise_unsolved(state, context, id, &unsolved)
}

#[derive(Default)]
pub struct ConstraintErrors {
    pub ambiguous: Vec<CanonicalConstraintId>,
    pub unsatisfied: Vec<ConstraintInScope>,
}

pub struct ConstrainedByResiduals {
    pub type_id: TypeId,
    pub constraints: Vec<GeneralisedConstraint>,
}

pub fn constrain_using_residuals<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    unconstrained: TypeId,
    mut residuals: Vec<ConstraintInScope>,
    errors: &mut ConstraintErrors,
) -> QueryResult<ConstrainedByResiduals>
where
    Q: ExternalQueries,
{
    if residuals.is_empty() {
        return Ok(ConstrainedByResiduals { type_id: unconstrained, constraints: Vec::new() });
    }

    for residual in residuals.iter_mut() {
        *residual = residual.zonk(state, context)?;
    }

    let (residuals, partial) = prune_partial(state, context, residuals);
    let residuals = prune_unsatisfied(state, context, residuals, errors)?;
    let residuals = prune_ambiguous(state, context, unconstrained, residuals, errors)?;

    let residuals = partial.into_iter().chain(residuals);
    let residuals = residuals.sorted_by(|left, right| {
        state.derivations.compare(left.evidence.wanted, right.evidence.wanted)
    });
    let generalised = residuals.collect_vec();
    let constraints = finalise_generalised_constraints(state, context, generalised, errors)?;
    let constrained = constraints.iter().rfold(unconstrained, |inner, constraint| {
        context.intern_constrained(constraint.constraint, inner)
    });

    Ok(ConstrainedByResiduals { type_id: constrained, constraints })
}

type PrunedPartial = (Vec<ConstraintInScope>, Option<ConstraintInScope>);

fn prune_partial<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    pending: Vec<ConstraintInScope>,
) -> PrunedPartial
where
    Q: ExternalQueries,
{
    let mut residuals = Vec::new();
    let mut partial: Option<ConstraintInScope> = None;

    for constraint in pending {
        if constraint.is_partial(state, context) {
            if let Some(existing) = &partial {
                let residual = constraint.evidence.wanted;
                let existing = existing.evidence.wanted;
                state.checked.evidence.merge_duplicate(residual, existing);
            } else {
                partial = Some(constraint);
            }
        } else {
            residuals.push(constraint);
        }
    }

    (residuals, partial)
}

type PrunedUnsatisfied = Vec<(ConstraintInScope, FxHashSet<u32>)>;

fn prune_unsatisfied<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraints: Vec<ConstraintInScope>,
    errors: &mut ConstraintErrors,
) -> QueryResult<PrunedUnsatisfied>
where
    Q: ExternalQueries,
{
    let mut residuals = Vec::new();

    for constraint in constraints {
        let canonical = state.canonicals.type_id(context, constraint.key.wanted);

        let unification: FxHashSet<u32> =
            collect_unification(state, context, canonical)?.nodes().collect();

        // A residual without unification variables is unsatisfied.
        // Mark its evidence as an error and queue a diagnostic.
        if unification.is_empty() || mentions_deeper_rigid(state, context, canonical)? {
            errors.unsatisfied.push(constraint);
        } else {
            residuals.push((constraint, unification));
        }
    }

    Ok(residuals)
}

fn mentions_deeper_rigid<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    struct MentionsDeeperRigid {
        depth: Depth,
        bound: FxHashSet<Name>,
        mentions: bool,
    }

    impl TypeWalker for MentionsDeeperRigid {
        fn visit<Q>(
            &mut self,
            _state: &mut CheckState,
            _context: &CheckContext<Q>,
            _id: TypeId,
            t: &Type,
        ) -> QueryResult<WalkAction>
        where
            Q: ExternalQueries,
        {
            if let Type::Rigid(name, depth, _) = t
                && *depth > self.depth
                && !self.bound.contains(name)
            {
                self.mentions = true;
                Ok(WalkAction::Break)
            } else {
                Ok(WalkAction::Continue)
            }
        }

        fn visit_binder(&mut self, binder: &ForallBinder) {
            self.bound.insert(binder.name);
        }

        fn may_visit(&self, flags: TypeFlags) -> bool {
            flags.has_variables()
        }
    }

    let mut walker =
        MentionsDeeperRigid { depth: state.depth, bound: FxHashSet::default(), mentions: false };
    walk_type(state, context, id, &mut walker)?;
    Ok(walker.mentions)
}

type PrunedAmbiguous = Vec<ConstraintInScope>;

fn prune_ambiguous<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    unconstrained: TypeId,
    pending: Vec<(ConstraintInScope, FxHashSet<u32>)>,
    errors: &mut ConstraintErrors,
) -> QueryResult<PrunedAmbiguous>
where
    Q: ExternalQueries,
{
    type ConstraintMap = FxHashMap<CanonicalConstraintId, ConstraintInScope>;

    let mut reachable_variables: FxHashSet<u32> =
        collect_unification(state, context, unconstrained)?.nodes().collect();

    let mut constraints = ConstraintMap::default();
    let mut current = pending;

    while !current.is_empty() {
        // A constraint is reachable if it contains unfiication variables
        // in the type being constrained, otherwise, it is unreachable.
        let (reachable, unreachable): (Vec<_>, Vec<_>) =
            current.into_iter().partition(|(_, unification)| {
                unification.iter().any(|variable| reachable_variables.contains(variable))
            });

        // If there are no more reachable constraints, mark the evidence
        // of unreachable constraints errors and queue the diagnostics.
        if reachable.is_empty() {
            for (constraint, _) in unreachable {
                if compiler::is_warn_constraint(state, context, constraint.key.wanted) {
                    errors.unsatisfied.push(constraint);
                    continue;
                }

                state.checked.evidence.mark_error(constraint.evidence.wanted);

                let kind = constraint.unsatisfied_error(state, context)?;
                if let ErrorKind::Constraint(ConstraintErrorKind::CustomFailure { .. }) = kind {
                    errors.unsatisfied.push(constraint);
                } else {
                    errors.ambiguous.push(constraint.key.wanted);
                }
            }
            break;
        }

        // Reachable constraints are recorded, and duplicate evidences
        // are merged. Their unification variables extend the current
        // unification variable graph. This extension enables transitive
        // solving such as in `F ?a ?b => G ?b ?c => ?a`, where `?b`
        // becomes reachable via `?a`.
        for (constraint, unification) in reachable {
            if let Some(existing) = constraints.get(&constraint.key.wanted) {
                let constraint = constraint.evidence.wanted;
                let existing = existing.evidence.wanted;
                state.checked.evidence.merge_duplicate(constraint, existing);
            } else {
                constraints.insert(constraint.key.wanted, constraint);
            }
            reachable_variables.extend(unification);
        }

        current = unreachable;
    }

    Ok(constraints.into_values().collect())
}

pub struct GeneralisedConstraint {
    pub constraint: TypeId,
    pub binder: EvidenceBinderId,
}

enum Residual {
    Single(CanonicalConstraintId, EvidenceVarId),
    Services { row: TypeId, members: Vec<(TypeId, EvidenceVarId)> },
}

fn group_services<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    retained: Vec<ConstraintInScope>,
) -> QueryResult<Vec<Residual>>
where
    Q: ExternalQueries,
{
    let mut residuals = Vec::new();

    'constraints: for constraint in retained {
        let wanted = constraint.evidence.wanted;
        let Some([service, row]) = bundles::inferred_service(state, context, &constraint)? else {
            residuals.push(Residual::Single(constraint.key.wanted, wanted));
            continue;
        };

        for residual in &mut residuals {
            let Residual::Services { row: existing, members } = residual else { continue };
            if *existing != row
                && !matching::types_equal(state, context, *existing, row)?.is_match()
            {
                continue;
            }

            for &(member, representative) in members.iter() {
                if matching::types_equal(state, context, member, service)?.is_match() {
                    state.checked.evidence.merge_duplicate(wanted, representative);
                    continue 'constraints;
                }
            }

            members.push((service, wanted));
            continue 'constraints;
        }

        residuals.push(Residual::Services { row, members: vec![(service, wanted)] });
    }

    Ok(residuals)
}

fn is_message_variable<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: &ConstraintInScope,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let arguments = state.canonicals[constraint.key.wanted].expect_type_arguments();
    let Some([message]) = arguments else {
        return Ok(false);
    };

    let message = normalise::expand(state, context, message)?;
    Ok(matches!(context.lookup_type(message), Type::Unification(_)))
}

fn finalise_generalised_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraints: Vec<ConstraintInScope>,
    errors: &mut ConstraintErrors,
) -> QueryResult<Vec<GeneralisedConstraint>>
where
    Q: ExternalQueries,
{
    let MinimisedBySuperclasses { retained, dropped } =
        minimise_by_superclasses(state, context, constraints)?;

    let mut generalisable = Vec::new();

    for constraint in retained {
        if compiler::is_fail_constraint(state, context, constraint.key.wanted)
            && !is_message_variable(state, context, &constraint)?
        {
            errors.unsatisfied.push(constraint);
        } else {
            generalisable.push(constraint);
        }
    }

    let mut evidences = Vec::new();
    let mut generalised = Vec::new();

    let mut bind = |state: &mut CheckState, canonical| {
        let constraint = state.canonicals.type_id(context, canonical);

        // These binders belong to the declaration, not the surrounding implication.
        let binder = state.checked.evidence.fresh_binder(constraint);
        let proof = state.checked.evidence.allocate(Evidence::Given(binder));

        evidences.push((canonical, proof));
        generalised.push(GeneralisedConstraint { constraint, binder });
        proof
    };

    for residual in group_services(state, context, generalisable)? {
        match residual {
            Residual::Single(constraint, wanted) => {
                let proof = bind(state, constraint);
                state.checked.evidence.solve(wanted, proof);
            }
            Residual::Services { row, members } => {
                let services = members.iter().map(|&(service, _)| service);
                let bundle = bundles::bundle(context, services);
                let constraint = bundles::has_constraint(state, context, bundle, row);
                let parent = bind(state, constraint);

                if let &[(_, wanted)] = members.as_slice() {
                    state.checked.evidence.solve(wanted, parent);
                    continue;
                }

                for (index, (_, wanted)) in members.into_iter().enumerate() {
                    let member = Evidence::ServiceMember { parent, index };
                    let projection = state.checked.evidence.allocate(member);
                    state.checked.evidence.solve(wanted, projection);
                }
            }
        }
    }

    if dropped.is_empty() {
        return Ok(generalised);
    }

    let projections = elaborate::elaborate_superclasses_with_evidence(state, context, &evidences)?;
    let projections = projections.into_iter().collect::<FxHashMap<_, _>>();

    for constraint in dropped {
        if let Some(evidence) = projections.get(&constraint.key.wanted) {
            state.checked.evidence.solve(constraint.evidence.wanted, *evidence);
        } else {
            state.checked.evidence.mark_error(constraint.evidence.wanted);
        }
    }

    Ok(generalised)
}

struct MinimisedBySuperclasses {
    retained: Vec<ConstraintInScope>,
    dropped: Vec<ConstraintInScope>,
}

fn minimise_by_superclasses<Q>(
    state: &mut CheckState,
    context: &CheckContext<'_, Q>,
    constraints: Vec<ConstraintInScope>,
) -> QueryResult<MinimisedBySuperclasses>
where
    Q: ExternalQueries,
{
    let mut superclasses = FxHashSet::default();

    for constraint in &constraints {
        for superclass in
            elaborate::elaborate_superclasses(state, context, &[constraint.key.wanted])?
        {
            if superclass != constraint.key.wanted {
                superclasses.insert(superclass);
            }
        }
    }

    let (retained, dropped): (Vec<_>, Vec<_>) = constraints
        .into_iter()
        .partition(|constraint| !superclasses.contains(&constraint.key.wanted));

    Ok(MinimisedBySuperclasses { retained, dropped })
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum ImplicitOrUnification {
    Implicit(Name, TypeId),
    Unification(u32, TypeId),
}

#[derive(Default)]
struct GeneraliseImplicit {
    owner: Option<ImplicitOrUnification>,
    graph: DiGraphMap<ImplicitOrUnification, ()>,
    bound: FxHashSet<Name>,
}

impl TypeWalker for GeneraliseImplicit {
    fn visit<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<WalkAction>
    where
        Q: ExternalQueries,
    {
        match t {
            Type::Rigid(name, _, kind) => {
                let next_owner = ImplicitOrUnification::Implicit(*name, *kind);
                let prev_owner = self.owner.replace(next_owner);

                self.graph.add_node(next_owner);
                if let Some(prev_owner) = prev_owner {
                    self.graph.add_edge(prev_owner, next_owner, ());
                }

                walk_type(state, context, *kind, self)?;
                self.owner = prev_owner;
            }
            Type::Unification(id) => {
                let UnificationEntry { kind, .. } = state.unifications.get(*id);

                let next_owner = ImplicitOrUnification::Unification(*id, *kind);
                let prev_owner = self.owner.replace(next_owner);

                self.graph.add_node(next_owner);
                if let Some(prev_owner) = prev_owner {
                    self.graph.add_edge(prev_owner, next_owner, ());
                }

                walk_type(state, context, *kind, self)?;
                self.owner = prev_owner;
            }
            _ => {}
        }
        Ok(WalkAction::Continue)
    }

    fn visit_binder(&mut self, binder: &ForallBinder) {
        self.bound.insert(binder.name);
    }

    fn may_visit(&self, flags: TypeFlags) -> bool {
        flags.has_variables()
    }
}

pub fn generalise_implicit<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let mut walker = GeneraliseImplicit::default();
    walk_type(state, context, id, &mut walker)?;

    let Ok(implicits_unifications) = algo::toposort(&walker.graph, None) else {
        return Ok(context.unknown("invalid recursive graph"));
    };

    let depth = state.depth.increment();

    let mut binders = Vec::new();
    for implicit_unification in implicits_unifications {
        match implicit_unification {
            ImplicitOrUnification::Implicit(name, kind) => {
                binders.push(ForallBinder { visible: false, name, kind })
            }
            ImplicitOrUnification::Unification(id, kind) => {
                let origin = state.unifications.get(id).origin();
                let name = state.names.fresh();
                if let Some(binder_id) = origin {
                    let binder = context.lookup_forall_binder(binder_id);
                    if let Some(text) = toolkit::lookup_name(state, context, binder.name)? {
                        state.checked.names.insert(name, text);
                    }
                }
                let rigid = context.intern_rigid(name, depth, kind);
                state.unifications.solve(id, rigid);
                binders.push(ForallBinder { visible: false, name, kind })
            }
        }
    }

    let id = binders.into_iter().fold(id, |inner, binder| {
        let binder = context.intern_forall_binder(binder);
        context.intern_forall(binder, inner)
    });

    zonk::zonk(state, context, id)
}
