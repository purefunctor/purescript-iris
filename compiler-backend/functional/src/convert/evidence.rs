use building_types::QueryResult;
use checking::evidence::{
    Evidence, EvidenceBinderId, EvidenceId, EvidenceState, EvidenceVarId, InstanceCandidateOrigin,
};
use itertools::Itertools;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use smallvec::SmallVec;
use smol_str::{SmolStr, SmolStrBuilder, format_smolstr};

use crate::error::UnsupportedState;
use crate::optimize::ExpressionReachability;
use crate::tree::{
    Binding, Declaration, DeclarationKind, ExpressionId, ExpressionKind, Global, GlobalId,
    InstanceIdentity, Parameter, ReflectableEvidence, ReflectableOrdering, Storage,
    SynthesizedEvidence,
};

use super::{BindingSource, Context, ConversionResult, lowercase_initial};

const MAX_EVIDENCE_NAME_FRAGMENTS: usize = 4;
const MAX_INLINE_EVIDENCE_DEPTH: usize = 32;

#[derive(Default)]
pub(super) struct EvidenceScope {
    // Evidence containing local dictionary parameters cannot escape its lexical scope.
    constructions: FxHashMap<EvidenceKey, EvidenceConstruction>,
    bindings: Vec<EvidenceBinding>,
}

#[derive(Default)]
pub(super) struct EvidenceHoisting {
    // Closed evidence is collected across lexical scopes so repetition can introduce a module global.
    occurrences: FxHashMap<ClosedEvidenceKey, EvidenceOccurrences>,
    pub(super) recorded: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ClosedEvidenceKey {
    Dictionary(EvidenceKey),
    Member { member: (files::FileId, indexing::TermItemId), evidence: EvidenceKey },
}

#[derive(Default)]
struct EvidenceOccurrences {
    expressions: SmallVec<[ExpressionId; 2]>,
    constraint: Option<checking::TypeId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct EvidenceKey(u32);

#[derive(Clone, PartialEq, Eq, Hash)]
enum EvidenceKeyKind {
    Given(EvidenceBinderId),
    Instance { origin: InstanceCandidateOrigin, subgoals: Vec<EvidenceKey> },
    Superclass { parent: EvidenceKey, superclass: checking::evidence::SuperclassId },
    Opaque(EvidenceId),
    InvalidEvidence(EvidenceId),
    InvalidVariable(EvidenceVarId),
}

struct EvidenceKeyData {
    closed: bool,
    dependency_order: usize,
    inline_height: usize,
}

#[derive(Default)]
pub(super) struct EvidenceKeys {
    keys: indexmap::IndexMap<EvidenceKeyKind, EvidenceKeyData, FxBuildHasher>,
    evidence: Vec<KeyState>,
    steps: Vec<EvidenceKeyStep>,
    results: Vec<EvidenceKey>,
}

#[derive(Clone, Copy)]
enum KeyState {
    Unseen,
    Visiting,
    Ready(EvidenceKey),
}

enum EvidenceKeyStep {
    Enter(EvidenceId),
    InvalidVariable(EvidenceVarId),
    FinishVariable(EvidenceId),
    FinishInstance { evidence: EvidenceId, origin: InstanceCandidateOrigin, subgoals: usize },
    FinishSuperclass { evidence: EvidenceId, superclass: checking::evidence::SuperclassId },
}

impl EvidenceKeys {
    fn key(&mut self, evidences: &checking::evidence::Evidences, root: EvidenceId) -> EvidenceKey {
        if let Some(KeyState::Ready(key)) = self.evidence.get(root.0 as usize) {
            return *key;
        }

        let mut steps = std::mem::take(&mut self.steps);
        let mut results = std::mem::take(&mut self.results);
        steps.push(EvidenceKeyStep::Enter(root));

        while let Some(step) = steps.pop() {
            match step {
                EvidenceKeyStep::Enter(evidence) => {
                    let index = evidence.0 as usize;
                    if index >= self.evidence.len() {
                        self.evidence.resize(index + 1, KeyState::Unseen);
                    }
                    match self.evidence[index] {
                        KeyState::Unseen => self.evidence[index] = KeyState::Visiting,
                        KeyState::Ready(key) => {
                            results.push(key);
                            continue;
                        }
                        KeyState::Visiting => {
                            results.push(self.intern(EvidenceKeyKind::InvalidEvidence(evidence)));
                            continue;
                        }
                    }

                    match &evidences[evidence] {
                        Evidence::Variable(variable) => {
                            let EvidenceState::Solved(child) = evidences[*variable].state else {
                                let key = self.intern(EvidenceKeyKind::InvalidVariable(*variable));
                                self.evidence[index] = KeyState::Ready(key);
                                results.push(key);
                                continue;
                            };
                            steps.push(EvidenceKeyStep::FinishVariable(evidence));
                            steps.push(EvidenceKeyStep::Enter(child));
                        }
                        Evidence::Given(binder) => {
                            let key = self.intern(EvidenceKeyKind::Given(*binder));
                            self.evidence[index] = KeyState::Ready(key);
                            results.push(key);
                        }
                        Evidence::Instance { origin, subgoals } => {
                            steps.push(EvidenceKeyStep::FinishInstance {
                                evidence,
                                origin: *origin,
                                subgoals: subgoals.len(),
                            });
                            steps.extend(subgoals.iter().rev().map(|subgoal| {
                                match evidences[*subgoal].state {
                                    EvidenceState::Solved(evidence) => {
                                        EvidenceKeyStep::Enter(evidence)
                                    }
                                    EvidenceState::Unsolved | EvidenceState::Error => {
                                        EvidenceKeyStep::InvalidVariable(*subgoal)
                                    }
                                }
                            }));
                        }
                        Evidence::Superclass { parent, superclass } => {
                            steps.push(EvidenceKeyStep::FinishSuperclass {
                                evidence,
                                superclass: *superclass,
                            });
                            steps.push(EvidenceKeyStep::Enter(*parent));
                        }
                        Evidence::Trivial | Evidence::Synthesized(_) => {
                            let key = self.intern(EvidenceKeyKind::Opaque(evidence));
                            self.evidence[index] = KeyState::Ready(key);
                            results.push(key);
                        }
                    }
                }
                EvidenceKeyStep::InvalidVariable(variable) => {
                    results.push(self.intern(EvidenceKeyKind::InvalidVariable(variable)));
                }
                EvidenceKeyStep::FinishVariable(evidence) => {
                    let key = results
                        .last()
                        .expect("invariant violated: evidence variable has no child key");
                    self.evidence[evidence.0 as usize] = KeyState::Ready(*key);
                }
                EvidenceKeyStep::FinishInstance { evidence, origin, subgoals } => {
                    let first = results.len() - subgoals;
                    let subgoals = results.drain(first..).collect();
                    let key = self.intern(EvidenceKeyKind::Instance { origin, subgoals });
                    self.evidence[evidence.0 as usize] = KeyState::Ready(key);
                    results.push(key);
                }
                EvidenceKeyStep::FinishSuperclass { evidence, superclass } => {
                    let parent = results
                        .pop()
                        .expect("invariant violated: superclass evidence has no parent key");
                    let key = self.intern(EvidenceKeyKind::Superclass { parent, superclass });
                    self.evidence[evidence.0 as usize] = KeyState::Ready(key);
                    results.push(key);
                }
            }
        }

        let key = results.pop().expect("invariant violated: evidence has no key");
        self.steps = steps;
        self.results = results;
        key
    }

