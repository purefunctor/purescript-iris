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
pub mod derivation;
pub mod elaborate;
pub mod instances;
pub mod matching;
pub mod order;

pub use canonical::{CanonicalConstraint, CanonicalConstraintId, Canonicals};
pub use order::Derivations;

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, VecDeque};
use std::mem;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::Arc;

use building_types::QueryResult;
use indexmap::{IndexMap, IndexSet};
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::context::CheckContext;
use crate::core::constraint::compiler::prim_type_error::render_residual_warning;
use crate::core::constraint::derivation::{Derivation, DerivationKey, MAXIMUM_EQUAL_CONSTRAINTS};
use crate::core::fd::{Positions, compute_closure, get_functional_dependencies};
use crate::core::substitute::{NameToType, SubstituteName};
use crate::core::{ApplicationArgument, SmolStrId, TypeId, generalise, toolkit, unification, zonk};
use crate::error::{
    CheckingError, ConstraintErrorKind, ErrorCrumb, ErrorKind, ServiceErrorKind, TermErrorKind,
};
use crate::evidence::{Evidence, EvidenceId, EvidenceState, EvidenceVarId, Evidences};
use crate::implication::{GivenConstraint, ImplicationId, Patterns, WantedConstraint};
use crate::state::{CheckState, UnificationState};
use crate::{ExternalQueries, Type};

pub fn solve_implication<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    implication: ImplicationId,
) -> QueryResult<UnsolvedConstraints>
where
    Q: ExternalQueries,
{
    let collected = collect_constraints(state, context, implication)?;
    let CollectedConstraints { constraints, mut classless, given_classless } = collected;

    let residuals = solve_constraints(state, context, constraints, &mut classless)?;
    solve_classless(state, context, classless, &given_classless)?;

    Ok(UnsolvedConstraints { residuals, given_classless })
}

pub struct UnsolvedConstraints {
    pub residuals: Vec<ConstraintInScope>,
    pub given_classless: GivenClassless,
}

pub fn solve_improved<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    residuals: &mut Vec<ConstraintInScope>,
    given_classless: &GivenClassless,
    attempted: &mut AttemptedConstraints,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let mut improved = false;

    for residual in residuals.iter() {
        if let Some(key) = attempted.get_mut(&residual.evidence.wanted) {
            let zonked = residual.zonk(state, context)?;
            improved |= *key != zonked.key;
            *key = zonked.key;
        }
    }

    if !improved {
        return Ok(false);
    }

    let (waiting, settled): (Vec<_>, Vec<_>) = mem::take(residuals)
        .into_iter()
        .partition(|residual| attempted.contains_key(&residual.evidence.wanted));

    let waiting = VecDeque::from(waiting);
    let mut classless = Vec::new();
    *residuals = solve_constraints(state, context, waiting, &mut classless)?;
    residuals.extend(settled);
    solve_classless(state, context, classless, given_classless)?;

    Ok(true)
}

pub type AttemptedConstraints = FxHashMap<EvidenceVarId, ConstraintKey>;

pub struct Work {
    unifications: Vec<(TypeId, TypeId)>,
    coercions: Vec<(TypeId, TypeId)>,
    unclassified: VecDeque<ConstraintInScope>,
    constraints: VecDeque<ConstraintInScope>,
    derivations: FxHashMap<EvidenceVarId, Derivation>,
    equal_constraints: FxHashMap<DerivationKey, u32>,
}

impl Work {
    fn new(unclassified: VecDeque<ConstraintInScope>) -> Work {
        Work {
            unifications: Vec::new(),
            coercions: Vec::new(),
            unclassified,
            constraints: VecDeque::default(),
            derivations: FxHashMap::default(),
            equal_constraints: FxHashMap::default(),
        }
    }

