use functional::optimize::{EffectPosition, ExpressionReachability, for_each_expression_child};
use functional::tree::{
    BinaryOperator, DeclarationKind, ExpressionId, ExpressionKind, Field, FieldIdentity, GlobalId,
    Guard, GuardedAlternative, Literal, PatternKind, PrimitiveType, Representation, Storage,
};
use rustc_hash::FxHashSet;

use crate::inline::call;
use crate::nbe::quote::{COST_LIMIT, Cost, QUOTE_LIMIT, case_cost, cost};
use crate::nbe::{
    Candidate, Environment, Evaluator, Lambda, LocalBinding, Observations, PendingExpression,
    Progress, Strategy, Value, ValueId, file,
};

const WORKER_LIMIT: usize = 60;

enum Worker {
    Method,
    Ordering { argument: ExpressionId, dictionary: GlobalId, operand: PrimitiveType, limit: usize },
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn select(&mut self, entry: &PendingExpression, first: bool) {
        self.attempt(entry, first);
        if self.candidate.normal.is_none() && self.candidate.observed.expanded_match {
            self.values.clear();
            self.expand_matches = false;
            self.propagate_facts = false;
            self.attempt(entry, first);
        }

        if first && self.candidate.observed.forced {
            let previous = std::mem::take(&mut self.candidate);
            let expand = self.expand_matches;
            self.strategy = Strategy::Worker;
            self.expand_matches = true;
            self.propagate_facts = true;
            self.attempt(entry, first);
            if self.candidate.normal.is_none() || !self.candidate.observed.merged_worker {
                self.candidate = previous;
                self.expand_matches = expand;
            }
        }

        if self.candidate.observed.builder_seen {
            let previous = std::mem::take(&mut self.candidate);
            self.strategy = Strategy::Builder;
            self.propagate_facts = true;
            self.attempt(entry, first);
            if self.candidate.normal.is_none() || !self.candidate.progress.built_record {
                self.candidate = previous;
            }
        }
    }

    fn attempt(&mut self, entry: &PendingExpression, first: bool) {
        debug_assert_eq!(self.depth, 0);
        debug_assert!(self.call_origin.is_none());
        debug_assert!(self.scratch.active.is_empty());
        self.scratch.shared.clear();
        self.scratch.uses.clear();
        self.scratch.aggregates.clear();
        self.level = 0;
        self.scratch.fuel.set(4096);
        self.ordering = None;
        self.reify_method = false;
        self.candidate = Candidate { next: self.context.next_local, ..Candidate::default() };
        self.candidate.normal = self.normal_form(entry, first);

        if self.candidate.normal.is_none()
            && self.propagate_facts
            && self.strategy != Strategy::Builder
            && (self.candidate.observed.folded_projection || self.candidate.progress.split_fields)
        {
            self.propagate_facts = false;
            self.attempt(entry, first);
        }
    }