    fn intern(&mut self, kind: EvidenceKeyKind) -> EvidenceKey {
        if let Some(index) = self.keys.get_index_of(&kind) {
            return EvidenceKey(index as u32);
        }

        let (closed, dependency_order, inline_height) = match &kind {
            EvidenceKeyKind::Given(_) => (false, 0, 0),
            EvidenceKeyKind::Opaque(_) => (true, 0, 0),
            EvidenceKeyKind::InvalidEvidence(_) | EvidenceKeyKind::InvalidVariable(_) => {
                (false, 0, 0)
            }
            EvidenceKeyKind::Instance { subgoals, .. } => {
                let closed = subgoals.iter().all(|key| self.data(*key).closed);
                let dependency_order = subgoals
                    .iter()
                    .map(|key| self.data(*key).dependency_order)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1);
                let inline_height = subgoals
                    .iter()
                    .map(|key| self.data(*key).inline_height)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1)
                    % MAX_INLINE_EVIDENCE_DEPTH;
                (closed, dependency_order, inline_height)
            }
            EvidenceKeyKind::Superclass { parent, .. } => {
                let parent = self.data(*parent);
                let dependency_order = parent.dependency_order.saturating_add(1);
                let inline_height =
                    parent.inline_height.saturating_add(1) % MAX_INLINE_EVIDENCE_DEPTH;
                (parent.closed, dependency_order, inline_height)
            }
        };
        let (index, _) = self
            .keys
            .insert_full(kind, EvidenceKeyData { closed, dependency_order, inline_height });
        EvidenceKey(index as u32)
    }

    fn data(&self, key: EvidenceKey) -> &EvidenceKeyData {
        &self.keys[key.0 as usize]
    }

    fn kind(&self, key: EvidenceKey) -> &EvidenceKeyKind {
        self.keys.get_index(key.0 as usize).unwrap().0
    }

    fn is_closed(&self, key: EvidenceKey) -> bool {
        self.data(key).closed
    }

    fn dependency_order(&self, key: EvidenceKey) -> usize {
        self.data(key).dependency_order
    }

    fn is_self_contained(&self, key: EvidenceKey) -> bool {
        self.dependency_order(key) < MAX_INLINE_EVIDENCE_DEPTH
    }

    fn is_cut_point(&self, key: EvidenceKey) -> bool {
        let data = self.data(key);
        data.dependency_order != 0 && data.inline_height == 0
    }
}

impl ClosedEvidenceKey {
    fn dependency_order(&self, keys: &EvidenceKeys) -> usize {
        match self {
            ClosedEvidenceKey::Dictionary(evidence) => keys.dependency_order(*evidence),
            ClosedEvidenceKey::Member { evidence, .. } => {
                keys.dependency_order(*evidence).saturating_add(1)
            }
        }
    }

    fn contains_unsafe_instance(
        &self,
        keys: &EvidenceKeys,
        unsafe_instance: &impl Fn(InstanceIdentity) -> bool,
    ) -> bool {
        let evidence = match self {
            ClosedEvidenceKey::Dictionary(evidence)
            | ClosedEvidenceKey::Member { evidence, .. } => evidence,
        };
        evidence_contains_unsafe_instance(keys, *evidence, unsafe_instance)
    }
}

impl EvidenceHoisting {
    fn record(
        &mut self,
        key: ClosedEvidenceKey,
        expression: ExpressionId,
        constraint: Option<checking::TypeId>,
    ) {
        self.recorded = true;
        let occurrences = self.occurrences.entry(key).or_default();
        occurrences.expressions.push(expression);

        occurrences.constraint = occurrences.constraint.or(constraint);
    }
}

#[derive(Clone)]
enum EvidenceConstruction {
    Inline(ExpressionId),
    Shared(Parameter),
}

struct EvidenceBinding {
    evidence: EvidenceKey,
    binding: Binding,
}

#[derive(Default)]
struct EvidenceOccurrence {
    constructions: FxHashMap<EvidenceKey, OccurrenceConstruction>,
    bindings: Vec<OccurrenceBinding>,
    next_order: usize,
}

#[derive(Clone)]
enum OccurrenceConstruction {
    Inline { expression: ExpressionId, order: usize },
    Shared(Parameter),
}

