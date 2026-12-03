//! Implements the constraint solver for PureScript.
//!
//! The [`solve_implication`] function is the entrypoint for solving the root
//! [`Implication`]; the [`solve_implication_id`] function solves a single
//! [`Implication`] with respect to inheritance; and the [`solve_constraints`]
//! function implements the equality-driven constraint solver.
//!
//! [`Implication`]: crate::implication::Implication

pub mod bundles;
pub mod canonical;
pub mod compiler;
pub mod elaborate;
pub mod instances;
pub mod matching;

pub use canonical::{CanonicalConstraint, CanonicalConstraintId, Canonicals};

use std::collections::VecDeque;
use std::mem;
use std::rc::Rc;

use building_types::QueryResult;
use indexmap::IndexMap;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use smallvec::{SmallVec, smallvec};

use crate::context::CheckContext;
use crate::core::fd::{Positions, compute_closure, get_functional_dependencies};
use crate::core::{TypeId, generalise, toolkit, unification};
use crate::error::{
    CapabilityErrorKind, CheckingError, ConstraintErrorKind, ErrorCrumb, ErrorKind, TermErrorKind,
};
use crate::evidence::{Evidence, EvidenceId, EvidenceVarId};
use crate::implication::{GivenConstraint, ImplicationId, Patterns, WantedConstraint};
use crate::state::{CheckState, CrumbTrail, UnificationState};
use crate::{ExternalQueries, Type};

pub fn solve_implication<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
) -> QueryResult<Vec<ConstraintInScope>>
where
    Q: ExternalQueries,
{
    let implication = state.implications.current();
    let root = &state.implications[implication];
    if root.given.is_empty()
        && root.wanted.is_empty()
        && root.patterns.is_empty()
        && root.children.is_empty()
    {
        return Ok(Vec::new());
    }
    let constraints = collect_constraints(state, context, implication)?;
    solve_constraints(state, context, constraints)
}

pub struct Work {
    unifications: Vec<(TypeId, TypeId)>,
    unclassified: VecDeque<ConstraintInScope>,
    constraints: VecDeque<ConstraintInScope>,
}

impl Work {
    fn new(unclassified: VecDeque<ConstraintInScope>) -> Work {
        Work { unifications: Vec::new(), unclassified, constraints: VecDeque::default() }
    }

    fn schedule_match<Constraints>(
        &mut self,
        unifications: Vec<(TypeId, TypeId)>,
        constraints: Constraints,
    ) where
        Constraints: IntoIterator<Item = ConstraintInScope>,
    {
        debug_assert!(self.unifications.is_empty());
        self.unifications = unifications;
        self.extend_constraints(constraints);
    }

    fn extend_constraints<Constraints>(&mut self, constraints: Constraints)
    where
        Constraints: IntoIterator<Item = ConstraintInScope>,
    {
        self.unclassified.extend(constraints);
    }

    fn pop_next<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
    ) -> QueryResult<Option<ConstraintInScope>>
    where
        Q: ExternalQueries,
    {
        while let Some(constraint) = self.unclassified.pop_front() {
            if (self.constraints.is_empty() && self.unclassified.is_empty())
                || is_improving_constraint(state, context, constraint.key.wanted)?
            {
                return Ok(Some(constraint));
            }

            self.constraints.push_back(constraint);
        }

        Ok(self.constraints.pop_front())
    }
}

type Stuck = FxHashMap<u32, Vec<ConstraintInScope>>;
type ConstraintSet = IndexMap<ConstraintKey, ConstraintEvidence, FxBuildHasher>;
type Skolem = Vec<ConstraintInScope>;

fn fresh_scoped_constraints(
    state: &mut CheckState,
    parent: &ConstraintInScope,
    constraints: Vec<CanonicalConstraintId>,
) -> impl ExactSizeIterator<Item = ConstraintInScope> {
    constraints.into_iter().map(move |wanted| {
        let wanted_evidence = state.checked.evidence.fresh_variable();
        let given = Rc::clone(&parent.key.given);
        let given_evidence = Rc::clone(&parent.evidence.given);
        let crumbs = parent.evidence.crumbs;
        ConstraintInScope::new(
            parent.key.scope,
            given,
            wanted,
            given_evidence,
            wanted_evidence,
            crumbs,
        )
    })
}