    fn extend_from_parts<Unifications, Constraints>(
        &mut self,
        unifications: Unifications,
        constraints: Constraints,
    ) where
        Unifications: IntoIterator<Item = (TypeId, TypeId)>,
        Constraints: IntoIterator<Item = ConstraintInScope>,
    {
        self.unifications.extend(unifications);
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
            if is_improving_constraint(state, context, constraint.key.wanted)? {
                return Ok(Some(constraint));
            }

            self.constraints.push_back(constraint);
        }

        Ok(self.constraints.pop_front())
    }
}

type Stuck = BTreeMap<u32, Vec<ConstraintInScope>>;
type ConstraintSet = IndexMap<ConstraintKey, ConstraintEvidence, FxBuildHasher>;
type Skolem = Vec<ConstraintInScope>;

struct ScopedSubgoals {
    constraints: Vec<ConstraintInScope>,
    evidence: Vec<EvidenceVarId>,
}

fn fresh_scoped_constraint(
    state: &mut CheckState,
    parent: &ConstraintInScope,
    wanted: CanonicalConstraintId,
) -> ConstraintInScope {
    let wanted_evidence = state.checked.evidence.fresh_variable();
    let given = Rc::clone(&parent.key.given);
    let given_evidence = Rc::clone(&parent.evidence.given);
    let crumbs = Arc::clone(&parent.evidence.crumbs);
    let evidence = ConstraintEvidence { given: given_evidence, wanted: wanted_evidence, crumbs };

    state.derivations.derive(parent.evidence.wanted, wanted_evidence);
    state.derivation_positions.derive(parent, wanted_evidence);

    ConstraintInScope::new(parent.key.scope, given, wanted, evidence)
}

fn fresh_scoped_constraints(
    state: &mut CheckState,
    parent: &ConstraintInScope,
    constraints: Vec<CanonicalConstraintId>,
) -> Vec<ConstraintInScope> {
    let constraints =
        constraints.into_iter().map(|wanted| fresh_scoped_constraint(state, parent, wanted));
    constraints.collect()
}

fn fresh_scoped_subgoals<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    parent: &ConstraintInScope,
    subgoals: Vec<TypeId>,
    classless: &mut Vec<ClasslessConstraint>,
) -> QueryResult<ScopedSubgoals>
where
    Q: ExternalQueries,
{
    let mut constraints = Vec::with_capacity(subgoals.len());
    let mut evidence = Vec::with_capacity(subgoals.len());

    for constraint in subgoals {
        if let Some(wanted) = canonical::canonicalise(state, context, constraint)? {
            let constraint = fresh_scoped_constraint(state, parent, wanted);
            evidence.push(constraint.evidence.wanted);
            constraints.push(constraint);
        } else {
            let wanted_evidence = state.checked.evidence.fresh_variable();
            let crumbs = Arc::clone(&parent.evidence.crumbs);
            let wanted = WantedConstraint { constraint, evidence: wanted_evidence, crumbs };
            let scope = parent.key.scope;
            let given = Rc::clone(&parent.key.given);
            let given_evidence = Rc::clone(&parent.evidence.given);
            evidence.push(wanted_evidence);
            state.derivation_positions.derive(parent, wanted_evidence);
            classless.push(ClasslessConstraint { scope, given, given_evidence, wanted });
        }
    }

    Ok(ScopedSubgoals { constraints, evidence })
}

fn merge_duplicate_constraint(
    state: &mut CheckState,
    duplicate: &ConstraintEvidence,
    representative: &ConstraintEvidence,
) {
    if duplicate.wanted == representative.wanted {
        return;
    }

    state.derivations.merge_uses(duplicate, representative);
    state.derivations.merge_duplicate(duplicate.wanted, representative.wanted);
    state.checked.evidence.merge_duplicate(duplicate.wanted, representative.wanted);
}

