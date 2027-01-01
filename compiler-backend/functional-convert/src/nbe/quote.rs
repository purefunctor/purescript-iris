use functional::optimize::for_each_expression_child;
use functional::tree::{
    DeclarationKind, ExpressionId, ExpressionKind, FieldIdentity, GlobalId, Literal, Origin,
    Parameter, PatternKind, Representation, Storage,
};
use smol_str::SmolStr;

use crate::nbe::apply::Inputs;
use crate::nbe::{
    Evaluator, InlineHint, Lambda, LocalBinding, Receiver, Strategy, Value, ValueId, file,
};

pub const COST_LIMIT: usize = 96;
pub const QUOTE_LIMIT: usize = 176;

pub fn case_cost(arms: usize) -> usize {
    6 + 4 * arms
}

#[derive(Default)]
pub struct Cost {
    pub structure: usize,
    pub text: usize,
    pub updates: bool,
    pub globals: Vec<GlobalId>,
}

impl Cost {
    pub fn total(&self) -> usize {
        self.structure + self.text
    }

    fn add_literal(&mut self, literal: &Literal) {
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
                cost.structure += 3 * parameters.len()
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

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn visible(&mut self, id: GlobalId) -> Option<()> {
        if file(id) == self.context.file_id {
            return Some(());
        }

        let (declaration, _) = self.definitions.resolve(self.context, id)?;
        if declaration.exported {
            return Some(());
        }

        if !matches!(declaration.kind, DeclarationKind::Foreign { .. }) {
            return None;
        }

        match self.context.queries.foreign_binding(file(id), &declaration.global.item_name) {
            Ok(binding) if binding.stable => {
                self.definitions.foreign.insert(id);
                Some(())
            }
            Ok(_) => None,
            Err(error) => {
                self.definitions.error = Some(error);
                None
            }
        }
    }

    pub fn is_qualified(&self, value: ValueId) -> bool {
        self.candidate.qualified.contains(&value)
    }

    pub fn needs_detachment(&mut self, value: ValueId) -> bool {
        let Value::Global { global } = &self.values[value] else { return false };
        file(global.id) != self.context.file_id
            && !self.is_qualified(value)
            && self.changes_receiver(global.id, Receiver::Detached)
    }

    pub fn changes_receiver(&mut self, global: GlobalId, receiver: Receiver) -> bool {
        let mut id = global;
        for _ in self.depth..48 {
            let Some((declaration, module)) = self.definitions.resolve(self.context, id) else {
                return true;
            };

            if id == global {
                let target = if module.is_some() && declaration.exported {
                    Receiver::Namespace(file(id))
                } else {
                    Receiver::Detached
                };
                if receiver == target {
                    return false;
                }
            }

            if let DeclarationKind::Foreign { .. } = declaration.kind {
                let name = &declaration.global.item_name;
                return match self.context.queries.foreign_binding(file(id), name) {
                    Ok(binding) => !binding.receiver_independent,
                    Err(error) => {
                        self.definitions.error = Some(error);
                        true
                    }
                };
            }

            let DeclarationKind::Value(root) = declaration.kind else { return true };
            let storage = module.map_or(&self.context.storage, |module| &module.storage);
            match &storage[root].kind {
                ExpressionKind::Abstraction { .. }
                | ExpressionKind::UncurriedAbstraction { .. } => return false,
                ExpressionKind::Global { global } => id = global.id,
                _ => return true,
            }
        }

        true
    }

    fn detach_call(&mut self, mut call: Value) -> Option<Value> {
        let (Value::Call { function, origin, .. } | Value::EffectCall { function, origin, .. }) =
            &mut call
        else {
            return Some(call);
        };
        let origin = *origin;
        if !self.needs_detachment(*function) {
            return Some(call);
        }

        let Value::Global { global } = &self.values[*function] else { return None };
        let parameter = self.fresh(SmolStr::clone(&global.item_name), Representation::Heap)?;
        let local =
            self.values.alloc(Value::Local { parameter: Parameter::clone(&parameter), origin });
        let value = std::mem::replace(function, local);
        let binding = LocalBinding { parameter, value, origin };

        Some(Value::Let { binding, body: self.values.alloc(call) })
    }

    pub fn can_substitute_callee(&self, value: ValueId) -> bool {
        match &self.values[value] {
            Value::Original { expression: id } => {
                let storage = &self.context.storage;
                let mut kind = &storage[*id].kind;
                if matches!(kind, ExpressionKind::Application { .. }) {
                    return true;
                }

                loop {
                    kind = match kind {
                        ExpressionKind::Let { recursive: false, body, .. } => &storage[*body].kind,
                        ExpressionKind::Case { alternatives, .. } => {
                            let [arm] = alternatives.as_ref() else { return false };
                            &storage[arm.expression].kind
                        }
                        ExpressionKind::IfThenElse { condition, then, else_ } => {
                            let ExpressionKind::Literal { literal: Literal::Boolean(test) } =
                                storage[*condition].kind
                            else {
                                return false;
                            };
                            &storage[if test { *then } else { *else_ }].kind
                        }
                        ExpressionKind::Abstraction { .. }
                        | ExpressionKind::UncurriedAbstraction { .. } => return true,
                        _ => return false,
                    };
                }
            }
            Value::Call { .. } => !self.adapts_record_field(value),
            Value::DirectProjection { .. } => true,
            Value::Project { field, .. } => matches!(field.identity, FieldIdentity::Member(..)),
            _ => false,
        }
    }

    fn merge_worker(&mut self, outer: &Parameter, worker: ValueId) {
        let Value::Lambda { parameters, body, kind: Lambda::Curried } = &self.values[worker] else {
            return;
        };
        let Value::Recursive { binding, body: entry } = &self.values[*body] else { return };
        let Value::Lambda { parameters: inner, body, kind: Lambda::Curried } =
            &self.values[binding.value]
        else {
            return;
        };
        let Value::Call { function, arguments, uncurried: false, .. } = &self.values[*entry] else {
            return;
        };

        let ([state, rest @ ..], [next], [initial]) =
            (parameters.as_slice(), inner.as_slice(), arguments.as_slice())
        else {
            return;
        };

        let local = |value, id| matches!(&self.values[value], Value::Local { parameter, .. } if parameter.id == id);
        let target = binding.parameter.id;
        let uses = &mut self.scratch.uses;
        if !local(*function, target)
            || !local(*initial, state.id)
            || state.representation != next.representation
            || uses.get(&state.id) != Some(&1)
        {
            return;
        }

        let mut pending = vec![*body];
        let mut calls = Vec::new();
        while let Some(id) = pending.pop() {
            match &self.values[id] {
                Value::Branch { then, else_, .. } => pending.extend([*then, *else_]),
                Value::Case { arms, .. } => pending.extend(arms.iter().map(|(_, body, _)| *body)),
                Value::Let { body, .. } => pending.push(*body),
                Value::Call { function, arguments, uncurried: false, .. }
                    if local(*function, target) && arguments.len() == 1 =>
                {
                    calls.push(id);
                }
                _ => (),
            }
        }

        if calls.is_empty() || uses.get(&target) != Some(&(calls.len() + 1)) {
            return;
        }

        let body = *body;
        let parameters = std::iter::once(next).chain(rest).cloned().collect::<Vec<_>>();
        *uses.entry(outer.id).or_default() += calls.len();

        let function = self.values.alloc(Value::Local { parameter: outer.clone(), origin: None });
        let extra = parameters.iter().skip(1).map(|parameter| {
            *uses.entry(parameter.id).or_default() += calls.len();
            self.values.alloc(Value::Local { parameter: parameter.clone(), origin: None })
        });
        let extra = extra.collect::<Vec<_>>();

        for id in calls {
            if let Value::Call { function: callee, arguments, .. } = &mut self.values[id] {
                *callee = function;
                arguments.extend_from_slice(&extra);
            }
        }

        self.values[worker] = Value::Lambda { parameters, body, kind: Lambda::Curried };
        self.candidate.observed.merged_worker = true;
    }

    fn open_continuation(
        &mut self,
        continuation: ValueId,
        origin: Option<Origin>,
    ) -> Option<(Parameter, ValueId, usize)> {
        let context = self.context;
        match self.values[continuation] {
            Value::Lambda { ref parameters, body, kind: Lambda::Curried } => {
                let [parameter] = parameters.as_slice() else { return None };
                Some((Parameter::clone(parameter), body, 1))
            }
            Value::Original { expression } => {
                if let Some((parameter, body)) = context.effect_lambda(expression) {
                    let body = self.values.alloc(Value::Original { expression: body });
                    return Some((parameter, body, 1));
                }

                let ExpressionKind::Abstraction { parameters, body, .. } =
                    &context.storage[expression].kind
                else {
                    return None;
                };
                let &[pattern] = parameters.as_ref() else { return None };

                let (parameter, pattern) = match &context.storage[pattern].kind {
                    PatternKind::Named { parameter, pattern } => {
                        (Parameter::clone(parameter), *pattern)
                    }
                    _ => (self.fresh("bindValue".into(), Representation::Uniform)?, pattern),
                };
                let body = self.values.alloc(Value::LetPattern {
                    pattern,
                    parameter: Parameter::clone(&parameter),
                    body: *body,
                    origin: context.storage[expression].origin,
                });
                Some((parameter, body, 1))
            }
            Value::Global { .. } | Value::Local { .. } => {
                let parameter = self.fresh("bindValue".into(), Representation::Uniform)?;
                let call = Value::Call {
                    function: continuation,
                    arguments: vec![self.reflect(&parameter)],
                    uncurried: false,
                    synthetic: false,
                    origin,
                };
                let body = self.detach_call(call)?;
                Some((parameter, self.values.alloc(body), 4))
            }
            _ => None,
        }
    }

    fn quote_all<'v>(
        &mut self,
        values: impl IntoIterator<Item = &'v mut ValueId>,
        score: &mut Cost,
        depth: usize,
    ) -> Option<()> {
        for value in values {
            *value = self.quote(*value, score, depth)?;
        }
        Some(())
    }

