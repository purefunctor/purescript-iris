//! Implements the algorithm's core state structures.

use std::hash::BuildHasher;
use std::mem;
use std::rc::Rc;
use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use la_arena::ArenaMap;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::context::CheckContext;
use crate::core::constraint::{CanonicalConstraintId, Canonicals, ConstraintInScope};
use crate::core::exhaustive::{
    ExhaustivenessReport, Pattern, PatternConstructor, PatternId, PatternInterner, PatternKind,
};
use crate::core::substitute::RigidRenaming;
use crate::core::{Depth, Name, SmolStrId, Type, TypeId, constraint};
use crate::error::{CheckingError, ErrorCrumb, ErrorKind, TermErrorKind, UnificationErrorKind};
use crate::evidence::{EvidenceBinderId, EvidenceId, EvidenceVarId, InstanceCandidateOrigin};
use crate::implication::{GivenConstraint, Implications, Patterns, WantedConstraint};
use crate::{CheckedModule, ExternalQueries, tree};

/// Manages [`Name`] values for [`CheckState`].
pub struct Names {
    unique: u32,
    file: FileId,
}

impl Names {
    pub fn new(file: FileId) -> Names {
        Names { unique: 0, file }
    }

    pub fn fresh(&mut self) -> Name {
        let unique = self.unique;
        self.unique += 1;
        Name { file: self.file, unique, scoped: false }
    }

