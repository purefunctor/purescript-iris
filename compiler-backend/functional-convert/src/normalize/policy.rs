use functional::optimize::{
    EffectPosition, ExpressionReachability, call, for_each_expression_child, is_abstraction,
};
use functional::tree::{
    BinaryOperator, DeclarationKind, EffectExpression, ExpressionId, ExpressionKind, Field,
    FieldIdentity, GlobalId, Literal, PatternKind, PrimitiveType, Representation, Storage,
};
use rustc_hash::FxHashSet;

use crate::normalize::worker::tail_worker;
use crate::normalize::{
    Candidate, Environment, Evaluator, KnownTerm, Lambda, LocalBinding, Observations,
    PendingExpression, Progress, Strategy, Value, ValueId, file, result, unnamed,
};

const MATCH_LIMIT: usize = 24;
const WORKER_LIMIT: usize = 60;
pub const COST_LIMIT: usize = 96;
pub const QUOTE_LIMIT: usize = 176;

pub fn can_reduce(storage: &Storage, id: ExpressionId) -> bool {
    let local = |id: ExpressionId| matches!(storage[id].kind, ExpressionKind::Local { .. });
    match &storage[id].kind {
        ExpressionKind::Application { function, arguments, .. }
        | ExpressionKind::UncurriedApplication { function, arguments, .. } => {
            !local(*function) || !arguments.iter().copied().all(local)
        }
        ExpressionKind::Project { record, .. } => !local(*record),
        ExpressionKind::Binary { left, right, .. } => !local(*left) || !local(*right),
        ExpressionKind::Unary { value, .. } => !local(*value),
        ExpressionKind::Index { .. }
        | ExpressionKind::Case { .. }
        | ExpressionKind::Guarded { .. }
        | ExpressionKind::IfThenElse { .. }
        | ExpressionKind::Let { recursive: false, .. }
        | ExpressionKind::LetPattern { .. }
        | ExpressionKind::Effect { effect: EffectExpression::Bind { .. } } => true,
        _ => false,
    }
}

pub fn case_cost(arms: usize) -> usize {
    6 + 4 * arms
}

#[derive(Default)]
pub struct Cost {
    pub structure: usize,
    pub text: usize,
    pub updates: bool,
    pub dictionary_worker: bool,
    pub primitive_callback: bool,
    pub globals: Vec<GlobalId>,
}

impl Cost {
    fn total(&self) -> usize {
        self.structure + self.text
    }

    pub fn add_literal(&mut self, literal: &Literal) {
        self.structure += 1;
        if let Literal::String(text) = literal {
            self.text += text.as_utf16().len().saturating_sub(16) / 3;
        }
    }
}

pub fn cost(storage: &Storage, root: ExpressionId, limit: usize) -> Cost {
    let mut pending = vec![root];
    let mut cost = Cost::default();

    while let Some(id) = pending.pop() {
        let kind = &storage[id].kind;
        match kind {
            ExpressionKind::Application { arguments, .. }
            | ExpressionKind::UncurriedApplication { arguments, synthetic: true, .. } => {
                cost.structure += 2 * arguments.len().max(1);
            }
            ExpressionKind::Abstraction { parameters, .. } => {
                cost.structure += 3 * parameters.len();
            }
            ExpressionKind::Let { bindings, .. } => cost.structure += 4 * bindings.len(),
            ExpressionKind::Literal { literal } => cost.add_literal(literal),
            ExpressionKind::Record { fields } => cost.structure += 1 + fields.len() * 3,
            ExpressionKind::Project { field, .. } => cost.structure += 1 + field.name.len() / 3,
            ExpressionKind::SynthesizedEvidence { .. } => cost.structure += 8,
            _ => cost.structure += 1,
        }

        if cost.structure >= limit {
            cost.structure = limit;
            break;
        }

        for_each_expression_child(kind, |child| pending.push(child));
    }

    cost
}

#[derive(Clone, Copy)]
pub enum Specialization {
    Method,
    Dictionary,
    Ordering { argument: ExpressionId, dictionary: GlobalId, operand: PrimitiveType, limit: usize },
}

#[derive(Clone, Copy, Default)]
pub struct Expansion {
    pub matches: bool,
    pub facts: bool,
}