    pub fn quote(&mut self, value: ValueId, score: &mut Cost, depth: usize) -> Option<ValueId> {
        self.scratch.tick()?;
        if depth > 48 || score.structure > QUOTE_LIMIT {
            return None;
        }

        if let Some(level) = self.scratch.shared.get_mut(&value) {
            if self.level != *level {
                return None;
            }
            *level = usize::MAX;
        }

        let depth = depth + 1;
        let mut normal = self.values[value].clone();
        let size = match &mut normal {
            Value::Method { hint: InlineHint::Explicit(usize::MAX), .. }
            | Value::Void { action: None, .. }
            | Value::Reflect { .. }
            | Value::Building { .. }
            | Value::Getter { .. }
            | Value::Primitive { .. }
            | Value::Lambda { .. }
            | Value::LetPattern { .. } => return None,
            Value::Method { member: inner, .. }
            | Value::Saved { original: inner, .. }
            | Value::DirectProjection { value: inner } => return self.quote(*inner, score, depth),
            Value::Let { binding, body } => {
                return self.place(binding.clone(), *body, score, depth);
            }
            Value::Original { expression } => {
                let original = cost(&self.context.storage, *expression, COST_LIMIT);
                score.structure += original.structure;
                score.text += original.text;
                return Some(value);
            }
            Value::Global { global } => {
                self.visible(global.id)?;
                score.globals.push(global.id);
                score.structure += 1;
                return Some(value);
            }
            Value::Literal { literal, .. } => {
                score.add_literal(literal);
                return Some(value);
            }
            Value::Trivial | Value::Evidence { .. } => {
                score.structure += 1;
                return Some(value);
            }
            Value::Local { parameter, .. } => {
                *self.scratch.uses.entry(parameter.id).or_default() += 1;
                1
            }
            Value::Closure { kind, .. } => {
                let kind = *kind;
                let mut parameters = Vec::new();
                self.level += 1;
                let body =
                    self.instantiate(value, Inputs::Reflect { parameters: &mut parameters })?;
                let body = self.quote(body, score, depth)?;
                self.level -= 1;

                let size = 3 * parameters.len();
                normal = Value::Lambda { parameters, body, kind };
                size
            }
            Value::Recursive { binding, body } => {
                let callbacks = self.candidate.progress.callbacks;
                binding.value = self.quote(binding.value, score, depth)?;
                if !self.reify_method && self.candidate.progress.callbacks == callbacks {
                    return None;
                }

                if self.strategy == Strategy::Worker {
                    self.merge_worker(&binding.parameter, binding.value);
                }

                *body = self.quote(*body, score, depth)?;
                4
            }
            Value::BindWith { action, continuation, origin } => {
                self.quote_all([&mut *action, &mut *continuation], score, depth)?;
                let (action, origin) = (*action, *origin);
                let (parameter, body, size) = self.open_continuation(*continuation, origin)?;
                normal = Value::Bind { action, parameter, body, origin };
                size
            }
            Value::Bind { action, body, .. } => {
                *action = self.quote(*action, score, depth)?;
                self.level += 1;
                *body = self.quote(*body, score, depth)?;
                self.level -= 1;
                4
            }
            Value::Call { function, arguments, uncurried, synthetic, .. } => {
                let size = if *uncurried && !*synthetic { 1 } else { 2 * arguments.len().max(1) };
                self.quote_all(std::iter::once(function).chain(arguments), score, depth)?;
                size
            }
            Value::EffectCall { function, arguments, .. } => {
                self.quote_all(std::iter::once(function).chain(arguments), score, depth)?;
                3
            }
            Value::Construct { constructor, arguments } => {
                self.visible(constructor.id)?;
                self.quote_all(arguments, score, depth)?;
                2
            }
            Value::Array { items } => {
                self.quote_all(items, score, depth)?;
                1
            }
            Value::Record { fields } => {
                let size = 1 + 3 * fields.len();
                self.quote_all(fields.iter_mut().map(|(_, field)| field), score, depth)?;
                size
            }
            Value::Update { base, fields } => {
                score.updates = true;
                let size = 1 + 3 * fields.len();
                let fields = fields.iter_mut().map(|(_, field)| field);
                self.quote_all(base.iter_mut().chain(fields), score, depth)?;
                size
            }
            Value::Write { record, value, .. } => {
                self.quote_all([record, value], score, depth)?;
                3
            }
            Value::Project { record, field } => {
                self.quote_all([record], score, depth)?;
                1 + field.name.len() / 3
            }
            Value::Index { array: left, index: right } | Value::Binary { left, right, .. } => {
                self.quote_all([left, right], score, depth)?;
                1
            }
            Value::Unary { value, .. } => {
                self.quote_all([value], score, depth)?;
                1
            }
            Value::Branch { condition, then, else_ } => {
                self.quote_all([condition, then, else_], score, depth)?;
                2
            }
            Value::Case { scrutinees, arms } => {
                let size = case_cost(arms.len());
                let bodies = arms.iter_mut().map(|(_, body, _)| body);
                self.quote_all(scrutinees.iter_mut().chain(bodies), score, depth)?;
                size
            }
            Value::Pure { value } => {
                self.quote_all([value], score, depth)?;
                2
            }
            Value::Void { action: Some(action), .. } => {
                self.quote_all([action], score, depth)?;
                3
            }
        };

        score.structure += size;
        let normal = self.detach_call(normal)?;
        Some(self.values.alloc(normal))
    }
}