fn insert_unique_constraint(
    state: &mut CheckState,
    constraints: &mut ConstraintSet,
    constraint: ConstraintInScope,
) {
    let ConstraintInScope { key, evidence } = constraint;
    if let Some(existing) = constraints.get(&key) {
        merge_duplicate_constraint(state, &evidence, existing);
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
) -> QueryResult<SmallVec<[TypeId; 2]>>
where
    Q: ExternalQueries,
{
    let CanonicalConstraint { file_id, type_id, arguments } = state.canonicals[constraint].clone();
    let functional_dependencies = get_functional_dependencies(state, context, file_id, type_id)?;

    if functional_dependencies.is_empty() {
        return Ok(SmallVec::new());
    }

    let arguments = arguments.iter().filter_map(|argument| match argument {
        ApplicationArgument::Type(id) => Some(*id),
        ApplicationArgument::Kind(_) => None,
    });
    let mut known_positions = Positions::default();
    let mut blocked = SmallVec::<[_; 2]>::new();
    for (position, argument) in arguments.enumerate() {
        if matching::is_blocked(state, context, argument)? {
            blocked.push((position, argument));
        } else {
            known_positions.insert(position);
        }
    }

    if blocked.is_empty() {
        return Ok(SmallVec::new());
    }

    let closure = compute_closure(&functional_dependencies, &known_positions);
    let determined = blocked
        .into_iter()
        .filter_map(|(position, argument)| closure.contains(position).then_some(argument));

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
    replace_determined_arguments(state, context, work, constraint, "ignored constraint")?;

    Ok(true)
}

fn replace_determined_arguments<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    work: &mut Work,
    constraint: &ConstraintInScope,
    reason: &str,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let unknown = context.unknown(reason);

    for argument in determined_arguments(state, context, constraint.key.wanted)? {
        for id in generalise::unsolved_unifications(state, context, argument)? {
            let unification = context.queries.intern_type(Type::Unification(id));
            work.unifications.push((unification, unknown));
        }
    }

    Ok(())
}

fn report_constraint_error(
    state: &mut CheckState,
    constraint: &ConstraintInScope,
    kind: ErrorKind,
) {
    let crumbs = Arc::clone(&constraint.evidence.crumbs);
    state.insert_unique_error(kind, crumbs);
    state.checked.evidence.mark_error(constraint.evidence.wanted);
}

fn report_custom_warning(
    state: &mut CheckState,
    constraint: &ConstraintInScope,
    message_id: SmolStrId,
) {
    for crumbs in state.derivations.uses(&constraint.evidence).into_values() {
        let kind = ConstraintErrorKind::CustomWarning { message_id }.into();
        state.checked.errors.push(CheckingError { kind, crumbs });
    }

    let evidence = state.checked.evidence.allocate(Evidence::Trivial);
    state.checked.evidence.solve(constraint.evidence.wanted, evidence);
}

fn is_endless(state: &CheckState, work: &Work, wanted: EvidenceVarId) -> bool {
    let root = state.derivation_positions.root(wanted);
    work.derivations.get(&root).is_some_and(|derivation| derivation.endless)
}

fn stop_endless_derivation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    work: &mut Work,
    constraint: &ConstraintInScope,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let ConstraintInScope { key, evidence } = constraint;

    let position = state.derivation_positions.position(constraint);
    let created = state.derivation_positions.created(position);

    if !position.is_tracked(created) {
        return Ok(false);
    }

    if is_endless(state, work, evidence.wanted) {
        state.checked.evidence.mark_error(evidence.wanted);

        return Ok(true);
    }

    let derivation = match work.derivations.entry(position.root) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => {
            entry.insert(Derivation::new(state, context, &key.given, position)?)
        }
    };

    if !derivation.endless {
        let shared = derivation.advance(state, context, position, key.wanted, created)?;

        let key = DerivationKey::clone(&derivation.key);

        if derivation.endless {
            state.endless_derivations.insert(key);
        } else if shared > 0 {
            let equal_constraints = work.equal_constraints.entry(key).or_default();

            *equal_constraints += shared;
            derivation.endless = *equal_constraints > MAXIMUM_EQUAL_CONSTRAINTS;
        }

        if !derivation.endless {
            return Ok(false);
        }
    }

    let root = derivation.abbreviated_root(state, context)?;
    let root = state.canonicals.type_id(context, root);

    let kind = ConstraintErrorKind::PossiblyInfiniteConstraint { constraint: root }.into();
    report_constraint_error(state, constraint, kind);

    Ok(true)
}