struct OccurrenceBinding {
    order: usize,
    binding: Binding,
}

enum EvidenceConversionStep {
    Variable {
        variable: EvidenceVarId,
        constraint: Option<checking::TypeId>,
    },
    Evidence {
        evidence: EvidenceId,
        constraint: Option<checking::TypeId>,
    },
    FinishVariable(EvidenceVarId),
    FinishInstance {
        evidence: EvidenceKey,
        function: ExpressionId,
        arguments: usize,
        constraint: Option<checking::TypeId>,
    },
    FinishSuperclass {
        evidence: EvidenceKey,
        superclass: checking::evidence::SuperclassId,
        constraint: Option<checking::TypeId>,
    },
}

#[derive(Default)]
pub(super) struct EvidenceWorkspace {
    steps: Vec<EvidenceConversionStep>,
    expressions: Vec<ExpressionId>,
    lowering: Vec<bool>,
}

pub(super) fn evidence_variable(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    variable: EvidenceVarId,
    constraint: Option<checking::TypeId>,
) -> ConversionResult<ExpressionId> {
    if let EvidenceState::Solved(evidence) = context.checked.evidence[variable].state
        && let Some(expression) = evidence_leaf(context, evidence)?
    {
        return Ok(expression);
    }
    let mut workspace = std::mem::take(&mut context.evidence_workspace);
    let EvidenceWorkspace { steps, expressions, lowering } = &mut workspace;
    steps.push(EvidenceConversionStep::Variable { variable, constraint });
    let mut occurrence = EvidenceOccurrence::default();

    while let Some(step) = steps.pop() {
        match step {
            EvidenceConversionStep::Variable { variable, constraint } => {
                let index = variable.0 as usize;
                if index >= lowering.len() {
                    lowering.resize(index + 1, false);
                }
                if std::mem::replace(&mut lowering[index], true) {
                    return Err(context.unsupported(UnsupportedState::CyclicEvidence(variable)));
                }
                match context.checked.evidence[variable].state {
                    EvidenceState::Unsolved => {
                        return Err(
                            context.unsupported(UnsupportedState::UnsolvedEvidence(variable))
                        );
                    }
                    EvidenceState::Solved(evidence) => {
                        if let Some(expression) = evidence_leaf(context, evidence)? {
                            expressions.push(expression);
                            lowering[index] = false;
                            continue;
                        }
                        steps.push(EvidenceConversionStep::FinishVariable(variable));
                        steps.push(EvidenceConversionStep::Evidence { evidence, constraint });
                    }
                    EvidenceState::Error => {
                        return Err(context.unsupported(UnsupportedState::EvidenceError(variable)));
                    }
                }
            }
            EvidenceConversionStep::Evidence { evidence, constraint } => {
                match &context.checked.evidence[evidence] {
                    Evidence::Variable(variable) => {
                        steps.push(EvidenceConversionStep::Variable {
                            variable: *variable,
                            constraint,
                        });
                    }
                    Evidence::Instance { origin, subgoals } => {
                        if subgoals.is_empty() {
                            let global = context.instance_global(*origin)?;
                            expressions.push(context.expression(ExpressionKind::Global { global }));
                            continue;
                        }
                        let evidence = context.evidence_key(evidence);
                        if let Some(expression) =
                            context.shared_evidence(&mut occurrence, evidence)?
                        {
                            expressions.push(expression);
                            continue;
                        }
                        let global = context.instance_global(*origin)?;
                        let function = context.expression(ExpressionKind::Global { global });
                        steps.push(EvidenceConversionStep::FinishInstance {
                            evidence,
                            function,
                            arguments: subgoals.len(),
                            constraint,
                        });
                        steps.extend(subgoals.iter().rev().map(|variable| {
                            EvidenceConversionStep::Variable {
                                variable: *variable,
                                constraint: None,
                            }
                        }));
                    }
                    Evidence::Superclass { parent, superclass } => {
                        let evidence = context.evidence_key(evidence);
                        if let Some(expression) =
                            context.shared_evidence(&mut occurrence, evidence)?
                        {
                            expressions.push(expression);
                            continue;
                        }
                        steps.push(EvidenceConversionStep::FinishSuperclass {
                            evidence,
                            superclass: *superclass,
                            constraint,
                        });
                        steps.push(EvidenceConversionStep::Evidence {
                            evidence: *parent,
                            constraint: None,
                        });
                    }
                    Evidence::Given(_) | Evidence::Trivial | Evidence::Synthesized(_) => {
                        expressions.push(evidence_leaf(context, evidence)?.unwrap());
                    }
                }
            }
            EvidenceConversionStep::FinishVariable(variable) => {
                lowering[variable.0 as usize] = false;
            }
            EvidenceConversionStep::FinishInstance {
                evidence,
                function,
                arguments,
                constraint,
            } => {
                let first = expressions.len() - arguments;
                let construction = context.expression(ExpressionKind::Application {
                    function,
                    arguments: crate::tree::CallArguments::from_slice(&expressions[first..]),
                    synthetic: true,
                });
                expressions.truncate(first);
                let expression =
                    context.record_evidence(&mut occurrence, evidence, construction, constraint)?;
                expressions.push(expression);
            }
            EvidenceConversionStep::FinishSuperclass { evidence, superclass, constraint } => {
                let record = expressions
                    .pop()
                    .expect("invariant violated: superclass evidence has no parent expression");
                let field = context.superclass_field(superclass)?;
                let accessor = context.expression(ExpressionKind::Project { record, field });
                let construction = context.expression(ExpressionKind::Application {
                    function: accessor,
                    arguments: smallvec::SmallVec::new(),
                    synthetic: true,
                });
                let expression =
                    context.record_evidence(&mut occurrence, evidence, construction, constraint)?;
                expressions.push(expression);
            }
        }
    }

    let expression =
        expressions.pop().expect("invariant violated: evidence conversion produced no expression");
    debug_assert!(expressions.is_empty());
    context.evidence_workspace = workspace;
    Ok(bind_evidence_occurrence(context, occurrence, expression))
}