    fn normal_form(&mut self, entry: &PendingExpression, first: bool) -> Option<ValueId> {
        let PendingExpression { id, generated, position, .. } = *entry;
        let storage = &self.context.storage;
        if let ExpressionKind::Guarded { alternatives } = &storage[id].kind {
            return self.select_guard(alternatives);
        }

        let value = self.evaluate(&Environment::default(), id)?;
        if self.candidate.progress.reductions == 0 {
            return None;
        }

        if let Some(method) = generated {
            if let Value::Project {
                field: Field { identity: FieldIdentity::Member(..), .. }, ..
            } = &self.values[value]
            {
                return None;
            }

            match self.imported_worker(id, method, value) {
                Some(Worker::Method) => {
                    self.reify_method = true;
                    self.scratch.shared.remove(&value);
                    return self.quote_within(value, WORKER_LIMIT);
                }
                Some(Worker::Ordering { argument, dictionary, operand, limit }) => {
                    self.ordering = Some((dictionary, operand));
                    let body = self.quote_within(value, limit)?;
                    let binding = LocalBinding {
                        parameter: self.fresh("ordering".into(), Representation::Heap)?,
                        value: self.values.alloc(Value::Original { expression: argument }),
                        origin: storage[argument].origin,
                    };
                    return Some(self.values.alloc(Value::Let { binding, body }));
                }
                None => (),
            }
        }

        let preferred = self.candidate.progress.preferred;
        let mut score = Cost::default();
        let normal = self.quote(value, &mut score, 0)?;

        if self.candidate.progress.built_record
            || self.candidate.progress.split_fields
            || self.candidate.observed.folded_projection
            || self.strategy == Strategy::Worker
            || score.updates
        {
            self.preserve_initializers(id, &score.globals)?;
        }

        if position == EffectPosition::Executed
            && matches!(&self.values[normal], Value::EffectCall { .. })
        {
            score.structure = score.structure.saturating_sub(2);
        }

        let preferred = preferred
            && !self.candidate.observed.expanded_match
            && matches!(&self.values[normal], Value::Lambda { .. });
        let partial = matches!(&self.values[value], Value::Closure { offset: 1.., .. });
        let requested =
            self.candidate.observed.forced || self.candidate.progress.built_record || preferred;
        let shrink = !first || (partial && !requested);

        self.accepts(id, normal, &score, generated.is_some(), preferred, shrink).then_some(normal)
    }

    fn select_guard(&mut self, alternatives: &[GuardedAlternative]) -> Option<ValueId> {
        let storage = &self.context.storage;
        let mut branches = Vec::new();

        for arm in alternatives.iter().take(32) {
            let [Guard::Boolean(test)] = arm.guards.as_ref() else { return None };
            let known = match &storage[*test].kind {
                ExpressionKind::Global { global } => self.unfold(global, 0),
                ExpressionKind::Literal { .. } => self.evaluate(&Environment::default(), *test),
                _ => None,
            };
            let known = match known.map(|id| &self.values[id]) {
                Some(Value::Literal { literal: Literal::Boolean(known), .. }) => Some(*known),
                _ => None,
            };
            if known == Some(false) {
                continue;
            }

            let body = self.values.alloc(Value::Original { expression: arm.expression });
            if known == Some(true) {
                let result = branches.into_iter().rev().fold(body, |else_, (condition, then)| {
                    self.values.alloc(Value::Branch { condition, then, else_ })
                });
                return Some(result);
            }

            branches.push((self.values.alloc(Value::Original { expression: *test }), body));
        }

        None
    }

    fn imported_worker(
        &mut self,
        root: ExpressionId,
        method: GlobalId,
        value: ValueId,
    ) -> Option<Worker> {
        let Value::Closure { environment, body, kind, .. } = &self.values[value] else {
            return None;
        };
        let module = environment.module.as_ref()?;
        if !matches!(module.storage[*body].kind, ExpressionKind::Let { recursive: true, .. }) {
            return None;
        }

        let storage = &self.context.storage;
        let ExpressionKind::Application { arguments, .. } = &storage[root].kind else {
            return None;
        };
        let &[argument] = arguments.as_ref() else { return None };
        let ExpressionKind::Global { global: dictionary } = &storage[argument].kind else {
            return None;
        };
        if !matches!(dictionary.id, GlobalId::Instance(_)) {
            return None;
        }

        if environment.bindings.is_empty()
            && self.is_dictionary_member(value)
            && self.exclusive_use(root, dictionary.id, Some(method))
        {
            return Some(Worker::Method);
        }

        if *kind != Lambda::Curried {
            return None;
        }

        let uses = self.definitions.closure_uses.get(&method)?;
        let operand = self.ordering_operand(dictionary, 8)?;
        let limit = (uses * 5).min(WORKER_LIMIT);
        Some(Worker::Ordering { argument, dictionary: dictionary.id, operand, limit })
    }