fn wake_constraints(work: &mut Work, stuck: &mut Stuck, state: &mut CheckState) {
    let mut awake = ConstraintSet::default();

    stuck.retain(|&id, constraints| {
        if let UnificationState::Solved(_) = state.unifications.get(id).state() {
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
                merge_duplicate_constraint(state, &constraint.evidence, existing);
                false
            } else {
                true
            }
        });
    }

    // and keep only the non-empty constraint sets.
    stuck.retain(|_, constraints| !constraints.is_empty());

    awake
        .sort_unstable_by(|_, left, _, right| state.derivations.compare(left.wanted, right.wanted));

    let awake = awake.into_iter().map(ConstraintInScope::from_parts);
    work.extend_constraints(awake);
}

fn solve_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraints: VecDeque<ConstraintInScope>,
    classless: &mut Vec<ClasslessConstraint>,
) -> QueryResult<Vec<ConstraintInScope>>
where
    Q: ExternalQueries,
{
    let mut work = Work::new(constraints);
    let mut stuck = Stuck::default();
    let mut skolem = Skolem::default();
    let mut residuals = Vec::new();

    'work: loop {
        let mut has_unification = false;
        for (t1, t2) in mem::take(&mut work.unifications) {
            has_unification |= unification::unify(state, context, t1, t2)?;
        }

        for (t1, t2) in mem::take(&mut work.coercions) {
            has_unification |= state.with_depth_below_unifications(|state| {
                unification::unify(state, context, t1, t2)
            })?;
        }

        if has_unification {
            wake_constraints(&mut work, &mut stuck, state);
            work.extend_constraints(mem::take(&mut skolem));
        }

        let Some(mut constraint) = work.pop_next(state, context)? else {
            break 'work;
        };

        if stop_endless_derivation(state, context, &mut work, &constraint)? {
            continue 'work;
        }

        bundles::collect_origins(state, context, &mut constraint);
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
                    work.extend_from_parts(unifications, constraints);
                    continue 'work;
                }
                matching::MatchInstance::Stuck { stuck, skolem } => {
                    blocked.extend(stuck);
                    blocked_on_skolem |= skolem;
                }
                matching::MatchInstance::Apart => (),
            }
        }

        let members = bundles::members(state, context, constraint.key.wanted)?;
        if !members.is_empty() {
            let goals = fresh_scoped_constraints(state, &constraint, members);
            let members = goals.iter().map(|goal| goal.evidence.wanted).collect();
            let proof = state.checked.evidence.allocate(Evidence::ServiceBundle { members });
            state.checked.evidence.solve(constraint.evidence.wanted, proof);
            work.extend_constraints(goals);
            continue 'work;
        }

        let given = constraint.key.given.iter().copied();
        let compiler_match = compiler::match_compiler_instance(
            state,
            context,
            constraint.key.wanted,
            Some(constraint.evidence.wanted),
            given,
        )?;

        match compiler_match {
            Some(compiler::CompilerMatch::Match { unifications, constraints, resolution }) => {
                let solve_with_evidence = |state: &mut CheckState, evidence: Evidence| {
                    let evidence = state.checked.evidence.allocate(evidence);
                    state.checked.evidence.solve(constraint.evidence.wanted, evidence);
                };

                match resolution {
                    compiler::CompilerResolution::Trivial => {
                        solve_with_evidence(state, Evidence::Trivial);
                    }
                    compiler::CompilerResolution::Delegated(delegate) => {
                        let delegate = fresh_scoped_constraint(state, &constraint, delegate);
                        solve_with_evidence(state, Evidence::Variable(delegate.evidence.wanted));
                        work.extend_constraints([delegate]);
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
                        report_custom_warning(state, &constraint, message_id);
                    }
                    compiler::CompilerResolution::Failure(kind) => {
                        report_constraint_error(state, &constraint, kind);
                    }
                    compiler::CompilerResolution::Unsatisfiable => {
                        let kind = constraint.unsatisfied_error(state, context)?;
                        report_constraint_error(state, &constraint, kind);
                    }
                }

                if compiler::is_coercible_constraint(state, context, constraint.key.wanted) {
                    work.coercions.extend(unifications);
                } else {
                    work.unifications.extend(unifications);
                }

                let constraints = fresh_scoped_constraints(state, &constraint, constraints);
                work.extend_constraints(constraints);
                continue 'work;
            }
            Some(compiler::CompilerMatch::Stuck { stuck, skolem }) => {
                blocked.extend(stuck);
                blocked_on_skolem |= skolem;
            }
            Some(compiler::CompilerMatch::Apart) | None => (),
        }

        let search = instances::collect_instance_chains(state, context, constraint.key.wanted)?;
        let mut matches = SmallVec::<[_; 1]>::new();

        let is_coercible = compiler::is_coercible_constraint(state, context, constraint.key.wanted);

        'chain: for chain in search.chains() {
            if is_coercible {
                break 'chain;
            }

            for candidate in chain {
                match matching::match_declared(state, context, &wanted, candidate)? {
                    matching::MatchInstance::Match { unifications, constraints } => {
                        matches.push((candidate, unifications, constraints));
                        continue 'chain;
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

        if matches.len() > 1 {
            let instances = matches.iter().map(|(candidate, _, _)| candidate.instance.signature);
            let instances = instances.collect();

            let kind = ConstraintErrorKind::OverlappingInstances {
                constraint: constraint.canonical(state, context),
                instances,
            };

            report_constraint_error(state, &constraint, kind.into());
            replace_determined_arguments(
                state,
                context,
                &mut work,
                &constraint,
                "overlapping instances",
            )?;

            continue 'work;
        }

        if let Some((candidate, unifications, constraints)) = matches.pop() {
            let subgoals =
                fresh_scoped_subgoals(state, context, &constraint, constraints, classless)?;
            let ScopedSubgoals { constraints, evidence: subgoals } = subgoals;

            let evidence = Evidence::Instance { origin: candidate.origin, subgoals };
            let evidence = state.checked.evidence.allocate(evidence);
            state.checked.evidence.solve(constraint.evidence.wanted, evidence);

            work.extend_from_parts(unifications, constraints);
            continue 'work;
        }

        // If no candidate matched, the candidate search itself may also be incomplete
        // due to unsolved unification variables; we will wait for them to be solved.
        blocked.extend(&search.blocking);

        if blocked.is_empty() {
            if blocked_on_skolem {
                skolem.push(constraint);
            } else {
                residuals.push(constraint);
            }
        } else {
            for id in blocked {
                let constraint = ConstraintInScope::clone(&constraint);
                stuck.entry(id).or_default().push(constraint);
            }
        }
    }

    classless.retain(|constraint| {
        let ClasslessConstraint { wanted, .. } = constraint;
        let endless = is_endless(state, &work, wanted.evidence);

        if endless {
            state.checked.evidence.mark_error(wanted.evidence);
        }

        !endless
    });

    let stuck = stuck.into_values().flatten();
    let residuals = residuals.into_iter().chain(stuck).chain(skolem);

    let mut unique_residuals = ConstraintSet::default();
    for residual in residuals {
        if is_endless(state, &work, residual.evidence.wanted) {
            state.checked.evidence.mark_error(residual.evidence.wanted);
        } else {
            insert_unique_constraint(state, &mut unique_residuals, residual);
        }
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

    reported_residuals.sort_unstable_by(|left, right| {
        state.derivations.compare(left.evidence.wanted, right.evidence.wanted)
    });

    Ok(reported_residuals)
}

#[derive(Clone)]
struct EvidenceInScope {
    constraints: Vec<(CanonicalConstraintId, EvidenceId)>,
    classless: Vec<(TypeId, EvidenceId)>,
    seen: IndexSet<CanonicalConstraintId, FxBuildHasher>,
    evidence_scope: Option<NonZeroU32>,
}

impl EvidenceInScope {
    fn new(root: ImplicationId) -> EvidenceInScope {
        let mut evidence = EvidenceInScope {
            constraints: Vec::new(),
            classless: Vec::new(),
            seen: IndexSet::default(),
            evidence_scope: None,
        };
        evidence.assign_scope(root);
        evidence
    }

    fn assign_scope(&mut self, scope: ImplicationId) {
        let scope = scope
            .checked_add(1)
            .and_then(NonZeroU32::new)
            .expect("invariant violated: evidence scope overflow");
        self.evidence_scope = Some(scope);
    }

    fn scope(&self) -> ImplicationId {
        let scope = self.evidence_scope.expect("invariant violated: evidence scope not assigned");
        scope.get() - 1
    }

    fn insert(&mut self, constraint: CanonicalConstraintId, evidence: EvidenceId) {
        if self.seen.insert(constraint) {
            self.constraints.push((constraint, evidence));
        } else if let Some((_, current)) =
            self.constraints.iter_mut().find(|(given, _)| *given == constraint)
        {
            *current = evidence;
        }
    }

    fn contains(&self, constraint: CanonicalConstraintId) -> bool {
        self.seen.contains(&constraint)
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
    pub crumbs: Arc<[ErrorCrumb]>,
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
        evidence: ConstraintEvidence,
    ) -> ConstraintInScope {
        let key = ConstraintKey { scope, given, wanted };
        ConstraintInScope::from_parts((key, evidence))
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

        let evidence = ConstraintEvidence::clone(&self.evidence);
        Ok(ConstraintInScope::new(self.key.scope, given, wanted, evidence))
    }

    pub fn canonical<Q>(&self, state: &CheckState, context: &CheckContext<Q>) -> TypeId
    where
        Q: ExternalQueries,
    {
        state.canonicals.type_id(context, self.key.wanted)
    }

    pub fn unsatisfied_error<Q>(
        &self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
    ) -> QueryResult<ErrorKind>
    where
        Q: ExternalQueries,
    {
        if let Some([service, services]) = bundles::arguments(state, context, self.key.wanted) {
            return Ok(ServiceErrorKind::UnresolvedService { service, services }.into());
        }

        if compiler::is_fail_constraint(state, context, self.key.wanted)
            && let Some(arguments) = state.canonicals[self.key.wanted].expect_type_arguments::<1>()
            && let Some(compiler::CompilerMatch::Match {
                resolution: compiler::CompilerResolution::Failure(kind),
                ..
            }) = compiler::prim_type_error::match_fail(
                state,
                context,
                &arguments,
                compiler::prim_type_error::Undetermined::Render,
            )?
        {
            return Ok(kind);
        }

        let zonked = self.zonk(state, context)?;
        let given = zonked.given().map(|(given, evidence)| {
            let given = state.canonicals.type_id(context, given);
            (given, evidence)
        });
        let given = given.collect::<Vec<_>>();
        let given = reportable_given(&state.checked.evidence, &given);

        let constraint = zonked.canonical(state, context);

        Ok(ConstraintErrorKind::NoInstanceFound { given, constraint }.into())
    }

    pub fn report<Q>(self, state: &mut CheckState, context: &CheckContext<Q>) -> QueryResult<()>
    where
        Q: ExternalQueries,
    {
        if compiler::is_warn_constraint(state, context, self.key.wanted)
            && let Some([message]) = state.canonicals[self.key.wanted].expect_type_arguments()
        {
            let message_id = render_residual_warning(state, context, message)?;
            report_custom_warning(state, &self, message_id);

            return Ok(());
        }

        state.checked.evidence.mark_error(self.evidence.wanted);

        let attached = state.constraint_errors.remove(&self.evidence.wanted);
        if let Some(kind) = attached {
            let crumbs = Arc::clone(&self.evidence.crumbs);
            state.insert_unique_error(kind, crumbs);
        }

        let kind = self.unsatisfied_error(state, context)?;
        state.insert_unique_error(kind, self.evidence.crumbs);

        Ok(())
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

fn reportable_given(evidences: &Evidences, given: &[(TypeId, EvidenceId)]) -> Arc<[TypeId]> {
    let supplied = given.iter().filter_map(|&(_, evidence)| {
        let Evidence::Variable(variable) = evidences[evidence] else {
            return None;
        };

        let EvidenceState::Solved(proof) = evidences[variable].state else {
            return None;
        };

        Some(&evidences[proof])
    });
    let supplied = supplied.collect::<Vec<_>>();

    let given = given.iter().filter(|&&(_, evidence)| !supplied.contains(&&evidences[evidence]));
    given.map(|&(given, _)| given).collect()
}

fn bind_given_evidence<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: CanonicalConstraintId,
    evidence: EvidenceId,
) where
    Q: ExternalQueries,
{
    if let Evidence::Given(binder) = state.checked.evidence[evidence] {
        let canonical = state.canonicals.type_id(context, constraint);
        state.checked.evidence.bind_binder(binder, canonical);
    }
}

pub type GivenClassless = FxHashMap<ImplicationId, Vec<(TypeId, EvidenceId)>>;

struct CollectedConstraints {
    constraints: VecDeque<ConstraintInScope>,
    classless: Vec<ClasslessConstraint>,
    given_classless: GivenClassless,
}

struct ClasslessConstraint {
    scope: ImplicationId,
    given: Rc<[CanonicalConstraintId]>,
    given_evidence: Rc<[EvidenceId]>,
    wanted: WantedConstraint,
}

fn substitute_wanted<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    substitution: &NameToType,
    wanted: WantedConstraint,
) -> QueryResult<WantedConstraint>
where
    Q: ExternalQueries,
{
    let WantedConstraint { constraint, evidence, crumbs } = wanted;
    let constraint = SubstituteName::transitive(state, context, substitution, constraint)?;

    Ok(WantedConstraint { constraint, evidence, crumbs })
}

fn solve_classless<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    classless: Vec<ClasslessConstraint>,
    given_classless: &GivenClassless,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    'classless: for ClasslessConstraint { scope, given, given_evidence, wanted } in classless {
        let WantedConstraint { constraint, evidence, crumbs } = wanted;
        let given_in_scope = given_classless.get(&scope).map_or(&[][..], Vec::as_slice);

        for &(provided, provided_evidence) in given_in_scope.iter().rev() {
            let pattern = matching::MatchPattern::Given;
            let matched = matching::types_match(state, context, pattern, constraint, provided)?;

            if matched.is_match() {
                state.checked.evidence.solve(evidence, provided_evidence);
                continue 'classless;
            }
        }

        state.checked.evidence.mark_error(evidence);

        if toolkit::contains_unknown(state, context, constraint)? {
            continue 'classless;
        }

        let given = given.iter().map(|&given| state.canonicals.type_id(context, given));
        let given = std::iter::zip(given, given_evidence.iter().copied());
        let given = given.chain(given_in_scope.iter().copied());
        let given = given.collect::<Vec<_>>();
        let given = reportable_given(&state.checked.evidence, &given);

        let constraint = zonk::zonk(state, context, constraint)?;
        let kind = ConstraintErrorKind::NoInstanceFound { given, constraint }.into();
        state.insert_unique_error(kind, crumbs);
    }

    Ok(())
}