    pub fn fresh_scoped(&mut self) -> Name {
        Name { scoped: true, ..self.fresh() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UnificationState {
    Unsolved,
    Solved(TypeId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnificationEntry {
    pub depth: Depth,
    pub kind: TypeId,
    pub state: UnificationState,
}

/// Manages unification variables for [`CheckState`].
#[derive(Debug, Default)]
pub struct Unifications {
    entries: Vec<UnificationEntry>,
    unique: u32,
    frozen: bool,
    solved: usize,
    recent_solutions: [u32; 8],
}

impl Unifications {
    pub fn fresh(&mut self, depth: Depth, kind: TypeId) -> u32 {
        assert!(!self.frozen, "invariant violated: fresh unification created while frozen");
        let unique = self.unique;

        self.unique += 1;
        self.entries.push(UnificationEntry { depth, kind, state: UnificationState::Unsolved });

        unique
    }

    pub fn get(&self, index: u32) -> &UnificationEntry {
        &self.entries[index as usize]
    }

    pub fn get_mut(&mut self, index: u32) -> &mut UnificationEntry {
        &mut self.entries[index as usize]
    }

    pub fn solve(&mut self, index: u32, solution: TypeId) {
        let frozen = self.frozen;
        let state = self.get(index).state;
        assert!(
            !frozen || matches!(state, UnificationState::Solved(_)),
            "invariant violated: unification solved while frozen"
        );
        if state == UnificationState::Unsolved {
            self.recent_solutions[self.solved % self.recent_solutions.len()] = index;
            self.solved += 1;
        }
        self.get_mut(index).state = UnificationState::Solved(solution);
    }

    pub(crate) fn solution_count(&self) -> usize {
        self.solved
    }

    pub(crate) fn solved_since(&self, previous: usize) -> Option<impl Iterator<Item = u32> + '_> {
        (self.solved - previous <= self.recent_solutions.len()).then(|| {
            (previous..self.solved)
                .map(|index| self.recent_solutions[index % self.recent_solutions.len()])
        })
    }

    pub fn iter(&self) -> impl Iterator<Item = &UnificationEntry> {
        self.entries.iter()
    }

    fn freeze(&mut self) {
        self.frozen = true;
    }

    fn unfreeze(&mut self) {
        self.frozen = false;
    }
}

/// Tracks type variable bindings during kind inference.
#[derive(Default)]
pub struct Bindings {
    variables: FxHashMap<SourceTypeVariableKey, SourceTypeVariable>,
    renamings: Vec<Rc<RigidRenaming>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SourceTypeVariableKey {
    Forall(lowering::TypeVariableBindingId),
    Implicit { node: lowering::GraphNodeId, id: lowering::ImplicitBindingId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SourceTypeVariable {
    pub(crate) name: Name,
    pub(crate) depth: Depth,
    pub(crate) kind: TypeId,
}

impl Bindings {
    fn bind(&mut self, key: SourceTypeVariableKey, name: Name, depth: Depth, kind: TypeId) {
        self.variables.insert(key, SourceTypeVariable { name, depth, kind });
    }

    pub(crate) fn bind_forall(
        &mut self,
        id: lowering::TypeVariableBindingId,
        name: Name,
        depth: Depth,
        kind: TypeId,
    ) {
        self.bind(SourceTypeVariableKey::Forall(id), name, depth, kind);
    }

    pub(crate) fn bind_implicit(
        &mut self,
        node: lowering::GraphNodeId,
        id: lowering::ImplicitBindingId,
        name: Name,
        depth: Depth,
        kind: TypeId,
    ) {
        self.bind(SourceTypeVariableKey::Implicit { node, id }, name, depth, kind);
    }

    pub(crate) fn lookup(&self, key: SourceTypeVariableKey) -> Option<SourceTypeVariable> {
        self.variables.get(&key).copied()
    }
}

pub(crate) struct KindTable([Option<(TypeId, TypeId)>; 128]);

impl KindTable {
    #[inline]
    pub(crate) fn get(&self, id: TypeId) -> Option<TypeId> {
        let slot = FxBuildHasher.hash_one(id) as usize % self.0.len();
        self.0[slot].and_then(|(key, kind)| (key == id).then_some(kind))
    }

    #[inline]
    pub(crate) fn insert(&mut self, id: TypeId, kind: TypeId) {
        let slot = FxBuildHasher.hash_one(id) as usize % self.0.len();
        self.0[slot] = Some((id, kind));
    }
}

/// The core state structure threaded through the algorithm.
pub struct CheckState {
    pub checked: CheckedModule,

    pub names: Names,
    pub bindings: Bindings,
    pub patterns: PatternInterner,

    pub(crate) zonked_types: FxHashMap<TypeId, TypeId>,
    pub(crate) zonked_variables: Vec<Option<TypeId>>,
    pub(crate) instantiated_synonyms: FxHashMap<TypeId, TypeId>,
    pub(crate) recent_kinds: KindTable,
    pub(crate) applied_kinds: KindTable,
    pub(crate) known_types: FxHashSet<TypeId>,
    pub(crate) referenced_files: FxHashMap<TypeId, SmallVec<[FileId; 4]>>,
    pub(crate) unary_dispatch: constraint::instances::UnaryDispatch,
    pub(crate) judgments: ArenaMap<tree::ExpressionId, ()>,
    pub(crate) instance_heads_complete: bool,
    pub(crate) constant_instances: FxHashMap<InstanceCandidateOrigin, EvidenceId>,

    pub unifications: Unifications,
    pub implications: Implications,
    pub canonicals: Canonicals,
    pub canonical_errors: FxHashMap<CanonicalConstraintId, Vec<ErrorKind>>,

    pub defer_expansion: bool,
    pub type_nesting: usize,
    pub allow_bundle_synonym: bool,
    pub depth: Depth,

    pub crumbs: Vec<ErrorCrumb>,
    pub(crate) crumb_trails: CrumbTrails,

    /// An internal error for the first unknown type that replaced a failure.
    ///
    /// It is reported only if no error explains the unknown type.
    pub(crate) absorbed_unknown: Option<CheckingError>,
}

impl CheckState {
    pub fn new(file_id: FileId) -> CheckState {
        CheckState {
            checked: Default::default(),
            names: Names::new(file_id),
            bindings: Default::default(),
            patterns: Default::default(),
            zonked_types: FxHashMap::default(),
            zonked_variables: Vec::new(),
            instantiated_synonyms: Default::default(),
            recent_kinds: KindTable([None; 128]),
            applied_kinds: KindTable([None; 128]),
            known_types: Default::default(),
            referenced_files: Default::default(),
            unary_dispatch: Default::default(),
            judgments: Default::default(),
            instance_heads_complete: false,
            constant_instances: Default::default(),
            unifications: Default::default(),
            implications: Default::default(),
            canonicals: Default::default(),
            canonical_errors: Default::default(),
            defer_expansion: Default::default(),
            type_nesting: Default::default(),
            allow_bundle_synonym: Default::default(),
            depth: Depth(0),
            crumbs: Default::default(),
            crumb_trails: Default::default(),
            absorbed_unknown: None,
        }
    }

    /// Enables subtree memoization while preventing new unification solutions.
    ///
    /// Existing solutions may still be path-compressed.
    pub fn with_zonk_cache<T>(&mut self, f: impl FnOnce(&mut CheckState) -> T) -> T {
        assert!(!self.unifications.frozen, "invariant violated: zonk cache enabled twice");
        self.unifications.freeze();
        let variables = self.unifications.entries.len();
        self.zonked_variables.resize(variables, None);
        self.zonked_types.reserve(2 * variables);

        let result = f(self);

        self.zonked_variables.clear();
        self.zonked_types.clear();
        self.unifications.unfreeze();
        result
    }

    pub(crate) fn has_zonk_cache(&self) -> bool {
        self.unifications.frozen
    }

    pub fn with_depth<T>(&mut self, f: impl FnOnce(&mut CheckState) -> T) -> T {
        let depth = self.depth.increment();

        let previous = mem::replace(&mut self.depth, depth);
        let result = f(self);
        self.depth = previous;

        result
    }

    pub fn with_defer_expansion<T>(&mut self, f: impl FnOnce(&mut CheckState) -> T) -> T {
        let previous = mem::replace(&mut self.defer_expansion, true);
        let result = f(self);
        self.defer_expansion = previous;
        result
    }

    pub fn with_error_crumb<F, T>(&mut self, crumb: ErrorCrumb, f: F) -> T
    where
        F: FnOnce(&mut CheckState) -> T,
    {
        self.crumbs.push(crumb);
        let result = f(self);
        self.crumb_trails.leave(self.crumbs.len());
        self.crumbs.pop();
        result
    }

    pub fn fresh_unification(&mut self, queries: &impl ExternalQueries, kind: TypeId) -> TypeId {
        let unification = self.unifications.fresh(self.depth, kind);
        queries.intern_type(Type::Unification(unification))
    }

    pub fn fresh_rigid(&mut self, queries: &impl ExternalQueries, kind: TypeId) -> TypeId {
        self.fresh_rigid_named(queries, kind, None)
    }

    pub fn fresh_rigid_named(
        &mut self,
        queries: &impl ExternalQueries,
        kind: TypeId,
        text: Option<SmolStrId>,
    ) -> TypeId {
        let name = self.names.fresh();
        if let Some(text) = text {
            self.checked.names.insert(name, text);
        }
        queries.intern_type(Type::Rigid(name, self.depth, kind))
    }

    pub fn fresh_scoped_rigid_named(
        &mut self,
        queries: &impl ExternalQueries,
        kind: TypeId,
        text: Option<SmolStrId>,
    ) -> (TypeId, Name) {
        let name = self.names.fresh_scoped();
        if let Some(text) = text {
            self.checked.names.insert(name, text);
        }
        let rigid = queries.intern_type(Type::Rigid(name, self.depth, kind));
        (rigid, name)
    }

    pub fn insert_error(&mut self, kind: impl Into<ErrorKind>) {
        let kind = kind.into();
        let crumbs = self.crumbs.iter().copied().collect();
        self.checked.errors.push(CheckingError { kind, crumbs });
    }

    /// Records an unknown type that replaced a failure instead of reporting it.
    pub(crate) fn absorb_unknown(&mut self, type_id: TypeId) {
        if self.absorbed_unknown.is_none() {
            let crumbs = self.crumbs.iter().copied().collect();
            let kind = UnificationErrorKind::UnreportedUnknownType { type_id }.into();
            self.absorbed_unknown = Some(CheckingError { kind, crumbs });
        }
    }

    pub fn push_wanted(&mut self, constraint: TypeId) -> EvidenceVarId {
        let evidence = self.checked.evidence.fresh_variable();
        let crumbs = self.crumb_trails.capture(&self.crumbs);
        self.implications.current_mut().wanted.push_back(WantedConstraint {
            constraint,
            evidence,
            crumbs,
        });
        evidence
    }

    pub fn push_given(&mut self, constraint: TypeId) -> EvidenceBinderId {
        let evidence = self.checked.evidence.fresh_binder(constraint);
        self.implications.current_mut().given.push(GivenConstraint { constraint, evidence });
        evidence
    }

    pub fn allocate_expression(
        &mut self,
        type_id: TypeId,
        kind: tree::ExpressionKind,
    ) -> tree::ExpressionId {
        let expression = tree::Expression { type_id, kind, source: None };
        self.checked.tree.allocate_expression(expression)
    }

    pub(crate) fn retain_expression_judgment(&mut self, expression: tree::ExpressionId) {
        self.judgments.insert(expression, ());
    }

    pub fn allocate_error_expression(&mut self, type_id: TypeId) -> tree::ExpressionId {
        self.allocate_expression(type_id, tree::ExpressionKind::Error)
    }

    pub fn allocate_binder(
        &mut self,
        source: lowering::BinderId,
        type_id: TypeId,
        kind: tree::BinderKind,
    ) -> tree::BinderId {
        let source = tree::BinderSource::Binder(source);
        let binder = tree::Binder { source, type_id, kind };
        self.checked.tree.allocate_binder(binder)
    }

    pub fn allocate_generated_binder(
        &mut self,
        source: lowering::DoStatementId,
        type_id: TypeId,
        kind: tree::BinderKind,
    ) -> tree::BinderId {
        let source = tree::BinderSource::DoStatement(source);
        let binder = tree::Binder { source, type_id, kind };
        self.checked.tree.allocate_binder(binder)
    }

    pub fn allocate_derived_binder(
        &mut self,
        derive: indexing::DeriveId,
        name: SmolStrId,
        type_id: TypeId,
        kind: tree::BinderKind,
    ) -> tree::BinderId {
        let source = tree::BinderSource::Generated { derive, name };
        let binder = tree::Binder { source, type_id, kind };
        self.checked.tree.allocate_binder(binder)
    }

    pub fn allocate_operator_binder(
        &mut self,
        source: lowering::TermOperatorId,
        type_id: TypeId,
        kind: tree::BinderKind,
    ) -> tree::BinderId {
        let source = tree::BinderSource::Operator(source);
        let binder = tree::Binder { source, type_id, kind };
        self.checked.tree.allocate_binder(binder)
    }

    pub fn allocate_section_binder(
        &mut self,
        source: lowering::ExpressionId,
        type_id: TypeId,
    ) -> tree::BinderId {
        let binder = self.checked.tree.allocate_section_binder(source, type_id);
        let previous = self.checked.node_types.sections.insert(source, type_id);
        assert!(previous.is_none(), "invariant violated: section type inserted twice");
        binder
    }

    pub fn allocate_error_binder(
        &mut self,
        source: lowering::BinderId,
        type_id: TypeId,
    ) -> tree::BinderId {
        self.allocate_binder(source, type_id, tree::BinderKind::Error)
    }

    pub fn with_implication<T>(&mut self, f: impl FnOnce(&mut CheckState) -> T) -> T {
        let id = self.implications.push();
        let result = f(self);
        self.implications.pop(id);
        result
    }

    pub(crate) fn lookup_source_type_variable<Q>(
        &mut self,
        context: &CheckContext<Q>,
        key: SourceTypeVariableKey,
    ) -> QueryResult<Option<SourceTypeVariable>>
    where
        Q: ExternalQueries,
    {
        let Some(mut variable) = self.bindings.lookup(key) else { return Ok(None) };

        if self.bindings.renamings.is_empty() {
            return Ok(Some(variable));
        }

        for renaming in Vec::clone(&self.bindings.renamings) {
            variable.kind = renaming.substitute(self, context, variable.kind)?;
            if let Some((name, depth)) = renaming.replacement(context, variable.name) {
                variable.name = name;
                variable.depth = depth;
            }
        }

        Ok(Some(variable))
    }

    pub fn with_source_type_renaming<T>(
        &mut self,
        renaming: &Rc<RigidRenaming>,
        f: impl FnOnce(&mut CheckState) -> QueryResult<T>,
    ) -> QueryResult<T> {
        self.bindings.renamings.push(Rc::clone(renaming));
        let result = f(self);
        self.bindings.renamings.pop();

        result
    }

    pub fn solve_constraints<Q>(
        &mut self,
        context: &CheckContext<Q>,
    ) -> QueryResult<Vec<ConstraintInScope>>
    where
        Q: ExternalQueries,
    {
        constraint::solve_implication(self, context)
    }

    pub fn report_exhaustiveness(&mut self, exhaustiveness: ExhaustivenessReport) {
        if let Some(patterns) = exhaustiveness.missing {
            let crumbs = self.crumbs.iter().copied().collect();
            let patterns = Patterns { patterns: Arc::from(patterns), crumbs };
            self.implications.current_mut().patterns.push(patterns);
        }

        if !exhaustiveness.redundant.is_empty() {
            let patterns = Arc::from(exhaustiveness.redundant);
            self.insert_error(TermErrorKind::RedundantPatterns { patterns });
        }
    }

    pub fn allocate_pattern(&mut self, kind: PatternKind, t: TypeId) -> PatternId {
        let pattern = Pattern { kind, t };
        self.patterns.intern(pattern)
    }

    pub fn allocate_constructor(
        &mut self,
        constructor: PatternConstructor,
        t: TypeId,
    ) -> PatternId {
        let kind = PatternKind::Constructor { constructor };
        self.allocate_pattern(kind, t)
    }

    pub fn allocate_wildcard(&mut self, t: TypeId) -> PatternId {
        self.allocate_pattern(PatternKind::Wildcard, t)
    }
}

#[derive(Clone, Copy, Default)]
pub struct CrumbTrail(u32);

#[derive(Default)]
pub(crate) struct CrumbTrails {
    current: CrumbTrail,
    depth: usize,
    nodes: Vec<(CrumbTrail, ErrorCrumb)>,
}

impl CrumbTrails {
    fn capture(&mut self, crumbs: &[ErrorCrumb]) -> CrumbTrail {
        for &crumb in &crumbs[self.depth..] {
            self.current = self.extend(self.current, crumb);
        }
        self.depth = crumbs.len();
        debug_assert!(self.reversed(self.current).eq(crumbs.iter().rev().copied()));
        self.current
    }

    fn leave(&mut self, depth: usize) {
        if self.depth == depth {
            self.depth -= 1;
            self.current = self.nodes[self.current.0 as usize - 1].0;
        }
    }

    pub(crate) fn extend(&mut self, prefix: CrumbTrail, crumb: ErrorCrumb) -> CrumbTrail {
        self.nodes.push((prefix, crumb));
        CrumbTrail(self.nodes.len().try_into().expect("invariant violated: crumb trail overflow"))
    }

    pub(crate) fn reversed(&self, mut trail: CrumbTrail) -> impl Iterator<Item = ErrorCrumb> {
        std::iter::from_fn(move || {
            let index = trail.0.checked_sub(1)?;
            let (prefix, crumb) = self.nodes[index as usize];
            trail = prefix;
            Some(crumb)
        })
    }

    pub(crate) fn materialize(&self, trail: CrumbTrail) -> Arc<[ErrorCrumb]> {
        let mut crumbs: Vec<_> = self.reversed(trail).collect();
        crumbs.reverse();
        crumbs.into()
    }
}