    fn is_dictionary_member(&self, value: ValueId) -> bool {
        self.scratch.shared.keys().any(|&record| {
            self.values[record].dictionary().is_some_and(|fields| {
                fields.len() > 1 && fields.iter().any(|(_, field)| *field == value)
            })
        })
    }

    fn quote_within(&mut self, value: ValueId, limit: usize) -> Option<ValueId> {
        let mut score = Cost::default();
        let normal = self.quote(value, &mut score, 0)?;
        (score.total() <= limit).then_some(normal)
    }

    fn accepts(
        &self,
        id: ExpressionId,
        normal: ValueId,
        score: &Cost,
        generated: bool,
        preferred: bool,
        shrink: bool,
    ) -> bool {
        let Progress { reductions, callbacks, built_record, split_fields, .. } =
            self.candidate.progress;
        let Observations { forced, expanded_match, simplified_match, .. } = self.candidate.observed;
        let storage = &self.context.storage;

        let mut result = &self.values[normal];
        while let Value::Let { body, .. } = result {
            result = &self.values[*body];
        }

        let margin = if let ExpressionKind::Case { alternatives, .. } = &storage[id].kind {
            if !simplified_match {
                return false;
            }
            case_cost(alternatives.len()) - 1
        } else if shrink {
            0
        } else {
            let growth = match result {
                Value::Lambda { body, .. }
                    if generated && matches!(&self.values[*body], Value::Recursive { .. }) =>
                {
                    return score.total() <= WORKER_LIMIT;
                }
                _ if forced => 80,
                _ if built_record => 32,
                Value::Lambda { kind: Lambda::Uncurried, .. }
                    if simplified_match && !expanded_match =>
                {
                    24 + 12 * callbacks.min(4)
                }
                Value::Recursive { .. } => {
                    let savings = 12 * callbacks + 2 * reductions.min(6);
                    (savings + self.removed_function_cost(id).unwrap_or(0)).min(64)
                }
                Value::Binary { right, .. }
                    if reductions >= 16
                        && (self.stable(*right)
                            || (!expanded_match && self.is_short_circuit(*right))) =>
                {
                    60
                }
                _ if expanded_match => return false,
                _ if preferred || split_fields => 6,
                _ => 0,
            };
            growth + 1
        };

        let limit = if self.strategy == Strategy::Worker { QUOTE_LIMIT } else { COST_LIMIT };
        let original = cost(storage, id, limit);
        let extra_text = score.text.saturating_sub(original.text);
        score.structure + extra_text < original.structure + margin
    }

    fn is_short_circuit(&self, value: ValueId) -> bool {
        matches!(
            &self.values[value],
            Value::Binary { operator: BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr, .. }
        )
    }