fn collect_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    root: ImplicationId,
) -> QueryResult<CollectedConstraints>
where
    Q: ExternalQueries,
{
    let partial = canonical::canonicalise(state, context, context.prim.partial)?;

    let mut constraints = VecDeque::default();
    let mut classless = Vec::new();
    let mut given_classless = GivenClassless::default();
    let mut stack = vec![(root, EvidenceInScope::new(root))];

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

        let mut introduced_givens = Vec::new();
        let mut introduced_classless = false;
        for GivenConstraint { constraint, evidence } in given {
            if let Some(given) = canonical::canonicalise(state, context, constraint)? {
                let canonical = state.canonicals.type_id(context, given);
                let proof = state.checked.evidence.allocate(evidence);
                bind_given_evidence(state, context, given, proof);

                if toolkit::contains_unknown(state, context, canonical)? {
                    state.absorb_unknown(canonical);
                    continue;
                }

                introduced_givens.push((given, proof));
                evidence_in_scope.insert(given, proof);
            } else {
                let proof = state.checked.evidence.allocate(evidence);
                evidence_in_scope.classless.push((constraint, proof));
                introduced_classless = true;
            }
        }

        if !introduced_givens.is_empty() || introduced_classless {
            evidence_in_scope.assign_scope(implication_id);
        }

        let elide_missing_patterns =
            partial.is_some_and(|partial| evidence_in_scope.contains(partial));

        if !elide_missing_patterns {
            for Patterns { patterns, crumbs } in patterns {
                let kind = TermErrorKind::MissingPatterns { patterns }.into();
                state.checked.errors.push(CheckingError { kind, crumbs });
            }
        }

        if !wanted.is_empty() {
            let elaborate::ElaboratedGiven { given, substitution } =
                elaborate::elaborate_given(state, context, &evidence_in_scope.constraints)?;

            for (constraint, evidence) in introduced_givens {
                let constraint =
                    canonical::substitute_canonical(state, context, &substitution, constraint)?;
                bind_given_evidence(state, context, constraint, evidence);
            }

            for &(constraint, evidence) in &given {
                bind_given_evidence(state, context, constraint, evidence);
            }

            let (given, given_evidence): (Vec<_>, Vec<_>) = given.into_iter().unzip();
            let given: Rc<[CanonicalConstraintId]> = Rc::from(given);
            let given_evidence: Rc<[EvidenceId]> = Rc::from(given_evidence);

            if !evidence_in_scope.classless.is_empty() {
                let given = evidence_in_scope.classless.iter();
                let given = given.map(|&(given, evidence)| {
                    let given = SubstituteName::transitive(state, context, &substitution, given)?;
                    Ok((given, evidence))
                });
                let given = given.collect::<QueryResult<Vec<_>>>()?;
                given_classless.insert(evidence_in_scope.scope(), given);
            }

            for WantedConstraint { constraint, evidence: wanted_evidence, crumbs } in wanted {
                if let Some(wanted) = canonical::canonicalise(state, context, constraint)? {
                    let given = Rc::clone(&given);
                    let given_evidence = Rc::clone(&given_evidence);
                    let wanted =
                        canonical::substitute_canonical(state, context, &substitution, wanted)?;
                    let evidence = ConstraintEvidence {
                        given: given_evidence,
                        wanted: wanted_evidence,
                        crumbs,
                    };
                    let scope = evidence_in_scope.scope();
                    constraints.push_back(ConstraintInScope::new(scope, given, wanted, evidence));
                } else {
                    let scope = evidence_in_scope.scope();
                    let given = Rc::clone(&given);
                    let wanted = WantedConstraint { constraint, evidence: wanted_evidence, crumbs };
                    let wanted = substitute_wanted(state, context, &substitution, wanted)?;
                    let given_evidence = Rc::clone(&given_evidence);
                    classless.push(ClasslessConstraint { scope, given, given_evidence, wanted });
                }
            }
        }

        let children = children
            .into_iter()
            .rev()
            .map(|child| (child, EvidenceInScope::clone(&evidence_in_scope)));

        stack.extend(children)
    }

    Ok(CollectedConstraints { constraints, classless, given_classless })
}