fn evidence_leaf(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    evidence: EvidenceId,
) -> ConversionResult<Option<ExpressionId>> {
    let expression = match &context.checked.evidence[evidence] {
        Evidence::Instance { origin, subgoals } if subgoals.is_empty() => {
            let global = context.instance_global(*origin)?;
            context.expression(ExpressionKind::Global { global })
        }
        Evidence::Given(binder) => {
            if let Some((parameter, key)) = context.service_binder(*binder).cloned() {
                context.merged_service_evidence(parameter, key)?
            } else {
                let parameter = context.evidence_parameter(*binder)?;
                context.expression(ExpressionKind::Local { parameter })
            }
        }
        Evidence::Trivial => context.expression(ExpressionKind::TrivialEvidence),
        Evidence::Synthesized(evidence) => synthesized_evidence(context, evidence)?,
        _ => return Ok(None),
    };
    Ok(Some(expression))
}

fn bind_evidence_occurrence(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    mut occurrence: EvidenceOccurrence,
    body: ExpressionId,
) -> ExpressionId {
    if occurrence.bindings.is_empty() {
        return body;
    }
    occurrence.bindings.sort_by_key(|binding| binding.order);
    let bindings = occurrence.bindings.into_iter().map(|binding| binding.binding);
    context.expression(ExpressionKind::Let { recursive: false, bindings: bindings.collect(), body })
}

fn synthesized_evidence(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    evidence: &checking::evidence::SynthesizedEvidence,
) -> ConversionResult<ExpressionId> {
    let evidence = match evidence {
        checking::evidence::SynthesizedEvidence::IsSymbol(symbol) => {
            SynthesizedEvidence::IsSymbol(symbol.clone())
        }
        checking::evidence::SynthesizedEvidence::Service(role) => {
            return context.service_evidence(role.clone());
        }
        checking::evidence::SynthesizedEvidence::Reflectable(reflectable) => {
            let reflectable = match reflectable {
                checking::evidence::ReflectableEvidence::Integer(value) => {
                    ReflectableEvidence::Integer(*value)
                }
                checking::evidence::ReflectableEvidence::String(value) => {
                    ReflectableEvidence::String(value.clone())
                }
                checking::evidence::ReflectableEvidence::Boolean(value) => {
                    ReflectableEvidence::Boolean(*value)
                }
                checking::evidence::ReflectableEvidence::Ordering(ordering) => {
                    let ordering = match ordering {
                        checking::evidence::ReflectableOrdering::Less => ReflectableOrdering::Less,
                        checking::evidence::ReflectableOrdering::Equal => {
                            ReflectableOrdering::Equal
                        }
                        checking::evidence::ReflectableOrdering::Greater => {
                            ReflectableOrdering::Greater
                        }
                    };
                    ReflectableEvidence::Ordering(ordering)
                }
            };
            SynthesizedEvidence::Reflectable(reflectable)
        }
    };
    Ok(context.expression(ExpressionKind::SynthesizedEvidence { evidence }))
}

fn order_evidence_bindings(
    keys: &EvidenceKeys,
    mut bindings: Vec<EvidenceBinding>,
) -> Vec<Binding> {
    // Every prerequisite precedes the evidence that consumes it, so this order places inputs
    // before the non-recursive bindings that reference them.
    bindings.sort_by_key(|binding| keys.dependency_order(binding.evidence));
    let bindings = bindings.into_iter().map(|binding| binding.binding);
    bindings.collect()
}

