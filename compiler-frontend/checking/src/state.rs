//! Implements the algorithm's core state structures.

use std::mem;
use std::rc::Rc;
use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::context::CheckContext;
use crate::core::constraint::derivation::{DerivationKey, DerivationPositions};
use crate::core::constraint::{Canonicals, ConstraintInScope, Derivations};
use crate::core::exhaustive::{
    ExhaustivenessReport, Pattern, PatternConstructor, PatternId, PatternInterner, PatternKind,
};
use crate::core::substitute::RigidRenaming;
use crate::core::{
    Depth, ForallBinderId, Name, SkolemScope, SmolStrId, Type, TypeId, constraint, toolkit,
};
use crate::error::{
    CheckingError, ErrorCrumb, ErrorKind, TermErrorKind, TypeErrorKind, UnificationErrorKind,
};
use crate::evidence::{Evidence, EvidenceBinderId, EvidenceVarId};
use crate::implication::{
    GivenConstraint, ImplicationId, Implications, Patterns, WantedConstraint,
};
use crate::{CheckedModule, ExternalQueries, ForallBinder, tree};

/// Manages [`Name`] values for [`CheckState`].
#[derive(Clone)]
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

    fn next_scope(&self) -> SkolemScope {
        SkolemScope { file: self.file, unique: self.unique }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UnificationState {
    Unsolved,
    Solved(TypeId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct PackedDepth([u8; 3]);

impl PackedDepth {
    fn pack(Depth(depth): Depth) -> PackedDepth {
        let [overflow, packed @ ..] = depth.to_be_bytes();
        assert!(overflow == 0, "invariant violated: unification depth exceeds 24 bits");

        PackedDepth(packed)
    }

    fn unpack(self) -> Depth {
        let PackedDepth([high, middle, low]) = self;

        Depth(u32::from_be_bytes([0, high, middle, low]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum UnificationSlot {
    Unsolved { depth: PackedDepth, origin: Option<ForallBinderId> },
    Solved { depth: PackedDepth, solution: TypeId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnificationEntry {
    pub kind: TypeId,
    slot: UnificationSlot,
}

impl UnificationEntry {
    fn new(depth: Depth, kind: TypeId, origin: Option<ForallBinderId>) -> UnificationEntry {
        let depth = PackedDepth::pack(depth);
        UnificationEntry { kind, slot: UnificationSlot::Unsolved { depth, origin } }
    }

    pub fn depth(&self) -> Depth {
        match self.slot {
            UnificationSlot::Unsolved { depth, .. } | UnificationSlot::Solved { depth, .. } => {
                depth.unpack()
            }
        }
    }

    pub fn state(&self) -> UnificationState {
        match self.slot {
            UnificationSlot::Unsolved { .. } => UnificationState::Unsolved,
            UnificationSlot::Solved { solution, .. } => UnificationState::Solved(solution),
        }
    }

    pub fn origin(&self) -> Option<ForallBinderId> {
        match self.slot {
            UnificationSlot::Unsolved { origin, .. } => origin,
            UnificationSlot::Solved { .. } => None,
        }
    }

    fn set_origin(&mut self, origin: ForallBinderId) {
        if let UnificationSlot::Unsolved { origin: slot_origin, .. } = &mut self.slot {
            *slot_origin = Some(origin);
        }
    }

    fn set_solved(&mut self, solution: TypeId) {
        let depth = match self.slot {
            UnificationSlot::Unsolved { depth, .. } | UnificationSlot::Solved { depth, .. } => {
                depth
            }
        };
        self.slot = UnificationSlot::Solved { depth, solution };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnificationAge(u32);

/// Manages unification variables for [`CheckState`].
#[derive(Debug, Default)]
pub struct Unifications {
    entries: Vec<UnificationEntry>,
    signatures: Vec<UnificationAge>,
    shared_ages: FxHashMap<u32, UnificationAge>,
    first_unaffected: u32,
    unique: u32,
    deepest: Depth,
    frozen: bool,
}

impl Unifications {
    pub fn fresh(&mut self, depth: Depth, kind: TypeId) -> u32 {
        self.fresh_with_origin(depth, kind, None)
    }

    pub fn fresh_with_origin(
        &mut self,
        depth: Depth,
        kind: TypeId,
        origin: Option<ForallBinderId>,
    ) -> u32 {
        assert!(!self.frozen, "invariant violated: fresh unification created while frozen");
        let unique = self.unique;

        self.unique += 1;
        self.deepest = self.deepest.max(depth);
        self.entries.push(UnificationEntry::new(depth, kind, origin));

        unique
    }

    pub fn may_precede_signature(&self, index: u32) -> bool {
        index < self.first_unaffected
    }

    pub fn age(&self, index: u32) -> UnificationAge {
        self.shared_ages.get(&index).copied().unwrap_or(UnificationAge(index))
    }

    fn enter_signature(&mut self) -> UnificationAge {
        let age = UnificationAge(self.unique);
        if self.signatures.last() != Some(&age) {
            self.signatures.push(age);
            self.first_unaffected = self.unique;
        }

        age
    }

    #[inline(never)]
    pub fn share_age(&mut self, index: u32, solved: u32) {
        let age = self.age(solved);

        if self.signatures.last().is_none_or(|&signature| signature <= age) {
            return;
        }

        let current = self.age(index);
        let position = self.signatures.partition_point(|&signature| signature <= age);

        if self.signatures[position] <= current {
            self.shared_ages.insert(index, age);
            self.first_unaffected = self.first_unaffected.max(index + 1);
        }
    }

    pub fn next_index(&self) -> u32 {
        self.unique
    }

    pub fn set_origin(&mut self, index: u32, origin: ForallBinderId) {
        self.entries[index as usize].set_origin(origin);
    }

    pub fn get(&self, index: u32) -> &UnificationEntry {
        &self.entries[index as usize]
    }

    pub fn get_mut(&mut self, index: u32) -> &mut UnificationEntry {
        &mut self.entries[index as usize]
    }

    pub fn solve(&mut self, index: u32, solution: TypeId) {
        let frozen = self.frozen;
        let entry = self.get_mut(index);
        assert!(
            !frozen || matches!(entry.state(), UnificationState::Solved(_)),
            "invariant violated: unification solved while frozen"
        );
        entry.set_solved(solution);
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SkolemOwner {
    Expression(tree::ExpressionId),
    Binder(tree::BinderId),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct IntroducingForall {
    pub(crate) skolem: Name,
    pub(crate) binder: Name,
    pub(crate) inner: TypeId,
}

#[derive(Debug, Default)]
pub(crate) struct OwnedSkolems {
    pub(crate) introduced: Vec<SkolemScope>,
    pub(crate) matched: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PatternVariable {
    Binder(lowering::BinderId),
    RecordPun(lowering::RecordPunId),
}

#[derive(Debug)]
pub(crate) struct PatternPart {
    pub(crate) pattern: tree::BinderId,
    pub(crate) type_id: TypeId,
    pub(crate) variables: Vec<PatternVariable>,
}

pub struct DeferredSynonym {
    pub partial: TypeId,
    pub error: CheckingError,
}

/// The core state structure threaded through the algorithm.
pub struct CheckState {
    pub checked: CheckedModule,

    pub names: Names,
    alternate_names: FxHashMap<Name, Vec<Name>>,
    pub bindings: Bindings,
    pub patterns: PatternInterner,

    zonk_cache: Option<FxHashMap<TypeId, TypeId>>,
    pub(crate) judgments: FxHashSet<tree::ExpressionId>,
    introduced_skolems: Vec<SkolemScope>,
    pub(crate) introducing_foralls: Vec<IntroducingForall>,
    pub(crate) owned_skolems: FxHashMap<SkolemOwner, OwnedSkolems>,
    pub(crate) peer_skolems: FxHashSet<SkolemScope>,
    pub(crate) signature_skolems: FxHashMap<SkolemScope, UnificationAge>,
    pub(crate) escaping_skolems: FxHashSet<SkolemScope>,
    pub(crate) annotated_expressions: FxHashSet<tree::ExpressionId>,
    pub(crate) inferred_bodies: Vec<tree::ExpressionId>,
    pub(crate) pattern_parts: FxHashMap<tree::ExpressionId, Vec<PatternPart>>,
    pub(crate) pattern_aliases: FxHashSet<lowering::LetBindingNameGroupId>,

    pub unifications: Unifications,
    pub implications: Implications,
    pub canonicals: Canonicals,
    pub derivations: Derivations,
    pub derivation_positions: DerivationPositions,
    pub endless_derivations: FxHashSet<DerivationKey>,
    pub constraint_errors: FxHashMap<EvidenceVarId, ErrorKind>,

    pub defer_expansion: bool,
    pub deferred_synonyms: Vec<DeferredSynonym>,
    pub type_nesting: usize,
    pub allow_bundle_synonym: bool,
    pub depth: Depth,
    pub(crate) invalid_kind_annotation: bool,

    pub crumbs: Vec<ErrorCrumb>,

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
            alternate_names: Default::default(),
            bindings: Default::default(),
            patterns: Default::default(),
            zonk_cache: None,
            judgments: Default::default(),
            introduced_skolems: Default::default(),
            introducing_foralls: Default::default(),
            owned_skolems: Default::default(),
            peer_skolems: Default::default(),
            signature_skolems: Default::default(),
            escaping_skolems: Default::default(),
            annotated_expressions: Default::default(),
            inferred_bodies: Default::default(),
            pattern_parts: Default::default(),
            pattern_aliases: Default::default(),
            unifications: Default::default(),
            implications: Default::default(),
            canonicals: Default::default(),
            derivations: Default::default(),
            derivation_positions: Default::default(),
            endless_derivations: Default::default(),
            constraint_errors: Default::default(),
            defer_expansion: Default::default(),
            deferred_synonyms: Default::default(),
            type_nesting: Default::default(),
            allow_bundle_synonym: Default::default(),
            depth: Depth(0),
            invalid_kind_annotation: Default::default(),
            crumbs: Default::default(),
            absorbed_unknown: None,
        }
    }

    /// Enables subtree memoization while preventing new unification solutions.
    ///
    /// Existing solutions may still be path-compressed.
    pub fn with_zonk_cache<T>(&mut self, f: impl FnOnce(&mut CheckState) -> T) -> T {
        assert!(self.zonk_cache.is_none(), "invariant violated: zonk cache enabled twice");
        self.unifications.freeze();
        let mut zonk_cache = FxHashMap::default();
        zonk_cache.reserve(3 * self.unifications.entries.len());
        self.zonk_cache = Some(zonk_cache);

        let result = f(self);

        self.zonk_cache = None;
        self.unifications.unfreeze();
        result
    }

    pub(crate) fn lookup_zonk_cache(&self, id: TypeId) -> Option<TypeId> {
        self.zonk_cache.as_ref().and_then(|cache| cache.get(&id)).copied()
    }

    pub(crate) fn insert_zonk_cache(&mut self, id: TypeId, result: TypeId) {
        if let Some(cache) = &mut self.zonk_cache {
            cache.insert(id, result);
        }
    }

    pub fn with_depth<T>(&mut self, f: impl FnOnce(&mut CheckState) -> T) -> T {
        let depth = self.depth.increment();

        let previous = mem::replace(&mut self.depth, depth);
        let result = f(self);
        self.depth = previous;

        result
    }

    pub fn with_depth_below_unifications<T, F>(&mut self, f: F) -> T
    where
        F: FnOnce(&mut CheckState) -> T,
    {
        let deepest = self.depth.max(self.unifications.deepest);

        let previous = mem::replace(&mut self.depth, deepest.increment());
        let result = f(self);
        self.depth = previous;

        result
    }

    pub fn with_defer_expansion<F, T>(&mut self, defer_expansion: bool, f: F) -> T
    where
        F: FnOnce(&mut CheckState) -> T,
    {
        let previous = mem::replace(&mut self.defer_expansion, defer_expansion);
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
        self.crumbs.pop();
        result
    }

    pub(crate) fn alternate_name<Q>(
        &mut self,
        context: &CheckContext<Q>,
        original: Name,
        index: usize,
    ) -> QueryResult<Name>
    where
        Q: ExternalQueries,
    {
        if let Some(alternates) = self.alternate_names.get(&original)
            && let Some(&alternate) = alternates.get(index)
        {
            return Ok(alternate);
        }

        let alternate = self.names.fresh();
        if let Some(text) = toolkit::lookup_name(self, context, original)? {
            self.checked.names.insert(alternate, text);
        }
        self.alternate_names.entry(original).or_default().push(alternate);

        Ok(alternate)
    }

    pub fn fresh_unification(&mut self, queries: &impl ExternalQueries, kind: TypeId) -> TypeId {
        let unification = self.unifications.fresh(self.depth, kind);
        queries.intern_type(Type::Unification(unification))
    }

    pub fn fresh_unification_from_binder(
        &mut self,
        queries: &impl ExternalQueries,
        kind: TypeId,
        binder: ForallBinderId,
    ) -> TypeId {
        let unification = self.unifications.fresh_with_origin(self.depth, kind, Some(binder));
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

    pub fn fresh_introduced_rigid<Q>(
        &mut self,
        queries: &Q,
        binder: &ForallBinder,
        inner: TypeId,
        text: Option<SmolStrId>,
    ) -> TypeId
    where
        Q: ExternalQueries,
    {
        let (rigid, name) = self.fresh_scoped_rigid_named(queries, binder.kind, text);
        self.introduced_skolems.extend(name.scope());
        self.introducing_foralls.push(IntroducingForall {
            skolem: name,
            binder: binder.name,
            inner,
        });

        rigid
    }

    pub(crate) fn fresh_peer_rigid<Q>(
        &mut self,
        queries: &Q,
        kind: TypeId,
        text: Option<SmolStrId>,
    ) -> TypeId
    where
        Q: ExternalQueries,
    {
        let (rigid, name) = self.fresh_scoped_rigid_named(queries, kind, text);
        self.peer_skolems.extend(name.scope());

        rigid
    }

    pub(crate) fn fresh_signature_rigid<Q>(
        &mut self,
        queries: &Q,
        kind: TypeId,
        text: Option<SmolStrId>,
    ) -> TypeId
    where
        Q: ExternalQueries,
    {
        let (rigid, name) = self.fresh_scoped_rigid_named(queries, kind, text);

        if let Some(scope) = name.scope() {
            let age = self.unifications.enter_signature();
            self.signature_skolems.insert(scope, age);
        }

        rigid
    }

    #[inline(never)]
    pub(crate) fn record_escaping_skolem(&mut self, solved: u32, name: Name) {
        if let Some(scope) = name.scope()
            && let Some(&signature) = self.signature_skolems.get(&scope)
            && self.unifications.age(solved) < signature
        {
            self.escaping_skolems.insert(scope);
        }
    }

    pub(crate) fn record_inferred_body(&mut self, expression: tree::ExpressionId) {
        if self.signature_skolems.is_empty() {
            return;
        }

        match &self.checked.tree[expression].kind {
            &tree::ExpressionKind::EvidenceApplication { function, .. } => {
                self.record_inferred_body(function);
            }
            &tree::ExpressionKind::Let { expression, .. } => {
                self.inferred_bodies.push(expression);
                self.record_inferred_body(expression);
            }
            &tree::ExpressionKind::IfThenElse { then, else_, .. } => {
                self.record_inferred_body(then);
                self.record_inferred_body(else_);
            }
            tree::ExpressionKind::Case { alternatives, .. } => {
                let alternatives = Arc::clone(alternatives);

                for alternative in alternatives.iter() {
                    self.record_inferred_bodies(&alternative.guarded_expression);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn record_inferred_bodies(&mut self, guarded: &tree::GuardedExpression) {
        if self.signature_skolems.is_empty() {
            return;
        }

        for alternative in guarded.alternatives.iter() {
            let tree::WhereExpression { bindings, expression } = &alternative.where_expression;

            if !bindings.chunks.is_empty() {
                self.inferred_bodies.push(*expression);
            }

            self.record_inferred_body(*expression);
        }
    }

    pub(crate) fn with_introduced_skolems<T, F, O, I>(&mut self, f: F, owners: O) -> QueryResult<T>
    where
        F: FnOnce(&mut CheckState) -> QueryResult<T>,
        O: FnOnce(&T) -> I,
        I: IntoIterator<Item = SkolemOwner>,
    {
        let start = self.introduced_skolems.len();
        let result = f(self)?;

        if self.introduced_skolems.len() > start {
            let skolems = self.introduced_skolems.split_off(start);
            for owner in owners(&result) {
                self.owned_skolems.entry(owner).or_default().introduced.extend(&skolems);
            }
        }

        Ok(result)
    }

    pub(crate) fn with_peer_skolems<T, F, O, I>(&mut self, f: F, owners: O) -> QueryResult<T>
    where
        F: FnOnce(&mut CheckState) -> QueryResult<T>,
        O: FnOnce(&T) -> I,
        I: IntoIterator<Item = SkolemOwner>,
    {
        self.with_introduced_skolems(
            |state| {
                let start = state.introduced_skolems.len();
                let result = f(state)?;
                state.peer_skolems.extend(&state.introduced_skolems[start..]);

                Ok(result)
            },
            owners,
        )
    }

    pub(crate) fn next_skolem_scope(&self) -> SkolemScope {
        self.names.next_scope()
    }

    pub(crate) fn own_matched_binder(&mut self, binder: tree::BinderId) {
        self.owned_skolems.entry(SkolemOwner::Binder(binder)).or_default().matched = true;
    }

    pub(crate) fn own_matched_expression(&mut self, mut expression: tree::ExpressionId) {
        let owner = SkolemOwner::Expression(expression);
        self.owned_skolems.entry(owner).or_default().matched = true;

        loop {
            match self.checked.tree[expression].kind {
                tree::ExpressionKind::TermApplication { function, .. } => {
                    expression = function;
                }
                tree::ExpressionKind::EvidenceApplication { function, .. } => {
                    let owner = SkolemOwner::Expression(expression);
                    self.owned_skolems.entry(owner).or_default().matched = true;
                    expression = function;
                }
                _ => break,
            }
        }
    }

    pub fn insert_error(&mut self, kind: impl Into<ErrorKind>) {
        let kind = kind.into();
        let crumbs = self.crumbs.iter().copied().collect();
        self.checked.errors.push(CheckingError { kind, crumbs });
    }

    pub fn defer_partial_synonym(&mut self, partial: TypeId, kind: TypeErrorKind) {
        let crumbs = self.crumbs.iter().copied().collect();
        let error = CheckingError { kind: kind.into(), crumbs };
        self.deferred_synonyms.push(DeferredSynonym { partial, error });
    }

    pub fn insert_unique_error(&mut self, kind: ErrorKind, crumbs: Arc<[ErrorCrumb]>) {
        let error = CheckingError { kind, crumbs };

        if !self.checked.errors.contains(&error) {
            self.checked.errors.push(error);
        }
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
        let crumbs = self.crumbs.iter().copied().collect();
        self.implications.current_mut().wanted.push_back(WantedConstraint {
            constraint,
            evidence,
            crumbs,
        });
        evidence
    }

    pub fn push_given(&mut self, constraint: TypeId) -> EvidenceBinderId {
        let binder = self.checked.evidence.fresh_binder(constraint);
        self.push_given_evidence(constraint, Evidence::Given(binder));
        binder
    }

    pub fn push_given_evidence(&mut self, constraint: TypeId, evidence: Evidence) {
        self.implications.current_mut().given.push(GivenConstraint { constraint, evidence });
    }

    pub fn allocate_expression(
        &mut self,
        type_id: TypeId,
        kind: tree::ExpressionKind,
    ) -> tree::ExpressionId {
        let expression = tree::Expression { type_id, kind, source: None };
        self.checked.tree.allocate_expression(expression)
    }

    #[inline]
    pub(crate) fn retain_expression_judgment(&mut self, expression: tree::ExpressionId) {
        self.judgments.insert(expression);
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

    pub fn within_implication<T>(
        &mut self,
        implication: Option<ImplicationId>,
        f: impl FnOnce(&mut CheckState) -> T,
    ) -> T {
        let enclosing = self.implications.current();
        self.implications.enter(implication.unwrap_or(enclosing));
        let result = f(self);
        self.implications.enter(enclosing);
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

        for index in 0..self.bindings.renamings.len() {
            let renaming = Rc::clone(&self.bindings.renamings[index]);

            variable.kind = renaming.substitute(self, context, variable.kind)?;
            if let Some((name, depth)) = renaming.replacement(variable.name) {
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
        let implication = self.implications.current();
        let unsolved = constraint::solve_implication(self, context, implication)?;

        Ok(unsolved.residuals)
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

#[cfg(test)]
mod tests {
    use super::PackedDepth;
    use crate::core::Depth;

    #[test]
    fn packed_depth_round_trips() {
        for depth in [0, 255, 256, 65_535, 65_536, 70_000, 16_777_215].map(Depth) {
            assert_eq!(PackedDepth::pack(depth).unpack(), depth);
        }
    }
}