pub fn select(mut run: impl FnMut(Strategy, Expansion) -> Candidate) -> Candidate {
    let full = Expansion { matches: true, facts: true };
    let mut attempt = |strategy, expansion: Expansion| {
        let candidate = run(strategy, expansion);
        let used_facts = candidate.observed.folded_projection || candidate.progress.split_fields;
        if expansion.facts && used_facts && candidate.normal.is_none() {
            return run(strategy, Expansion { facts: false, ..expansion });
        }

        candidate
    };

    let mut best = attempt(Strategy::Ordinary, full);
    let mut matches = best.normal.is_some() || !best.observed.expanded_match;
    if !matches {
        best = attempt(Strategy::Ordinary, Expansion::default());
    }

    let has_loop = best.normal.is_some() && best.observed.formed_loop;
    if best.observed.forced && !has_loop {
        let worker = attempt(Strategy::Worker, full);
        if worker.normal.is_some() && worker.observed.formed_loop {
            best = worker;
            matches = true;
        }
    }

    if best.observed.builder_seen {
        let builder = run(Strategy::Builder, Expansion { matches, ..full });
        if builder.normal.is_some() && builder.progress.built_record {
            return builder;
        }
    }

    best
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn normal_form(&mut self, entry: &PendingExpression) -> Option<ValueId> {
        let PendingExpression { id, generated, position, .. } = *entry;
        let storage = &self.context.builder.storage;
        if let ExpressionKind::Guarded { alternatives } = &storage[id].kind {
            return self.guarded(None, alternatives);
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

            self.specialization = self.imported_worker(id, method, value);
            match self.specialization {
                Some(Specialization::Method) => {
                    self.scratch.shared.remove(&value);
                    return self.quote_within(value, WORKER_LIMIT);
                }
                Some(Specialization::Ordering { argument, limit, .. }) => {
                    let body = self.quote_within(value, limit)?;
                    let binding = LocalBinding {
                        parameter: self.fresh("ordering".into(), Representation::Heap)?,
                        value: self.values.alloc(Value::Original { expression: argument }),
                        origin: storage[argument].origin,
                    };
                    return Some(self.values.alloc(Value::Let { binding, body }));
                }
                Some(Specialization::Dictionary) | None => (),
            }
        }

        if entry.declaration
            && entry.round == 0
            && self.candidate.observed.forced
            && self.strategy == Strategy::Ordinary
            && let Value::Closure { environment, .. } = &self.values[value]
            && !self.can_specialize(environment)
            && self.dictionary_application(id)
        {
            self.specialization = Some(Specialization::Dictionary);
        }

        let primitive = matches!(self.values[result(self.values, value)], Value::Primitive { .. });
        let preferred = self.candidate.progress.preferred || primitive;
        let mut score = Cost::default();
        let normal = self.quote(value, &mut score, 0)?;
        if score.dictionary_worker
            && score.globals.iter().any(|id| !matches!(id, GlobalId::Term(..)))
        {
            return None;
        }
        score.primitive_callback = self.foreign_primitive_callback(value);

        if self.strategy == Strategy::Builder && self.candidate.observed.depth_limited {
            let mut remaining = score.globals.iter().filter_map(|&id| self.known_term(id));
            if remaining.any(KnownTerm::is_builder_step) {
                return None;
            }
        }

        if self.candidate.observed.forced && !self.candidate.observed.formed_loop {
            let worker = tail_worker(self.values, &self.scratch.uses, result(self.values, normal));
            self.candidate.observed.formed_loop = worker.is_some();
        }

        if entry.declaration && entry.round == 0 && self.specialized_match(id, normal, &score) {
            self.preserve_initializers(id, &score.globals)?;
            return Some(normal);
        }

        if score.dictionary_worker
            || self.candidate.observed.constructor_seen
            || self.candidate.progress.built_record
            || self.candidate.progress.split_fields
            || self.candidate.observed.folded_projection
            || self.strategy == Strategy::Worker
            || score.primitive_callback
            || score.updates
        {
            self.preserve_initializers(id, &score.globals)?;
        }

        if position == EffectPosition::Executed
            && matches!(&self.values[normal], Value::EffectCall { .. })
        {
            score.structure = score.structure.saturating_sub(2);
        }

        let target = if primitive { result(self.values, normal) } else { normal };
        let preferred = preferred
            && !self.candidate.observed.expanded_match
            && matches!(self.values[target], Value::Lambda { .. });
        let partial = matches!(&self.values[value], Value::Closure { offset: 1.., .. });
        let requested =
            self.candidate.observed.forced || self.candidate.progress.built_record || preferred;
        let worker = self.strategy == Strategy::Worker && self.candidate.observed.formed_loop;
        let shrink = (entry.round > 0 && !worker) || (partial && !requested);

        self.accepts(id, normal, &score, generated.is_some(), preferred, shrink).then_some(normal)
    }

    fn specialized_match(&self, id: ExpressionId, normal: ValueId, score: &Cost) -> bool {
        if !self.candidate.observed.expanded_match
            || self.candidate.progress.callbacks == 0
            || !score.globals.is_empty()
            || score.total() > MATCH_LIMIT
            || !matches!(self.values[normal], Value::Lambda { .. })
        {
            return false;
        }

        self.dictionary_application(id)
    }

    fn dictionary_application(&self, id: ExpressionId) -> bool {
        let storage = &self.context.builder.storage;
        let Some((head, arguments, true)) = call(storage, id) else { return false };
        let instance = |&argument: &ExpressionId| {
            let ExpressionKind::Global { global } = &storage[argument].kind else { return false };
            matches!(global.id, GlobalId::Instance(_))
        };

        matches!(storage[head].kind, ExpressionKind::Global { .. })
            && arguments.iter().all(instance)
    }

    fn foreign_primitive_callback(&self, value: ValueId) -> bool {
        let mut head = result(self.values, value);
        while let Value::Call { function, arguments, .. } = &self.values[head] {
            head = *function;
            let Value::Global { global } = &self.values[head] else { continue };
            if !self.definitions.foreign.contains(&global.id) {
                return false;
            }

            return arguments.iter().any(|&argument| {
                matches!(self.values[argument], Value::Primitive { left: None, .. })
            });
        }

        false
    }

    fn imported_worker(
        &mut self,
        root: ExpressionId,
        method: GlobalId,
        value: ValueId,
    ) -> Option<Specialization> {
        let Value::Closure { environment, body, kind, .. } = &self.values[value] else {
            return None;
        };
        let module = environment.module.as_ref()?;
        if !matches!(module.storage[*body].kind, ExpressionKind::Let { recursive: true, .. }) {
            return None;
        }

        let storage = &self.context.builder.storage;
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
            return Some(Specialization::Method);
        }

        if *kind != Lambda::Curried {
            return None;
        }

        let uses = self.definitions.closure_uses.get(&method)?;
        let operand = self.ordering_operand(dictionary, 0, 8)?.operand;
        let limit = (uses * 5).min(WORKER_LIMIT);
        Some(Specialization::Ordering { argument, dictionary: dictionary.id, operand, limit })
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
        let storage = &self.context.builder.storage;
        let limit = match self.strategy {
            Strategy::Ordinary => COST_LIMIT,
            Strategy::Worker => QUOTE_LIMIT,
            Strategy::Builder => COST_LIMIT.max(score.structure + score.text.min(QUOTE_LIMIT) + 1),
        };
        let original = cost(storage, id, limit);
        let size = score.structure + score.text.saturating_sub(original.text);

        if let ExpressionKind::Case { alternatives, .. } = &storage[id].kind {
            return simplified_match
                && size + 2 <= original.structure + case_cost(alternatives.len());
        }

        if shrink {
            return size < original.structure;
        }

        let growth = match &self.values[result(self.values, normal)] {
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
            Value::Call { .. } if score.primitive_callback => 8,
            _ if preferred || split_fields => 6,
            _ => 0,
        };

        size <= original.structure + growth
    }

    fn is_short_circuit(&self, value: ValueId) -> bool {
        matches!(
            &self.values[value],
            Value::Binary { operator: BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr, .. }
        )
    }

    fn preserve_initializers(&mut self, id: ExpressionId, globals: &[GlobalId]) -> Option<()> {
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
        visit(&self.context.builder.storage, id, &mut pending);

        while let Some((id, arity)) = pending.pop() {
            if !seen.insert((id, arity)) {
                continue;
            }

            let (declaration, module) = self.definitions.resolve(self.context, id)?;
            let storage = module.map_or(&self.context.builder.storage, |module| &module.storage);
            let root = match declaration.kind {
                DeclarationKind::Value(root) => root,
                _ if arity == 0 => continue,
                DeclarationKind::Foreign { .. } => {
                    let name = &declaration.global.item_name;
                    let result = self.context.queries.foreign_binding(file(id), name);
                    let binding =
                        result.map_err(|error| self.definitions.error = Some(error)).ok()?;
                    if binding.stable && arity <= binding.pure_prefix {
                        continue;
                    }
                    return None;
                }
                _ => return None,
            };

            if declaration.recursive_group.is_some() && !is_abstraction(storage, root) {
                return None;
            }

            let mut values = vec![applied_body(storage, root, arity)?];
            while let Some(value) = values.pop() {
                match &storage[value].kind {
                    ExpressionKind::Abstraction { .. }
                    | ExpressionKind::UncurriedAbstraction { .. }
                    | ExpressionKind::Global { .. }
                    | ExpressionKind::SynthesizedEvidence { .. }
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
        let storage = &self.context.builder.storage;
        let (head, _, _) = call(storage, root)?;
        let ExpressionKind::Global { global } = &storage[head].kind else { return None };
        if file(global.id) != self.context.file_id {
            return None;
        }

        let declaration = self.definitions.local_declaration(global.id)?;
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
        let storage = &self.context.builder.storage;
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
            matches!(unnamed(storage, parameter), PatternKind::Variable(_) | PatternKind::Wildcard)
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