impl<'c, Q> Context<'c, Q>
where
    Q: checking::ExternalQueries,
{
    pub(super) fn evidence_scope(
        &mut self,
        convert: impl FnOnce(&mut Context<'c, Q>) -> ConversionResult<ExpressionId>,
    ) -> ConversionResult<ExpressionId> {
        self.evidence_scopes.push(EvidenceScope::default());
        let result = convert(self);
        let scope = self
            .evidence_scopes
            .pop()
            .expect("invariant violated: evidence scope disappeared during conversion");
        let body = result?;
        if scope.bindings.is_empty() {
            return Ok(body);
        }
        let bindings = order_evidence_bindings(&self.evidence_keys, scope.bindings);
        Ok(self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body,
        }))
    }

    pub(super) fn hoist_closed_evidence(
        &mut self,
        declarations: &mut Vec<Declaration>,
        roots: Vec<ExpressionId>,
    ) -> ConversionResult<()> {
        let occurrences = std::mem::take(&mut self.evidence_hoisting.occurrences);
        let repeated =
            occurrences.into_iter().filter(|(_, occurrences)| occurrences.expressions.len() >= 2);
        let mut repeated = repeated.peekable();
        if repeated.peek().is_none() {
            return Ok(());
        }

        let mut reachable = ExpressionReachability::new(&self.storage);
        reachable.visit(&self.storage, roots, |_, _| {});
        let unsafe_instances = std::cell::OnceCell::new();
        let unsafe_instance = |identity| {
            let (InstanceIdentity::Declared(file_id, _) | InstanceIdentity::Derived(file_id, _)) =
                identity;
            file_id == self.file_id
                && unsafe_instances
                    .get_or_init(|| unsafe_local_instances(&self.storage, declarations))
                    .contains(&identity)
        };

        let mut candidates = Vec::new();
        let mut seen = FxHashSet::default();
        for (key, mut occurrences) in repeated {
            seen.clear();
            occurrences
                .expressions
                .retain(|expression| reachable.contains(*expression) && seen.insert(*expression));

            // Evidence construction is shareable by compiler contract, but forcing
            // a local recursive initializer during module initialization is not.
            if occurrences.expressions.len() < 2
                || key.contains_unsafe_instance(&self.evidence_keys, &unsafe_instance)
            {
                continue;
            }

            candidates.push((key, occurrences));
        }

        candidates.sort_by_key(|(key, occurrences)| {
            let first = occurrences.expressions[0].into_raw().into_u32();
            (key.dependency_order(&self.evidence_keys), first)
        });

        for (key, occurrences) in candidates {
            let name = self.closed_evidence_name(&key, occurrences.constraint)?;
            let global = self.fresh_generated_global(name)?;
            let replacement = ExpressionKind::Global { global: Global::clone(&global) };

            let (first, remaining) = occurrences
                .expressions
                .split_first()
                .expect("invariant violated: repeated evidence has no occurrence");
            let initializer =
                self.storage.relocate_expression(*first, ExpressionKind::clone(&replacement));
            let origin = self.storage[initializer].origin;

            for &expression in remaining {
                self.storage
                    .replace_expression_kind(expression, ExpressionKind::clone(&replacement));
            }

            let declaration = Declaration {
                global,
                exported: false,
                recursive_group: None,
                kind: DeclarationKind::Value(initializer),
                origin,
            };
            declarations.push(declaration);
        }

        Ok(())
    }

    pub(super) fn record_closed_member_selection(
        &mut self,
        function: ExpressionId,
        evidence_variable: EvidenceVarId,
        constraint: checking::TypeId,
        selection: ExpressionId,
    ) -> ConversionResult<ExpressionId> {
        let ExpressionKind::Global { global } = &self.storage[function].kind else {
            return Ok(selection);
        };
        let GlobalId::Term(file_id, term_id) = global.id else {
            return Ok(selection);
        };
        if !self.with_indexed(file_id, |indexed| {
            matches!(indexed.items[term_id].kind, indexing::IndexedTermItemKind::ClassMember { .. })
        })? {
            return Ok(selection);
        }

        let EvidenceState::Solved(evidence_id) = self.checked.evidence[evidence_variable].state
        else {
            return Ok(selection);
        };
        let evidence = self.evidence_key(evidence_id);
        if !self.evidence_keys.is_closed(evidence)
            || !self.evidence_keys.is_self_contained(evidence)
        {
            return Ok(selection);
        }

        let key = ClosedEvidenceKey::Member { member: (file_id, term_id), evidence };
        self.evidence_hoisting.record(key, selection, Some(constraint));

        Ok(selection)
    }

    fn shared_evidence(
        &mut self,
        occurrence: &mut EvidenceOccurrence,
        evidence: EvidenceKey,
    ) -> ConversionResult<Option<ExpressionId>> {
        let parameter = if self.evidence_keys.is_self_contained(evidence) {
            if self.evidence_keys.is_closed(evidence) {
                return Ok(None);
            }
            let Some(scope) = self.evidence_scopes.last() else { return Ok(None) };
            let Some(construction) = scope.constructions.get(&evidence).cloned() else {
                return Ok(None);
            };
            match construction {
                EvidenceConstruction::Shared(parameter) => parameter,
                EvidenceConstruction::Inline(expression) => {
                    // The first occurrence stays inline until repetition justifies a binding.
                    // Replacing its arena node with a local updates that occurrence without a
                    // separate tree pass.
                    let parameter = self.evidence_binding(expression)?;
                    let local = ExpressionKind::Local { parameter: Parameter::clone(&parameter) };
                    let construction = self.storage.relocate_expression(expression, local);
                    let scope = self
                        .evidence_scopes
                        .last_mut()
                        .expect("invariant violated: evidence scope disappeared during conversion");
                    scope.constructions.insert(
                        evidence,
                        EvidenceConstruction::Shared(Parameter::clone(&parameter)),
                    );
                    scope.bindings.push(EvidenceBinding {
                        evidence,
                        binding: Binding {
                            parameter: Parameter::clone(&parameter),
                            expression: construction,
                            source_order: 0,
                            origin: None,
                        },
                    });
                    parameter
                }
            }
        } else {
            let Some(construction) = occurrence.constructions.get(&evidence).cloned() else {
                return Ok(None);
            };
            match construction {
                OccurrenceConstruction::Shared(parameter) => parameter,
                OccurrenceConstruction::Inline { expression, order } => {
                    let parameter = self.evidence_binding(expression)?;
                    let local = ExpressionKind::Local { parameter: Parameter::clone(&parameter) };
                    let construction = self.storage.relocate_expression(expression, local);
                    occurrence.constructions.insert(
                        evidence,
                        OccurrenceConstruction::Shared(Parameter::clone(&parameter)),
                    );
                    occurrence.bindings.push(OccurrenceBinding {
                        order,
                        binding: Binding {
                            parameter: Parameter::clone(&parameter),
                            expression: construction,
                            source_order: order,
                            origin: None,
                        },
                    });
                    parameter
                }
            }
        };
        Ok(Some(self.expression(ExpressionKind::Local { parameter })))
    }

    fn record_evidence(
        &mut self,
        occurrence: &mut EvidenceOccurrence,
        evidence: EvidenceKey,
        construction: ExpressionId,
        constraint: Option<checking::TypeId>,
    ) -> ConversionResult<ExpressionId> {
        if self.evidence_keys.is_self_contained(evidence) {
            if self.evidence_keys.is_closed(evidence) {
                let key = ClosedEvidenceKey::Dictionary(evidence);
                self.evidence_hoisting.record(key, construction, constraint);
                return Ok(construction);
            }
            let Some(scope) = self.evidence_scopes.last_mut() else { return Ok(construction) };
            scope.constructions.insert(evidence, EvidenceConstruction::Inline(construction));
            return Ok(construction);
        }

        let order = occurrence.next_order;
        occurrence.next_order += 1;
        if self.evidence_keys.is_cut_point(evidence) {
            let parameter = self.evidence_binding(construction)?;
            occurrence
                .constructions
                .insert(evidence, OccurrenceConstruction::Shared(Parameter::clone(&parameter)));
            occurrence.bindings.push(OccurrenceBinding {
                order,
                binding: Binding {
                    parameter: Parameter::clone(&parameter),
                    expression: construction,
                    source_order: order,
                    origin: None,
                },
            });
            // Dictionary applications are intentionally not simple expressions, so the functional
            // optimizer preserves this binding and the bounded-depth contract for later backends.
            return Ok(self.expression(ExpressionKind::Local { parameter }));
        }
        occurrence
            .constructions
            .insert(evidence, OccurrenceConstruction::Inline { expression: construction, order });
        Ok(construction)
    }

    fn evidence_binding(&mut self, expression: ExpressionId) -> ConversionResult<Parameter> {
        let ExpressionKind::Application { function, .. } = self.storage[expression].kind else {
            unreachable!("invariant violated: expected a dictionary construction")
        };
        let name = match &self.storage[function].kind {
            ExpressionKind::Global { global } => &global.item_name,
            ExpressionKind::Project { field, .. } => &field.name,
            _ => unreachable!("invariant violated: expected an instance or superclass"),
        };
        self.fresh_parameter(format_smolstr!("{name}Dict"))
    }

    fn evidence_key(&mut self, evidence: EvidenceId) -> EvidenceKey {
        self.evidence_keys.key(&self.checked.evidence, evidence)
    }

    fn evidence_dictionary_name(&self, evidence: EvidenceKey) -> ConversionResult<SmolStr> {
        let base = self.evidence_name_base(evidence)?;
        Ok(format_smolstr!("{base}Dict"))
    }

    fn closed_evidence_name(
        &self,
        key: &ClosedEvidenceKey,
        constraint: Option<checking::TypeId>,
    ) -> ConversionResult<SmolStr> {
        let dictionary_name = match constraint {
            Some(constraint) => self.evidence_parameter_name(constraint)?,
            None => {
                let (ClosedEvidenceKey::Dictionary(evidence)
                | ClosedEvidenceKey::Member { evidence, .. }) = key;
                self.evidence_dictionary_name(*evidence)?
            }
        };
        match key {
            ClosedEvidenceKey::Dictionary(_) => Ok(dictionary_name),
            ClosedEvidenceKey::Member { member: (file_id, term_id), .. } => {
                let member_name = uppercase_initial(&self.term_name(*file_id, *term_id)?);
                Ok(format_smolstr!("{dictionary_name}{member_name}"))
            }
        }
    }

    fn evidence_name_base(&self, evidence: EvidenceKey) -> ConversionResult<SmolStr> {
        let mut name = match self.evidence_keys.kind(evidence) {
            EvidenceKeyKind::Instance { origin, .. } => {
                let identity = instance_identity(*origin);
                self.instance_name(identity)?.to_string()
            }
            EvidenceKeyKind::Superclass { parent, superclass } => {
                let parent = self.evidence_name_base(*parent)?;
                let field = self.superclass_field(*superclass)?;
                format!("{parent}{}", uppercase_initial(&field.name))
            }
            EvidenceKeyKind::Given(_)
            | EvidenceKeyKind::Opaque(_)
            | EvidenceKeyKind::InvalidEvidence(_)
            | EvidenceKeyKind::InvalidVariable(_) => String::from("evidence"),
        };

        if let EvidenceKeyKind::Instance { subgoals, .. } = self.evidence_keys.kind(evidence) {
            for subgoal in subgoals {
                let subgoal = self.evidence_name_base(*subgoal)?;
                name.push_str(&uppercase_initial(&subgoal));
            }
        }

        Ok(SmolStr::new(name))
    }

    pub(super) fn evidence_parameter(
        &mut self,
        binder: EvidenceBinderId,
    ) -> ConversionResult<Parameter> {
        self.parameter(BindingSource::Evidence(binder), |context| {
            let constraint = context.checked.evidence[binder].constraint;
            context.evidence_parameter_name(constraint)
        })
    }

    fn evidence_parameter_name(&self, constraint: checking::TypeId) -> QueryResult<SmolStr> {
        let mut current = constraint;
        let mut arguments = SmallVec::<[_; 4]>::new();
        loop {
            match *self.queries.lookup_type(current) {
                checking::Type::Application(function, argument) => {
                    arguments.push(argument);
                    current = function;
                }
                checking::Type::KindApplication(function, _)
                | checking::Type::Kinded(function, _) => current = function,
                checking::Type::Constructor(file_id, type_id)
                | checking::Type::Synonym(file_id, type_id) => {
                    let Some(class_name) = self.type_item_name(file_id, type_id)? else {
                        return Ok(SmolStr::new("dictionary"));
                    };
                    let Some(mut name) = lowercase_initial(&class_name) else {
                        return Ok(SmolStr::new("dictionary"));
                    };
                    let mut fragments = 0;
                    for argument in arguments.into_iter().rev() {
                        self.append_evidence_type_name(&mut name, argument, &mut fragments)?;
                    }
                    name.push_str("Dict");
                    return Ok(name.finish());
                }
                _ => return Ok(SmolStr::new("dictionary")),
            }
        }
    }

    fn append_evidence_type_name(
        &self,
        name: &mut SmolStrBuilder,
        type_id: checking::TypeId,
        fragments: &mut usize,
    ) -> QueryResult<()> {
        if *fragments >= MAX_EVIDENCE_NAME_FRAGMENTS {
            return Ok(());
        }
        match *self.queries.lookup_type(type_id) {
            checking::Type::Application(function, argument) => {
                self.append_evidence_type_name(name, function, fragments)?;
                self.append_evidence_type_name(name, argument, fragments)?;
            }
            checking::Type::KindApplication(function, _) | checking::Type::Kinded(function, _) => {
                self.append_evidence_type_name(name, function, fragments)?;
            }
            checking::Type::Forall(_, inner)
            | checking::Type::Constrained(_, inner)
            | checking::Type::ConstraintOrigin(inner, _) => {
                self.append_evidence_type_name(name, inner, fragments)?;
            }
            checking::Type::Function(_, _) => {
                append_evidence_name_fragment(name, "Function", fragments)
            }
            checking::Type::Constructor(file_id, type_id)
            | checking::Type::Synonym(file_id, type_id) => {
                if let Some(type_name) = self.type_item_name(file_id, type_id)? {
                    append_evidence_name_fragment(name, &type_name, fragments);
                }
            }
            checking::Type::Row(_) => append_evidence_name_fragment(name, "Row", fragments),
            checking::Type::Rigid(rigid, _, _) => {
                if let Some(type_name) = self.rigid_type_name(rigid)? {
                    append_evidence_name_fragment(name, &type_name, fragments);
                }
            }
            checking::Type::Integer(_)
            | checking::Type::String(..)
            | checking::Type::Unification(_)
            | checking::Type::Free(_)
            | checking::Type::Unknown(_) => {}
        }
        Ok(())
    }
}