fn insert_unique_constraint(
    state: &mut CheckState,
    constraints: &mut ConstraintSet,
    constraint: ConstraintInScope,
) {
    let ConstraintInScope { key, evidence } = constraint;
    if let Some(existing) = constraints.get(&key) {
        state.checked.evidence.merge_duplicate(evidence.wanted, existing.wanted);
    } else {
        constraints.insert(key, evidence);
    }
}

fn is_improving_constraint<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: CanonicalConstraintId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let determined = determined_arguments(state, context, constraint)?;
    Ok(!determined.is_empty())
}

fn determined_arguments<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: CanonicalConstraintId,
) -> QueryResult<Vec<TypeId>>
where
    Q: ExternalQueries,
{
    let CanonicalConstraint { file_id, type_id, arguments } = state.canonicals[constraint].clone();
    let functional_dependencies = get_functional_dependencies(state, context, file_id, type_id)?;

    if functional_dependencies.is_empty() {
        return Ok(Vec::new());
    }

    let arguments = matching::type_arguments(&arguments);

    let mut known_positions = Positions::default();
    for (position, &argument) in arguments.iter().enumerate() {
        if !matching::is_blocked(state, context, argument)? {
            known_positions.insert(position);
        }
    }

    if known_positions.len() == arguments.len() {
        return Ok(Vec::new());
    }

    // Every position that is not known is blocked, so the constraint is
    // improving when functional dependencies determine one of them.
    let closure = compute_closure(&functional_dependencies, &known_positions);
    let determined = arguments.into_iter().enumerate().filter_map(|(position, argument)| {
        let is_determined = closure.contains(position) && !known_positions.contains(position);
        is_determined.then_some(argument)
    });

    Ok(determined.collect())
}

fn ignore_unknown_wanted<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    work: &mut Work,
    constraint: &ConstraintInScope,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    if !canonical::contains_unknown(state, context, constraint.key.wanted)? {
        return Ok(false);
    }

    let wanted = state.canonicals.type_id(context, constraint.key.wanted);
    state.absorb_unknown(wanted);
    state.checked.evidence.mark_error(constraint.evidence.wanted);

    let unknown = context.unknown("ignored constraint");
    for argument in determined_arguments(state, context, constraint.key.wanted)? {
        for id in generalise::unsolved_unifications(state, context, argument)? {
            let unification = context.queries.intern_type(Type::Unification(id));
            work.unifications.push((unification, unknown));
        }
    }

    Ok(true)
}

fn wake_constraints(work: &mut Work, stuck: &mut Stuck, state: &mut CheckState) {
    let mut awake = ConstraintSet::default();

    stuck.retain(|&id, constraints| {
        if let UnificationState::Solved(_) = state.unifications.get(id).state {
            for constraint in constraints.iter().cloned() {
                insert_unique_constraint(state, &mut awake, constraint);
            }
            false
        } else {
            true
        }
    });

    if awake.is_empty() {
        return;
    }

    // For each constraint in the constraint set;
    for constraints in stuck.values_mut() {
        // keep only the constraints that are not awake;
        constraints.retain(|constraint| {
            if let Some(existing) = awake.get(&constraint.key) {
                state.checked.evidence.merge_duplicate(constraint.evidence.wanted, existing.wanted);
                false
            } else {
                true
            }
        });
    }

    // and keep only the non-empty constraint sets.
    stuck.retain(|_, constraints| !constraints.is_empty());

    let awake = awake.into_iter().map(ConstraintInScope::from_parts);
    work.extend_constraints(awake);
}

