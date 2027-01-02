use std::sync::Arc;

use building_types::QueryResult;
use checking::evidence::{
    Evidence, EvidenceBinderId, EvidenceId, EvidenceState, EvidenceVarId, InstanceCandidateOrigin,
};
use functional::initializers::cyclic_initializers;
use functional::optimize::{ExpressionReachability, reachable_expressions};
use functional::tree::{
    Binding, Declaration, DeclarationKind, ExpressionId, ExpressionKind, Field, FieldIdentity,
    Global, GlobalId, InstanceIdentity, Parameter, RecordField, ReflectableEvidence,
    ReflectableOrdering, Representation, Storage, SynthesizedEvidence,
};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::{SmolStr, format_smolstr};

use crate::{BindingSource, Context, ConversionResult, UnsupportedState, lowercase_initial};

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
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ClosedEvidenceKey {
    Dictionary(EvidenceKey),
    Member { member: (files::FileId, indexing::TermItemId), evidence: EvidenceKey },
}

#[derive(Default)]
struct EvidenceOccurrences {
    expressions: Vec<ExpressionId>,
    constraint_name: Option<SmolStr>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct EvidenceKey(u32);

#[derive(Clone, PartialEq, Eq, Hash)]
enum EvidenceKeyKind {
    Given(EvidenceBinderId),
    Instance { origin: InstanceCandidateOrigin, subgoals: Vec<EvidenceKey> },
    Superclass { parent: EvidenceKey, superclass: checking::evidence::SuperclassId },
    ServiceBundle { members: Vec<EvidenceKey> },
    ServiceMember { parent: EvidenceKey, index: usize },
    Opaque(EvidenceId),
    InvalidEvidence(EvidenceId),
    InvalidVariable(EvidenceVarId),
}

struct EvidenceKeyData {
    kind: EvidenceKeyKind,
    closed: bool,
    dependency_order: usize,
    inline_height: usize,
}

#[derive(Default)]
pub(super) struct EvidenceKeys {
    keys: Vec<EvidenceKeyData>,
    interned: FxHashMap<EvidenceKeyKind, EvidenceKey>,
    evidence: FxHashMap<EvidenceId, EvidenceKey>,
}

enum EvidenceKeyStep {
    Enter(EvidenceId),
    InvalidVariable(EvidenceVarId),
    Finish(EvidenceId),
}

impl EvidenceKeys {
    fn key(&mut self, evidences: &checking::evidence::Evidences, root: EvidenceId) -> EvidenceKey {
        if let Some(&key) = self.evidence.get(&root) {
            return key;
        }

        let mut steps = vec![EvidenceKeyStep::Enter(root)];
        let mut results = Vec::new();
        let mut visiting = FxHashSet::default();
        let variable_step = |&variable: &EvidenceVarId| match evidences[variable] {
            EvidenceState::Solved(evidence) => EvidenceKeyStep::Enter(evidence),
            EvidenceState::Unsolved | EvidenceState::Error => {
                EvidenceKeyStep::InvalidVariable(variable)
            }
        };

        while let Some(step) = steps.pop() {
            match step {
                EvidenceKeyStep::Enter(evidence) => {
                    if let Some(&key) = self.evidence.get(&evidence) {
                        results.push(key);
                        continue;
                    }
                    if !visiting.insert(evidence) {
                        results.push(self.intern(EvidenceKeyKind::InvalidEvidence(evidence)));
                        continue;
                    }

                    steps.push(EvidenceKeyStep::Finish(evidence));
                    match &evidences[evidence] {
                        Evidence::Variable(variable) => steps.push(variable_step(variable)),
                        Evidence::Instance { subgoals, .. }
                        | Evidence::ServiceBundle { members: subgoals } => {
                            steps.extend(subgoals.iter().rev().map(variable_step));
                        }
                        Evidence::Superclass { parent, .. }
                        | Evidence::ServiceMember { parent, .. } => {
                            steps.push(EvidenceKeyStep::Enter(*parent));
                        }
                        Evidence::Given(_) | Evidence::Trivial | Evidence::Synthesized(_) => (),
                    }
                }
                EvidenceKeyStep::InvalidVariable(variable) => {
                    results.push(self.intern(EvidenceKeyKind::InvalidVariable(variable)));
                }
                EvidenceKeyStep::Finish(evidence) => {
                    let key = match &evidences[evidence] {
                        Evidence::Variable(_) => {
                            results.pop().expect("invariant violated: missing child evidence key")
                        }
                        Evidence::Given(binder) => self.intern(EvidenceKeyKind::Given(*binder)),
                        Evidence::Instance { origin, subgoals } => {
                            let origin = *origin;
                            let subgoals = results.split_off(results.len() - subgoals.len());
                            self.intern(EvidenceKeyKind::Instance { origin, subgoals })
                        }
                        Evidence::ServiceBundle { members } => {
                            let members = results.split_off(results.len() - members.len());
                            self.intern(EvidenceKeyKind::ServiceBundle { members })
                        }
                        Evidence::Superclass { superclass, .. } => {
                            let parent = results
                                .pop()
                                .expect("invariant violated: missing parent evidence key");
                            let superclass = *superclass;
                            self.intern(EvidenceKeyKind::Superclass { parent, superclass })
                        }
                        Evidence::ServiceMember { index, .. } => {
                            let parent = results
                                .pop()
                                .expect("invariant violated: missing parent evidence key");
                            self.intern(EvidenceKeyKind::ServiceMember { parent, index: *index })
                        }
                        Evidence::Trivial | Evidence::Synthesized(_) => {
                            self.intern(EvidenceKeyKind::Opaque(evidence))
                        }
                    };
                    self.evidence.insert(evidence, key);
                    visiting.remove(&evidence);
                    results.push(key);
                }
            }
        }

        self.evidence[&root]
    }