fn append_evidence_name_fragment(name: &mut SmolStrBuilder, fragment: &str, fragments: &mut usize) {
    if *fragments >= MAX_EVIDENCE_NAME_FRAGMENTS {
        return;
    }
    let mut characters = fragment.chars();
    let Some(first) = characters.next() else { return };
    for character in first.to_uppercase() {
        name.push(character);
    }
    name.push_str(characters.as_str());
    *fragments += 1;
}

pub(super) fn instance_identity(origin: InstanceCandidateOrigin) -> InstanceIdentity {
    match origin {
        InstanceCandidateOrigin::Instance(file_id, instance) => {
            InstanceIdentity::Declared(file_id, instance)
        }
        InstanceCandidateOrigin::Derive(file_id, derive) => {
            InstanceIdentity::Derived(file_id, derive)
        }
    }
}

fn evidence_contains_unsafe_instance(
    keys: &EvidenceKeys,
    evidence: EvidenceKey,
    unsafe_instance: &impl Fn(InstanceIdentity) -> bool,
) -> bool {
    match keys.kind(evidence) {
        EvidenceKeyKind::Given(_)
        | EvidenceKeyKind::Opaque(_)
        | EvidenceKeyKind::InvalidEvidence(_)
        | EvidenceKeyKind::InvalidVariable(_) => false,
        EvidenceKeyKind::Instance { origin, subgoals } => {
            unsafe_instance(instance_identity(*origin))
                || subgoals.iter().any(|subgoal| {
                    evidence_contains_unsafe_instance(keys, *subgoal, unsafe_instance)
                })
        }
        EvidenceKeyKind::Superclass { parent, .. } => {
            evidence_contains_unsafe_instance(keys, *parent, unsafe_instance)
        }
    }
}