    fn preserve_initializers(&self, id: ExpressionId, globals: &[GlobalId]) -> Option<()> {
        let mut seen = FxHashSet::default();
        let mut expressions = ExpressionReachability::default();
        let mut visit = |storage: &Storage, root, pending: &mut Vec<_>| {
            expressions.visit(storage, [root], |kind| {
                if let ExpressionKind::Global { global } = kind
                    && !globals.contains(&global.id)
                {
                    pending.push((global.id, 0));
                }
            });
        };

        let mut pending = Vec::new();
        visit(&self.context.storage, id, &mut pending);

        while let Some((id, arity)) = pending.pop() {
            if !seen.insert((id, arity)) {
                continue;
            }

            let module =
                if file(id) == self.context.file_id { None } else { Some(self.module(file(id))?) };
            let (declarations, storage) = match &module {
                Some(module) => (module.declarations.as_ref(), &module.storage),
                None => (self.definitions.local, &self.context.storage),
            };

            let index = *self.definitions.indices.borrow().get(&id)?;
            let declaration = declarations.get(index)?;
            let root = match declaration.kind {
                DeclarationKind::Value(root) => root,
                _ if arity == 0 => continue,
                _ => return None,
            };

            if declaration.recursive_group.is_some()
                && !matches!(
                    storage[root].kind,
                    ExpressionKind::Abstraction { .. }
                        | ExpressionKind::UncurriedAbstraction { .. }
                )
            {
                return None;
            }

            let mut values = vec![applied_body(storage, root, arity)?];
            while let Some(value) = values.pop() {
                match &storage[value].kind {
                    ExpressionKind::Abstraction { .. }
                    | ExpressionKind::UncurriedAbstraction { .. }
                    | ExpressionKind::Global { .. }
                    | ExpressionKind::TrivialEvidence
                    | ExpressionKind::Literal { .. }
                    | ExpressionKind::Constructor { .. } => (),
                    ExpressionKind::Array { elements }
                    | ExpressionKind::Construct { arguments: elements, .. } => {
                        values.extend(elements.iter().copied());
                    }
                    ExpressionKind::Record { fields } => {
                        values.extend(fields.iter().map(|field| field.expression));
                    }
                    ExpressionKind::Project { record, field }
                        if matches!(field.identity, FieldIdentity::Member(..))
                            && matches!(storage[*record].kind, ExpressionKind::Local { .. }) => {}
                    ExpressionKind::Application { .. } if arity == 0 => {
                        let (head, arguments, _) = call(storage, value)?;
                        let ExpressionKind::Global { global } = &storage[head].kind else {
                            return None;
                        };

                        pending.push((global.id, arguments.len()));
                        values.extend(arguments.iter().copied());
                    }
                    _ => return None,
                }
            }

            visit(storage, root, &mut pending);
        }

        Some(())
    }

    fn removed_function_cost(&self, root: ExpressionId) -> Option<usize> {
        let storage = &self.context.storage;
        let (head, _, _) = call(storage, root)?;
        let ExpressionKind::Global { global } = &storage[head].kind else { return None };
        if file(global.id) != self.context.file_id {
            return None;
        }

        let index = *self.definitions.indices.borrow().get(&global.id)?;
        let declaration = self.definitions.local.get(index)?;
        let DeclarationKind::Value(value) = declaration.kind else { return None };
        let removed = !declaration.exported
            && matches!(storage[value].kind, ExpressionKind::Abstraction { .. })
            && self.exclusive_use(root, global.id, None);

        removed.then(|| cost(storage, value, COST_LIMIT).structure)
    }

    fn exclusive_use(
        &self,
        root: ExpressionId,
        target: GlobalId,
        method: Option<GlobalId>,
    ) -> bool {
        let storage = &self.context.storage;
        let roots =
            self.definitions.local.iter().filter_map(|declaration| match declaration.kind {
                DeclarationKind::Value(id) => Some(id),
                _ => None,
            });

        let mut pending = roots.collect::<Vec<_>>();
        let mut seen = FxHashSet::default();
        while let Some(id) = pending.pop() {
            if id == root || !seen.insert(id) {
                continue;
            }

            match &storage[id].kind {
                ExpressionKind::Global { global }
                    if global.id == target || Some(global.id) == method =>
                {
                    return false;
                }
                ExpressionKind::Application { function, arguments, .. }
                    if let ExpressionKind::Global { global } = &storage[*function].kind
                        && Some(global.id) == method =>
                {
                    pending.extend(arguments.iter().copied());
                }
                kind => for_each_expression_child(kind, |child| pending.push(child)),
            }
        }

        true
    }
}

fn applied_body(
    storage: &Storage,
    mut value: ExpressionId,
    mut arity: usize,
) -> Option<ExpressionId> {
    while arity > 0 {
        let ExpressionKind::Abstraction { parameters, body, .. } = &storage[value].kind else {
            return None;
        };

        let irrefutable = parameters.iter().take(arity).all(|&parameter| {
            matches!(storage[parameter].kind, PatternKind::Variable(_) | PatternKind::Wildcard)
        });
        if !irrefutable {
            return None;
        }
        if arity < parameters.len() {
            break;
        }

        arity -= parameters.len();
        value = *body;
    }

    Some(value)
}