fn solve_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraints: VecDeque<ConstraintInScope>,
) -> QueryResult<Vec<ConstraintInScope>>
where
    Q: ExternalQueries,
{
    let mut work = Work::new(constraints);
    let mut stuck = Stuck::default();
    let mut skolem = Skolem::default();
    let mut residuals = Vec::new();
    let mut search = instances::InstanceChains::default();
    let mut last_wake = state.unifications.solution_count();
    let mut already_solved = false;

    'work: loop {
        let mut has_unification = false;
        for (t1, t2) in mem::take(&mut work.unifications) {
            has_unification |= unification::unify(state, context, t1, t2)?;
        }

        if has_unification {
            if !stuck.is_empty() {
                let changed = already_solved
                    || state
                        .unifications
                        .solved_since(last_wake)
                        .is_none_or(|mut changes| changes.any(|id| stuck.contains_key(&id)));
                if changed {
                    wake_constraints(&mut work, &mut stuck, state);
                } else {
                    debug_assert!(
                        stuck
                            .keys()
                            .all(|&id| state.unifications.get(id).state
                                == UnificationState::Unsolved)
                    );
                }
            }
            already_solved = false;
            last_wake = state.unifications.solution_count();
            work.extend_constraints(mem::take(&mut skolem));
        }

        let Some(constraint) = work.pop_next(state, context)? else {
            break 'work;
        };

        if ignore_unknown_wanted(state, context, &mut work, &constraint)? {
            continue 'work;
        }

        let mut blocked = FxHashSet::default();
        let mut blocked_on_skolem = false;

        let wanted = matching::Wanted::new(state, context, constraint.key.wanted)?;

        for (provided, provided_evidence) in constraint.given() {
            match matching::match_provided(state, context, &wanted, provided)? {
                matching::MatchInstance::Match { unifications, constraints } => {
                    state.checked.evidence.solve(constraint.evidence.wanted, provided_evidence);
                    let constraints = fresh_scoped_constraints(state, &constraint, constraints);
                    work.schedule_match(unifications, constraints);
                    continue 'work;
                }
                matching::MatchInstance::Stuck { stuck, skolem } => {
                    blocked.extend(stuck);
                    blocked_on_skolem |= skolem;
                }
                matching::MatchInstance::Apart => (),
            }
        }

        let given = constraint.key.given.iter().copied();
        match compiler::match_compiler_instance(state, context, constraint.key.wanted, given)? {
            Some(compiler::CompilerMatch::Match { unifications, constraints, resolution }) => {
                let solve_with_evidence = |state: &mut CheckState, evidence: Evidence| {
                    let evidence = state.checked.evidence.allocate(evidence);
                    state.checked.evidence.solve(constraint.evidence.wanted, evidence);
                };

                match resolution {
                    compiler::CompilerResolution::Trivial => {
                        solve_with_evidence(state, Evidence::Trivial);
                    }
                    compiler::CompilerResolution::Synthesized => {
                        let evidence = compiler::synthesized_evidence_for_constraint(
                            state,
                            context,
                            constraint.key.wanted,
                        )?;
                        solve_with_evidence(state, Evidence::Synthesized(evidence));
                    }
                    compiler::CompilerResolution::Warning { message_id } => {
                        let kind = ConstraintErrorKind::CustomWarning { message_id }.into();
                        let crumbs = state.crumb_trails.materialize(constraint.evidence.crumbs);
                        state.checked.errors.push(CheckingError { kind, crumbs });
                        solve_with_evidence(state, Evidence::Trivial);
                    }
                    compiler::CompilerResolution::Failure(kind) => {
                        let crumbs = state.crumb_trails.materialize(constraint.evidence.crumbs);
                        state.checked.errors.push(CheckingError { kind, crumbs });
                        state.checked.evidence.mark_error(constraint.evidence.wanted);
                    }
                }

                let constraints = fresh_scoped_constraints(state, &constraint, constraints);
                work.schedule_match(unifications, constraints);
                continue 'work;
            }
            Some(compiler::CompilerMatch::Stuck { stuck, skolem }) => {
                blocked.extend(stuck);
                blocked_on_skolem |= skolem;
            }
            Some(compiler::CompilerMatch::Apart) | None => (),
        }

        instances::matching_chains(state, context, &wanted, &mut search)?;
        'chain: for chain in search.chains() {
            for candidate in chain {
                match matching::match_declared(state, context, &wanted, candidate)? {
                    matching::MatchInstance::Match { unifications, constraints } => {
                        let constraints = fresh_scoped_constraints(state, &constraint, constraints);
                        let mut subgoals = Vec::with_capacity(constraints.len());
                        work.schedule_match(
                            unifications,
                            constraints.inspect(|constraint| {
                                subgoals.push(constraint.evidence.wanted);
                            }),
                        );
                        let origin = candidate.origin;
                        let evidence = if subgoals.is_empty() {
                            let evidence =
                                *state.constant_instances.entry(origin).or_insert_with(|| {
                                    state
                                        .checked
                                        .evidence
                                        .allocate(Evidence::Instance { origin, subgoals })
                                });
                            debug_assert_eq!(
                                state.checked.evidence[evidence],
                                Evidence::Instance { origin, subgoals: Vec::new() }
                            );
                            evidence
                        } else {
                            state.checked.evidence.allocate(Evidence::Instance { origin, subgoals })
                        };
                        state.checked.evidence.solve(constraint.evidence.wanted, evidence);
                        continue 'work;
                    }
                    matching::MatchInstance::Stuck { stuck, skolem } => {
                        blocked.extend(stuck);
                        blocked_on_skolem |= skolem;
                        continue 'chain;
                    }
                    matching::MatchInstance::Apart => (),
                }
            }
        }

        // If no candidate matched, the candidate search itself may also be incomplete
        // due to unsolved unification variables; we will wait for them to be solved.
        blocked.extend(search.blocking.drain(..));

        if blocked.is_empty() {
            if blocked_on_skolem {
                skolem.push(constraint);
            } else {
                residuals.push(constraint);
            }
        } else {
            for id in blocked {
                already_solved |= state.unifications.get(id).state != UnificationState::Unsolved;
                let constraint = ConstraintInScope::clone(&constraint);
                stuck.entry(id).or_default().push(constraint);
            }
        }
    }

    let mut unique_residuals = ConstraintSet::default();
    for residual in residuals {
        insert_unique_constraint(state, &mut unique_residuals, residual);
    }

    for (_, constraints) in stuck {
        for constraint in constraints {
            insert_unique_constraint(state, &mut unique_residuals, constraint);
        }
    }
    for constraint in skolem {
        insert_unique_constraint(state, &mut unique_residuals, constraint);
    }

    let mut reported_residuals = Vec::with_capacity(unique_residuals.len());
    for residual in unique_residuals.into_iter().map(ConstraintInScope::from_parts) {
        // Unknown types replace errors that are reported elsewhere, so the
        // constraints that mention them are left unsolved without an error.
        if canonical::contains_unknown(state, context, residual.key.wanted)? {
            let wanted = state.canonicals.type_id(context, residual.key.wanted);
            state.absorb_unknown(wanted);
            state.checked.evidence.mark_error(residual.evidence.wanted);
        } else {
            reported_residuals.push(residual);
        }
    }

    Ok(reported_residuals)
}