fn unsafe_local_instances(
    storage: &Storage,
    declarations: &[Declaration],
) -> FxHashSet<InstanceIdentity> {
    let has_instances = declarations.iter().any(|declaration| {
        matches!(declaration.global.id, GlobalId::Instance(_))
            && matches!(declaration.kind, DeclarationKind::Value(_))
    });
    if !has_instances {
        return FxHashSet::default();
    }

    let values = declarations.iter().filter_map(|declaration| match declaration.kind {
        DeclarationKind::Value(expression) => {
            Some((declaration.global.id, declaration.recursive_group, expression))
        }
        DeclarationKind::Constructor { .. } | DeclarationKind::Foreign => None,
    });
    let values = values.collect_vec();

    let positions = values.iter().enumerate().map(|(position, (global, _, _))| (*global, position));
    let positions = positions.collect::<FxHashMap<_, _>>();

    #[derive(Clone, Copy)]
    enum Safety {
        Unknown,
        Checking,
        Safe,
        Unsafe,
    }
    enum Work {
        Enter(usize),
        Finish(usize),
    }
    let mut safety = vec![Safety::Unknown; values.len()];
    let mut reachability = ExpressionReachability::new(storage);
    let mut pending = Vec::new();
    let mut unsafe_instances = FxHashSet::default();
    for (root, &(global, _, _)) in values.iter().enumerate() {
        let GlobalId::Instance(identity) = global else { continue };
        pending.push(Work::Enter(root));
        while let Some(step) = pending.pop() {
            let position = match step {
                Work::Finish(position) => {
                    safety[position] = Safety::Safe;
                    continue;
                }
                Work::Enter(position) => position,
            };
            match safety[position] {
                Safety::Safe => continue,
                Safety::Unknown if values[position].1.is_none() => {
                    safety[position] = Safety::Checking;
                    pending.push(Work::Finish(position));
                    reachability.visit(storage, [values[position].2], |_, kind| {
                        if let ExpressionKind::Constructor { global }
                        | ExpressionKind::Global { global } = kind
                            && let Some(&dependency) = positions.get(&global.id)
                        {
                            pending.push(Work::Enter(dependency));
                        }
                    });
                }
                Safety::Unknown | Safety::Checking | Safety::Unsafe => {
                    safety[position] = Safety::Unsafe;
                    for work in pending.drain(..) {
                        if let Work::Finish(ancestor) = work {
                            safety[ancestor] = Safety::Unsafe;
                        }
                    }
                    unsafe_instances.insert(identity);
                }
            }
        }
    }
    unsafe_instances
}