    fn intern(&mut self, kind: EvidenceKeyKind) -> EvidenceKey {
        if let Some(&key) = self.interned.get(&kind) {
            return key;
        }

        let (closed, dependency_order, inline_height) = match &kind {
            EvidenceKeyKind::Given(_) => (false, 0, 0),
            EvidenceKeyKind::Opaque(_) => (true, 0, 0),
            EvidenceKeyKind::InvalidEvidence(_) | EvidenceKeyKind::InvalidVariable(_) => {
                (false, 0, 0)
            }
            EvidenceKeyKind::Instance { subgoals, .. }
            | EvidenceKeyKind::ServiceBundle { members: subgoals } => {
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
            EvidenceKeyKind::Superclass { parent, .. }
            | EvidenceKeyKind::ServiceMember { parent, .. } => {
                let parent = self.data(*parent);
                let dependency_order = parent.dependency_order.saturating_add(1);
                let inline_height =
                    parent.inline_height.saturating_add(1) % MAX_INLINE_EVIDENCE_DEPTH;
                (parent.closed, dependency_order, inline_height)
            }
        };
        let key = EvidenceKey(self.keys.len() as u32);
        self.keys.push(EvidenceKeyData {
            kind: EvidenceKeyKind::clone(&kind),
            closed,
            dependency_order,
            inline_height,
        });
        self.interned.insert(kind, key);
        key
    }

    fn data(&self, key: EvidenceKey) -> &EvidenceKeyData {
        &self.keys[key.0 as usize]
    }

    fn kind(&self, key: EvidenceKey) -> &EvidenceKeyKind {
        &self.data(key).kind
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
        unsafe_instances: &FxHashSet<InstanceIdentity>,
    ) -> bool {
        let evidence = match self {
            ClosedEvidenceKey::Dictionary(evidence)
            | ClosedEvidenceKey::Member { evidence, .. } => evidence,
        };
        evidence_contains_unsafe_instance(keys, *evidence, unsafe_instances)
    }
}

impl EvidenceHoisting {
    fn record(
        &mut self,
        key: ClosedEvidenceKey,
        expression: ExpressionId,
        constraint_name: Option<SmolStr>,
    ) {
        let occurrences = self.occurrences.entry(key).or_default();
        occurrences.expressions.push(expression);

        if occurrences.constraint_name.is_none() {
            occurrences.constraint_name = constraint_name;
        }
    }
}

#[derive(Clone)]
enum EvidenceConstruction {
    Inline { expression: ExpressionId, name: SmolStr },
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
    Inline { expression: ExpressionId, name: SmolStr, order: usize },
    Shared(Parameter),
}

struct OccurrenceBinding {
    order: usize,
    binding: Binding,
}

enum EvidenceConversionStep {
    Variable { variable: EvidenceVarId, constraint: Option<checking::TypeId> },
    Evidence { evidence: EvidenceId, constraint: Option<checking::TypeId> },
    FinishVariable(EvidenceVarId),
    Finish { evidence: EvidenceKey, construction: Dictionary, constraint: Option<checking::TypeId> },
}

enum Dictionary {
    Instance { function: ExpressionId, name: SmolStr, arguments: usize },
    Bundle(usize),
    Projection(Field),
}

fn service_label(index: usize) -> SmolStr {
    format_smolstr!("service{index}")
}

pub(super) fn evidence_variable(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    variable: EvidenceVarId,
    constraint: checking::TypeId,
) -> ConversionResult<ExpressionId> {
    let mut steps =
        vec![EvidenceConversionStep::Variable { variable, constraint: Some(constraint) }];
    let mut expressions = Vec::new();
    let mut lowering = FxHashSet::default();
    let mut occurrence = EvidenceOccurrence::default();
    let checked = context.checked;
    let variable_step =
        |&variable: &EvidenceVarId| EvidenceConversionStep::Variable { variable, constraint: None };
    let parent_step = |evidence| EvidenceConversionStep::Evidence { evidence, constraint: None };

    while let Some(step) = steps.pop() {
        match step {
            EvidenceConversionStep::Variable { variable, constraint } => {
                if !lowering.insert(variable) {
                    return Err(context.unsupported(UnsupportedState::CyclicEvidence(variable)));
                }
                match checked.evidence[variable] {
                    EvidenceState::Unsolved => {
                        return Err(
                            context.unsupported(UnsupportedState::UnsolvedEvidence(variable))
                        );
                    }
                    EvidenceState::Solved(evidence) => {
                        steps.push(EvidenceConversionStep::FinishVariable(variable));
                        steps.push(EvidenceConversionStep::Evidence { evidence, constraint });
                    }
                    EvidenceState::Error => {
                        return Err(context.unsupported(UnsupportedState::EvidenceError(variable)));
                    }
                }
            }
            EvidenceConversionStep::Evidence { evidence, constraint } => {
                let proof = &checked.evidence[evidence];
                match proof {
                    Evidence::Variable(variable) => {
                        steps.push(EvidenceConversionStep::Variable {
                            variable: *variable,
                            constraint,
                        });
                        continue;
                    }
                    Evidence::Given(binder) => {
                        let parameter = context.evidence_parameter(*binder)?;
                        expressions
                            .push(context.builder.expression(ExpressionKind::Local { parameter }));
                        continue;
                    }
                    Evidence::Trivial => {
                        expressions
                            .push(context.builder.expression(ExpressionKind::TrivialEvidence));
                        continue;
                    }
                    Evidence::Synthesized(evidence) => {
                        expressions.push(synthesized_evidence(context, evidence)?);
                        continue;
                    }
                    Evidence::Instance { .. }
                    | Evidence::ServiceBundle { .. }
                    | Evidence::ServiceMember { .. }
                    | Evidence::Superclass { .. } => (),
                }

                let evidence = context.evidence_key(evidence);
                if let Some(expression) = context.shared_evidence(&mut occurrence, evidence)? {
                    expressions.push(expression);
                    continue;
                }

                let finish = |construction| EvidenceConversionStep::Finish {
                    evidence,
                    construction,
                    constraint,
                };
                match proof {
                    Evidence::Instance { origin, subgoals } => {
                        let global = context.instance_global(*origin)?;
                        let name = format_smolstr!("{}Dict", global.item_name);
                        let function =
                            context.builder.expression(ExpressionKind::Global { global });
                        if subgoals.is_empty() {
                            expressions.push(function);
                            continue;
                        }
                        let arguments = subgoals.len();
                        steps.push(finish(Dictionary::Instance { function, name, arguments }));
                        steps.extend(subgoals.iter().rev().map(variable_step));
                    }
                    Evidence::ServiceBundle { members } => {
                        steps.push(finish(Dictionary::Bundle(members.len())));
                        steps.extend(members.iter().rev().map(variable_step));
                    }
                    Evidence::ServiceMember { parent, index } => {
                        let field = context.builder.label_field(service_label(*index));
                        steps.push(finish(Dictionary::Projection(field)));
                        steps.push(parent_step(*parent));
                    }
                    Evidence::Superclass { parent, superclass } => {
                        let field = context.superclass_field(*superclass)?;
                        steps.push(finish(Dictionary::Projection(field)));
                        steps.push(parent_step(*parent));
                    }
                    _ => unreachable!("invariant violated: leaf evidence already converted"),
                }
            }
            EvidenceConversionStep::FinishVariable(variable) => {
                lowering.remove(&variable);
            }
            EvidenceConversionStep::Finish { evidence, construction, constraint } => {
                let (expression, name) = match construction {
                    Dictionary::Instance { function, name, arguments } => {
                        let first = expressions.len() - arguments;
                        let application =
                            context.synthetic_application(function, expressions.drain(first..))?;
                        (application, name)
                    }
                    Dictionary::Bundle(count) => {
                        let first = expressions.len() - count;
                        let fields =
                            expressions.drain(first..).enumerate().map(|(index, expression)| {
                                let field = context.builder.label_field(service_label(index));
                                RecordField { field, expression }
                            });
                        let fields = fields.collect();
                        let record = context.builder.expression(ExpressionKind::Record { fields });
                        (record, SmolStr::new("serviceBundleDict"))
                    }
                    Dictionary::Projection(field) => {
                        let record =
                            expressions.pop().expect("invariant violated: missing dictionary");
                        let name = format_smolstr!("{}Dict", field.name);
                        let superclass = matches!(field.identity, FieldIdentity::Superclass(_));
                        let projection =
                            context.builder.expression(ExpressionKind::Project { record, field });
                        let member = if superclass {
                            context.builder.expression(ExpressionKind::Application {
                                function: projection,
                                arguments: Arc::from([]),
                                synthetic: true,
                            })
                        } else {
                            projection
                        };
                        (member, name)
                    }
                };
                let expression = context.record_evidence(
                    &mut occurrence,
                    evidence,
                    expression,
                    name,
                    constraint,
                )?;
                expressions.push(expression);
            }
        }
    }

    let expression =
        expressions.pop().expect("invariant violated: evidence conversion produced no expression");
    debug_assert!(expressions.is_empty());
    Ok(bind_evidence_occurrence(context, occurrence, expression))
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
    context.builder.expression(ExpressionKind::Let {
        recursive: false,
        bindings: bindings.collect(),
        body,
    })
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
            let parameter =
                context.builder.fresh_parameter("environment".into(), Representation::Heap)?;
            let record =
                context.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
            let field = context.builder.label_field(role.clone());
            let getter = context.builder.expression(ExpressionKind::Project { record, field });
            let getter = context.builder.parameter_abstraction([parameter], getter);
            let field = context.member_field(context.functional_core.iris_effect.get_service)?;
            let fields = Arc::from([RecordField { field, expression: getter }]);
            return Ok(context.builder.expression(ExpressionKind::Record { fields }));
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
    Ok(context.builder.expression(ExpressionKind::SynthesizedEvidence { evidence }))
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
        self.finish_evidence_scope(result)
    }