#[derive(Clone)]
struct EvidenceInScope {
    constraints: SmallVec<[(CanonicalConstraintId, EvidenceId); 4]>,
    scope: ImplicationId,
}

impl EvidenceInScope {
    fn insert(&mut self, constraint: CanonicalConstraintId, evidence: EvidenceId) {
        if let Some((_, current)) =
            self.constraints.iter_mut().find(|(given, _)| *given == constraint)
        {
            *current = evidence;
        } else {
            self.constraints.push((constraint, evidence));
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ConstraintKey {
    pub scope: ImplicationId,
    pub given: Rc<[CanonicalConstraintId]>,
    pub wanted: CanonicalConstraintId,
}

#[derive(Clone)]
pub struct ConstraintEvidence {
    pub given: Rc<[EvidenceId]>,
    pub wanted: EvidenceVarId,
    /// Keep the wanted origin outside the key so locations do not prevent deduplication.
    pub crumbs: CrumbTrail,
}

#[derive(Clone)]
pub struct ConstraintInScope {
    pub key: ConstraintKey,
    pub evidence: ConstraintEvidence,
}

impl ConstraintInScope {
    fn new(
        scope: ImplicationId,
        given: Rc<[CanonicalConstraintId]>,
        wanted: CanonicalConstraintId,
        given_evidence: Rc<[EvidenceId]>,
        wanted_evidence: EvidenceVarId,
        crumbs: CrumbTrail,
    ) -> ConstraintInScope {
        assert_eq!(
            given.len(),
            given_evidence.len(),
            "critical violation: given constraints and evidence must correspond",
        );
        let key = ConstraintKey { scope, given, wanted };
        let evidence =
            ConstraintEvidence { given: given_evidence, wanted: wanted_evidence, crumbs };
        ConstraintInScope { key, evidence }
    }

    fn from_parts((key, evidence): (ConstraintKey, ConstraintEvidence)) -> ConstraintInScope {
        assert_eq!(
            key.given.len(),
            evidence.given.len(),
            "critical violation: given constraints and evidence must correspond",
        );
        ConstraintInScope { key, evidence }
    }

    pub fn given(&self) -> impl Iterator<Item = (CanonicalConstraintId, EvidenceId)> + '_ {
        assert_eq!(
            self.key.given.len(),
            self.evidence.given.len(),
            "critical violation: given constraints and evidence must correspond",
        );
        std::iter::zip(self.key.given.iter().copied(), self.evidence.given.iter().copied())
    }

    pub fn zonk<Q>(
        &self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
    ) -> QueryResult<ConstraintInScope>
    where
        Q: ExternalQueries,
    {
        let given =
            self.key.given.iter().map(|&given| canonical::zonk_canonical(state, context, given));

        let given = given.collect::<QueryResult<Rc<[_]>>>()?;
        let wanted = canonical::zonk_canonical(state, context, self.key.wanted)?;

        let given_evidence = Rc::clone(&self.evidence.given);
        Ok(ConstraintInScope::new(
            self.key.scope,
            given,
            wanted,
            given_evidence,
            self.evidence.wanted,
            self.evidence.crumbs,
        ))
    }

    pub fn canonical<Q>(&self, state: &CheckState, context: &CheckContext<Q>) -> TypeId
    where
        Q: ExternalQueries,
    {
        state.canonicals.type_id(context, self.key.wanted)
    }

    pub fn unsatisfied_error<Q>(&self, state: &CheckState, context: &CheckContext<Q>) -> ErrorKind
    where
        Q: ExternalQueries,
    {
        let canonical = &state.canonicals[self.key.wanted];
        if (canonical.file_id, canonical.type_id)
            == (context.iris_effect.file_id, context.iris_effect.has)
            && let Some([service, services]) = canonical.expect_type_arguments::<2>()
        {
            return CapabilityErrorKind::UnresolvedCapability { service, services }.into();
        }

        let given = self.key.given.iter().map(|&given| state.canonicals.type_id(context, given));
        let given = given.collect();
        let constraint = self.canonical(state, context);
        ConstraintErrorKind::NoInstanceFound { given, constraint }.into()
    }

    pub fn is_partial<Q>(&self, state: &CheckState, context: &CheckContext<Q>) -> bool
    where
        Q: ExternalQueries,
    {
        let Type::Constructor(file_id, type_id) = *context.lookup_type(context.prim.partial) else {
            unreachable!("critical violation: Partial is not Partial");
        };
        let constraint = &state.canonicals[self.key.wanted];
        constraint.file_id == file_id
            && constraint.type_id == type_id
            && constraint.arguments.is_empty()
    }
}

fn collect_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    root: ImplicationId,
) -> QueryResult<VecDeque<ConstraintInScope>>
where
    Q: ExternalQueries,
{
    let partial = canonical::canonicalise(state, context, context.prim.partial)?;

    let mut constraints = VecDeque::default();
    let evidence = EvidenceInScope { constraints: SmallVec::new(), scope: root };
    let mut stack: SmallVec<[_; 1]> = smallvec![(root, evidence)];

    while let Some((implication_id, mut evidence_in_scope)) = stack.pop() {
        let (given, wanted, children, patterns) = {
            let implication = &mut state.implications[implication_id];
            (
                mem::take(&mut implication.given),
                mem::take(&mut implication.wanted),
                mem::take(&mut implication.children),
                mem::take(&mut implication.patterns),
            )
        };

        let mut introduced_binders = SmallVec::<[_; 4]>::new();
        for GivenConstraint { constraint, evidence } in given {
            if let Some(given) = canonical::canonicalise(state, context, constraint)? {
                let canonical = state.canonicals.type_id(context, given);
                state.checked.evidence.bind_binder(evidence, canonical);

                if toolkit::contains_unknown(state, context, canonical)? {
                    state.absorb_unknown(canonical);
                    continue;
                }

                introduced_binders.push((given, evidence));

                let proof = state.checked.evidence.allocate(Evidence::Given(evidence));
                evidence_in_scope.insert(given, proof);
            }
        }

        if !introduced_binders.is_empty() {
            evidence_in_scope.scope = implication_id;
        }

        let elide_missing_patterns = !patterns.is_empty()
            && partial.is_some_and(|partial| {
                evidence_in_scope.constraints.iter().any(|&(given, _)| given == partial)
            });

        if !elide_missing_patterns {
            for Patterns { patterns, crumbs } in patterns {
                let kind = TermErrorKind::MissingPatterns { patterns }.into();
                state.checked.errors.push(CheckingError { kind, crumbs });
            }
        }

        if !wanted.is_empty() {
            let elaborate::ElaboratedGiven { given, substitution } =
                elaborate::elaborate_given(state, context, &evidence_in_scope.constraints)?;

            for (constraint, binder) in introduced_binders {
                let constraint =
                    canonical::substitute_canonical(state, context, &substitution, constraint)?;
                let canonical = state.canonicals.type_id(context, constraint);
                state.checked.evidence.bind_binder(binder, canonical);
            }

            for &(constraint, evidence) in &given {
                let binder = match &state.checked.evidence[evidence] {
                    Evidence::Given(binder) => Some(*binder),
                    _ => None,
                };
                if let Some(binder) = binder {
                    let canonical = state.canonicals.type_id(context, constraint);
                    state.checked.evidence.bind_binder(binder, canonical);
                }
            }

            let (given, given_evidence): (Rc<[_]>, Rc<[_]>) = if given.is_empty() {
                (Rc::default(), Rc::default())
            } else {
                (
                    given.iter().map(|pair| pair.0).collect(),
                    given.iter().map(|pair| pair.1).collect(),
                )
            };

            for WantedConstraint { mut constraint, evidence: wanted_evidence, mut crumbs } in wanted
            {
                while let Type::ConstraintOrigin(inner, origin) = *context.lookup_type(constraint) {
                    crumbs =
                        state.crumb_trails.extend(crumbs, ErrorCrumb::CapabilityBundle(origin));
                    constraint = inner;
                }
                if let Some(wanted) = canonical::canonicalise(state, context, constraint)? {
                    let given = Rc::clone(&given);
                    let given_evidence = Rc::clone(&given_evidence);
                    let wanted =
                        canonical::substitute_canonical(state, context, &substitution, wanted)?;
                    constraints.push_back(ConstraintInScope::new(
                        evidence_in_scope.scope,
                        given,
                        wanted,
                        given_evidence,
                        wanted_evidence,
                        crumbs,
                    ));
                } else {
                    state.checked.evidence.mark_error(wanted_evidence);
                }
            }
        }

        let mut children = children.into_iter();
        if let Some(first) = children.next() {
            stack.extend(children.rev().map(|child| (child, evidence_in_scope.clone())));
            stack.push((first, evidence_in_scope));
        }
    }

    Ok(constraints)
}