fn uppercase_initial(name: &str) -> String {
    let mut characters = name.chars();
    let Some(first) = characters.next() else { return String::new() };
    let first = first.to_uppercase().collect::<String>();
    format!("{first}{}", characters.as_str())
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use checking::evidence::{Evidences, ReflectableEvidence, SynthesizedEvidence};

    use super::*;
    use crate::tree::Expression;

    #[test]
    fn cut_points_account_for_branching_evidence() {
        let origin = InstanceCandidateOrigin::Instance(
            files::FileId::new(0),
            indexing::InstanceId::new(NonZeroU32::MIN),
        );
        let mut keys = EvidenceKeys::default();

        let mut deep = keys.intern(EvidenceKeyKind::Opaque(EvidenceId(0)));
        for _ in 0..MAX_INLINE_EVIDENCE_DEPTH {
            deep = keys.intern(EvidenceKeyKind::Instance { origin, subgoals: vec![deep] });
        }

        let mut sibling = keys.intern(EvidenceKeyKind::Opaque(EvidenceId(1)));
        for _ in 1..MAX_INLINE_EVIDENCE_DEPTH {
            sibling = keys.intern(EvidenceKeyKind::Instance { origin, subgoals: vec![sibling] });
        }

        let root = keys.intern(EvidenceKeyKind::Instance { origin, subgoals: vec![deep, sibling] });

        assert_eq!(keys.dependency_order(root), MAX_INLINE_EVIDENCE_DEPTH + 1);
        assert!(keys.is_cut_point(root));
    }

    #[test]
    fn invalid_evidence_preserves_structural_depth() {
        const DEPTH: usize = 10_000;

        let mut evidences = Evidences::default();
        let mut subgoal = evidences.fresh_variable();
        let trivial = evidences.allocate(Evidence::Trivial);
        evidences.solve(subgoal, trivial);

        let origin = InstanceCandidateOrigin::Instance(
            files::FileId::new(0),
            indexing::InstanceId::new(NonZeroU32::MIN),
        );
        let mut root = None;
        for _ in 0..DEPTH {
            let invalid = evidences.fresh_variable();
            evidences.mark_error(invalid);
            let evidence =
                evidences.allocate(Evidence::Instance { origin, subgoals: vec![invalid, subgoal] });
            subgoal = evidences.fresh_variable();
            evidences.solve(subgoal, evidence);
            root = Some(evidence);
        }

        let mut keys = EvidenceKeys::default();
        let root = keys.key(&evidences, root.expect("test evidence chain is empty"));

        assert_eq!(keys.dependency_order(root), DEPTH);
        assert_eq!(keys.evidence.len(), DEPTH + 1);
    }

    #[test]
    fn opaque_evidence_keys_are_closed_and_identity_tied() {
        let mut evidences = Evidences::default();
        let trivial = evidences.allocate(Evidence::Trivial);
        let synthesized = Evidence::Synthesized(SynthesizedEvidence::Reflectable(
            ReflectableEvidence::Integer(42),
        ));
        let first_synthesized_id = evidences.allocate(Evidence::clone(&synthesized));
        let second_synthesized_id = evidences.allocate(synthesized);

        let mut keys = EvidenceKeys::default();
        let trivial = keys.key(&evidences, trivial);
        let first_synthesized = keys.key(&evidences, first_synthesized_id);
        let repeated_synthesized = keys.key(&evidences, first_synthesized_id);
        let second_synthesized = keys.key(&evidences, second_synthesized_id);

        assert!(keys.is_closed(trivial));
        assert!(keys.is_closed(first_synthesized));
        assert!(first_synthesized == repeated_synthesized);
        assert!(first_synthesized != second_synthesized);
    }

    /// Builds an instance whose initializer depends on a chain of `length` generated values; the
    /// last value depends on itself when `recursive_tail` is set.
    fn instance_chain(length: u32, recursive_tail: bool) -> (Storage, Vec<Declaration>) {
        let file_id = files::FileId::new(0);
        let generated = |index| Global {
            id: GlobalId::Generated(file_id, crate::tree::GeneratedGlobalId(index)),
            item_name: SmolStr::new("value"),
        };
        let instance =
            InstanceIdentity::Declared(file_id, indexing::InstanceId::new(NonZeroU32::MIN));
        let mut storage = Storage::default();
        let mut declarations = Vec::new();
        for index in 0..=length {
            let global = if index == 0 {
                Global { id: GlobalId::Instance(instance), item_name: SmolStr::new("instance") }
            } else {
                generated(index)
            };
            let kind = if index < length {
                ExpressionKind::Global { global: generated(index + 1) }
            } else if recursive_tail {
                ExpressionKind::Global { global: generated(index) }
            } else {
                ExpressionKind::TrivialEvidence
            };
            let expression = storage.allocate_expression(Expression { kind, origin: None });
            declarations.push(Declaration {
                global,
                exported: false,
                recursive_group: None,
                kind: DeclarationKind::Value(expression),
                origin: None,
            });
        }
        (storage, declarations)
    }

    #[test]
    fn unsafe_instance_keeps_dependencies_from_a_shared_initializer() {
        let (storage, mut declarations) = instance_chain(1, true);
        let DeclarationKind::Value(shared) = declarations[1].kind else { unreachable!() };
        declarations[0].kind = DeclarationKind::Value(shared);
        declarations.swap(0, 1);
        assert_eq!(unsafe_local_instances(&storage, &declarations).len(), 1);
    }

    #[test]
    fn unsafe_instances_through_long_chains_do_not_use_the_call_stack() {
        let thread = std::thread::Builder::new().stack_size(64 * 1024).spawn(|| {
            let (storage, declarations) = instance_chain(10_000, true);
            let unsafe_instances = unsafe_local_instances(&storage, &declarations);
            assert_eq!(unsafe_instances.len(), 1);

            let (storage, declarations) = instance_chain(10_000, false);
            assert!(unsafe_local_instances(&storage, &declarations).is_empty());
        });
        let thread = thread.expect("failed to spawn small-stack thread");
        thread.join().expect("test panicked on small-stack thread");
    }
}