    pub(super) fn finish_evidence_scope(
        &mut self,
        result: ConversionResult<ExpressionId>,
    ) -> ConversionResult<ExpressionId> {
        let scope = self
            .evidence_scopes
            .pop()
            .expect("invariant violated: evidence scope disappeared during conversion");
        let body = result?;
        if scope.bindings.is_empty() {
            return Ok(body);
        }
        let bindings = order_evidence_bindings(&self.evidence_keys, scope.bindings);
        Ok(self.builder.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body,
        }))
    }

    pub(super) fn hoist_closed_evidence(
        &mut self,
        declarations: &mut Vec<Declaration>,
    ) -> ConversionResult<FxHashMap<GlobalId, ExpressionId>> {
        let mut dictionaries = FxHashMap::default();
        let occurrences = std::mem::take(&mut self.evidence_hoisting.occurrences);
        if occurrences.is_empty() {
            return Ok(dictionaries);
        }

        let roots = declarations.iter().filter_map(|declaration| match declaration.kind {
            DeclarationKind::Value(expression) => Some(expression),
            DeclarationKind::Constructor { .. } | DeclarationKind::Foreign { .. } => None,
        });
        let reachable = reachable_expressions(&self.builder.storage, roots);
        let unsafe_instances = unsafe_local_instances(&self.builder.storage, declarations);

        let mut candidates = Vec::new();
        for (key, mut occurrences) in occurrences {
            let mut seen = FxHashSet::default();
            occurrences
                .expressions
                .retain(|expression| reachable.contains(expression) && seen.insert(*expression));

            // Evidence construction is shareable by compiler contract, but forcing
            // a local recursive initializer during module initialization is not.
            if occurrences.expressions.is_empty()
                || key.contains_unsafe_instance(&self.evidence_keys, &unsafe_instances)
            {
                continue;
            }

            candidates.push((key, occurrences));
        }

        candidates.sort_by_key(|(key, occurrences)| {
            (key.dependency_order(&self.evidence_keys), occurrences.expressions.first().copied())
        });

        for (key, occurrences) in candidates {
            let Some((&first, remaining)) = occurrences.expressions.split_first() else {
                continue;
            };

            if let ClosedEvidenceKey::Member { member, .. } = key
                && let Some(worker) = self.local_worker(declarations, first, member)?
            {
                for selection in occurrences.expressions {
                    let kind = ExpressionKind::Global { global: Global::clone(&worker) };
                    self.builder.storage.replace_expression_kind(selection, kind);
                }
                continue;
            }

            if remaining.is_empty() {
                continue;
            }

            let name = match occurrences.constraint_name {
                Some(name) => name,
                None => self.closed_evidence_name(&key)?,
            };
            let global = self.builder.fresh_generated_global(name)?;
            let replacement = ExpressionKind::Global { global: Global::clone(&global) };
            let initializer = self
                .builder
                .storage
                .relocate_expression(first, ExpressionKind::clone(&replacement));
            let origin = self.builder.storage[initializer].origin;

            if matches!(key, ClosedEvidenceKey::Dictionary(_)) {
                dictionaries.insert(global.id, initializer);
            }

            for &expression in remaining {
                self.builder
                    .storage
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

        Ok(dictionaries)
    }

    fn local_worker(
        &mut self,
        declarations: &mut Vec<Declaration>,
        selection: ExpressionId,
        (member_file, member_id): (files::FileId, indexing::TermItemId),
    ) -> ConversionResult<Option<Global>> {
        let ExpressionKind::Application { arguments, .. } = &self.builder.storage[selection].kind
        else {
            return Ok(None);
        };
        let [argument] = arguments.as_ref() else {
            return Ok(None);
        };

        let ExpressionKind::Global { global } = &self.builder.storage[*argument].kind else {
            return Ok(None);
        };
        let GlobalId::Instance(InstanceIdentity::Declared(file, _)) = global.id else {
            return Ok(None);
        };
        if file != self.file_id {
            return Ok(None);
        }

        let Some(instance) =
            declarations.iter().find(|declaration| declaration.global.id == global.id)
        else {
            return Ok(None);
        };
        let DeclarationKind::Value(root) = instance.kind else {
            return Ok(None);
        };
        let ExpressionKind::Record { fields } = &self.builder.storage[root].kind else {
            return Ok(None);
        };

        let identity = FieldIdentity::Member(member_file, member_id);
        let Some(field) = fields.iter().find(|field| field.field.identity == identity) else {
            return Ok(None);
        };

        let id = field.expression;
        let mut result = id;
        while let ExpressionKind::Abstraction { body, .. } = self.builder.storage[result].kind {
            result = body;
        }

        if result == id
            || !matches!(
                self.builder.storage[result].kind,
                ExpressionKind::Let { recursive: true, .. }
            )
        {
            return Ok(None);
        }

        let name = format_smolstr!("{}_{}", global.item_name, field.field.name);
        let worker = self.builder.fresh_generated_global(name)?;
        let reference = ExpressionKind::Global { global: Global::clone(&worker) };
        let function = self.builder.storage.relocate_expression(id, reference);

        declarations.push(Declaration {
            global: Global::clone(&worker),
            exported: false,
            recursive_group: None,
            kind: DeclarationKind::Value(function),
            origin: self.builder.storage[function].origin,
        });

        Ok(Some(worker))
    }

    pub(super) fn record_closed_member_selection(
        &mut self,
        function: ExpressionId,
        evidence_variable: EvidenceVarId,
        constraint: checking::TypeId,
        selection: ExpressionId,
    ) -> ConversionResult<ExpressionId> {
        let ExpressionKind::Global { global } = &self.builder.storage[function].kind else {
            return Ok(selection);
        };
        let global = Global::clone(global);

        let GlobalId::Term(file_id, term_id) = global.id else {
            return Ok(selection);
        };
        let indexed = self.indexed_module(file_id)?;
        let indexing::IndexedTermItemKind::ClassMember { .. } = indexed.items[term_id].kind else {
            return Ok(selection);
        };

        let EvidenceState::Solved(evidence_id) = self.checked.evidence[evidence_variable] else {
            return Ok(selection);
        };
        let evidence = self.evidence_key(evidence_id);
        if !self.evidence_keys.is_closed(evidence)
            || !self.evidence_keys.is_self_contained(evidence)
        {
            return Ok(selection);
        }

        let dictionary_name = self.evidence_parameter_name(constraint)?;
        let member_name = uppercase_initial(&global.item_name);
        let name = format_smolstr!("{dictionary_name}{member_name}");

        let key = ClosedEvidenceKey::Member { member: (file_id, term_id), evidence };
        self.evidence_hoisting.record(key, selection, Some(name));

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
                EvidenceConstruction::Inline { expression, name } => {
                    // The first occurrence stays inline until repetition justifies a binding.
                    // Replacing its arena node with a local updates that occurrence without a
                    // separate tree pass.
                    let parameter = self.builder.fresh_parameter(name, Representation::Heap)?;
                    let local = ExpressionKind::Local { parameter: Parameter::clone(&parameter) };
                    let construction = self.builder.storage.relocate_expression(expression, local);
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
                OccurrenceConstruction::Inline { expression, name, order } => {
                    let parameter = self.builder.fresh_parameter(name, Representation::Heap)?;
                    let local = ExpressionKind::Local { parameter: Parameter::clone(&parameter) };
                    let construction = self.builder.storage.relocate_expression(expression, local);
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
        Ok(Some(self.builder.expression(ExpressionKind::Local { parameter })))
    }

    fn record_evidence(
        &mut self,
        occurrence: &mut EvidenceOccurrence,
        evidence: EvidenceKey,
        construction: ExpressionId,
        name: SmolStr,
        constraint: Option<checking::TypeId>,
    ) -> ConversionResult<ExpressionId> {
        if self.evidence_keys.is_self_contained(evidence) {
            if self.evidence_keys.is_closed(evidence) {
                let name = constraint
                    .map(|constraint| self.evidence_parameter_name(constraint))
                    .transpose()?;
                let key = ClosedEvidenceKey::Dictionary(evidence);
                self.evidence_hoisting.record(key, construction, name);
                return Ok(construction);
            }
            let Some(scope) = self.evidence_scopes.last_mut() else { return Ok(construction) };
            scope
                .constructions
                .insert(evidence, EvidenceConstruction::Inline { expression: construction, name });
            return Ok(construction);
        }

        let order = occurrence.next_order;
        occurrence.next_order += 1;
        if self.evidence_keys.is_cut_point(evidence) {
            let parameter = self.builder.fresh_parameter(name, Representation::Heap)?;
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
            return Ok(self.builder.expression(ExpressionKind::Local { parameter }));
        }
        occurrence.constructions.insert(
            evidence,
            OccurrenceConstruction::Inline { expression: construction, name, order },
        );
        Ok(construction)
    }

    fn evidence_key(&mut self, evidence: EvidenceId) -> EvidenceKey {
        self.evidence_keys.key(&self.checked.evidence, evidence)
    }

    fn evidence_dictionary_name(&self, evidence: EvidenceKey) -> ConversionResult<SmolStr> {
        let base = self.evidence_name_base(evidence)?;
        Ok(format_smolstr!("{base}Dict"))
    }

    fn closed_evidence_name(&self, evidence: &ClosedEvidenceKey) -> ConversionResult<SmolStr> {
        match evidence {
            ClosedEvidenceKey::Dictionary(evidence) => self.evidence_dictionary_name(*evidence),
            ClosedEvidenceKey::Member { member: (file_id, term_id), evidence } => {
                let dictionary_name = self.evidence_dictionary_name(*evidence)?;
                let indexed = self.indexed_module(*file_id)?;
                let member_name = indexed.items[*term_id]
                    .name
                    .as_ref()
                    .map_or_else(|| String::from("Member"), |name| uppercase_initial(name));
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
            EvidenceKeyKind::ServiceBundle { .. } => String::from("serviceBundle"),
            EvidenceKeyKind::ServiceMember { index, .. } => format!("service{index}"),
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
            let name = context.evidence_parameter_name(constraint)?;
            Ok((name, Representation::Heap))
        })
    }

    fn evidence_parameter_name(&self, constraint: checking::TypeId) -> QueryResult<SmolStr> {
        let mut current = constraint;
        let mut arguments = Vec::new();
        loop {
            match *self.queries.lookup_type(current) {
                checking::Type::Application(function, argument) => {
                    arguments.push(argument);
                    current = function;
                }
                checking::Type::KindApplication(function, _) => current = function,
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
                    return Ok(SmolStr::new(name));
                }
                _ => return Ok(SmolStr::new("dictionary")),
            }
        }
    }

    fn append_evidence_type_name(
        &self,
        name: &mut String,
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
            checking::Type::KindApplication(function, _) => {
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
            checking::Type::Services(_) => {
                append_evidence_name_fragment(name, "Services", fragments)
            }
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

fn append_evidence_name_fragment(name: &mut String, fragment: &str, fragments: &mut usize) {
    if *fragments >= MAX_EVIDENCE_NAME_FRAGMENTS {
        return;
    }
    let mut characters = fragment.chars();
    let Some(first) = characters.next() else { return };
    name.extend(first.to_uppercase());
    name.push_str(characters.as_str());
    *fragments += 1;
}

fn instance_identity(origin: InstanceCandidateOrigin) -> InstanceIdentity {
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
    unsafe_instances: &FxHashSet<InstanceIdentity>,
) -> bool {
    match keys.kind(evidence) {
        EvidenceKeyKind::Given(_)
        | EvidenceKeyKind::Opaque(_)
        | EvidenceKeyKind::InvalidEvidence(_)
        | EvidenceKeyKind::InvalidVariable(_) => false,
        EvidenceKeyKind::Instance { origin, subgoals } => {
            unsafe_instances.contains(&instance_identity(*origin))
                || subgoals.iter().any(|subgoal| {
                    evidence_contains_unsafe_instance(keys, *subgoal, unsafe_instances)
                })
        }
        EvidenceKeyKind::ServiceBundle { members } => members
            .iter()
            .any(|member| evidence_contains_unsafe_instance(keys, *member, unsafe_instances)),
        EvidenceKeyKind::Superclass { parent, .. }
        | EvidenceKeyKind::ServiceMember { parent, .. } => {
            evidence_contains_unsafe_instance(keys, *parent, unsafe_instances)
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
        DeclarationKind::Constructor { .. } | DeclarationKind::Foreign { .. } => None,
    });
    let values = values.collect_vec();

    let positions = values.iter().enumerate().map(|(position, (global, _, _))| (*global, position));
    let positions = positions.collect::<FxHashMap<_, _>>();

    let mut dependencies = vec![Vec::new(); values.len()];
    let mut reachability = ExpressionReachability::default();
    for (position, (_, _, expression)) in values.iter().enumerate() {
        reachability.visit(storage, [*expression], |kind| {
            if let ExpressionKind::Constructor { global } | ExpressionKind::Global { global } = kind
                && let Some(&dependency) = positions.get(&global.id)
            {
                dependencies[position].push(dependency);
            }
        });
        dependencies[position].sort_unstable();
        dependencies[position].dedup();
    }

    // A hazard is a recursive initializer; an instance is unsafe when it can reach one.
    let cyclic = cyclic_initializers(&dependencies);
    let hazards = values
        .iter()
        .zip(cyclic)
        .map(|((_, recursive_group, _), cyclic)| recursive_group.is_some() || cyclic);
    let mut reaches_hazard = hazards.collect_vec();
    let mut pending = reaches_hazard.iter().positions(|&hazard| hazard).collect_vec();
    if pending.is_empty() {
        return FxHashSet::default();
    }

    let mut dependents = vec![Vec::new(); values.len()];
    for (position, position_dependencies) in dependencies.iter().enumerate() {
        for &dependency in position_dependencies {
            dependents[dependency].push(position);
        }
    }
    while let Some(position) = pending.pop() {
        for &dependent in &dependents[position] {
            if !reaches_hazard[dependent] {
                reaches_hazard[dependent] = true;
                pending.push(dependent);
            }
        }
    }

    let unsafe_instances = values.iter().zip(reaches_hazard).filter_map(
        |((global, _, _), reaches_hazard)| match global {
            GlobalId::Instance(identity) if reaches_hazard => Some(*identity),
            GlobalId::Instance(_) | GlobalId::Term(..) | GlobalId::Generated(..) => None,
        },
    );
    unsafe_instances.collect()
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
    use functional::tree::Expression;

    use crate::evidence::*;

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
    fn service_projections_depend_on_the_entire_bundle() {
        let mut evidences = Evidences::default();
        let local = evidences.fresh_variable();
        let given = evidences.allocate(Evidence::Given(EvidenceBinderId(0)));
        evidences.solve(local, given);
        let closed = evidences.fresh_variable();
        let trivial = evidences.allocate(Evidence::Trivial);
        evidences.solve(closed, trivial);
        let parent = evidences.allocate(Evidence::ServiceBundle { members: vec![closed, local] });
        let first = evidences.allocate(Evidence::ServiceMember { parent, index: 0 });
        let second = evidences.allocate(Evidence::ServiceMember { parent, index: 1 });

        let mut keys = EvidenceKeys::default();
        let first = keys.key(&evidences, first);
        let second = keys.key(&evidences, second);
        assert!(first != second);
        assert!(!keys.is_closed(first));
        assert_eq!(keys.dependency_order(first), 2);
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
            id: GlobalId::Generated(file_id, functional::tree::GeneratedGlobalId(index)),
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
