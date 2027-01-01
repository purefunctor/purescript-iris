use functional::tree::{ExpressionKind, Origin, Parameter, PatternKind, Representation};

use crate::nbe::apply::Inputs;
use crate::nbe::policy::{COST_LIMIT, Cost, QUOTE_LIMIT, Specialization, case_cost, cost};
use crate::nbe::{Evaluator, InlineHint, Lambda, Strategy, Value, ValueId};

pub struct TailWorker<'a> {
    parameters: &'a [Parameter],
    arguments: &'a [ValueId],
    body: ValueId,
    calls: Vec<ValueId>,
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn tail_worker(&self, worker: ValueId) -> Option<TailWorker<'_>> {
        let Value::Recursive { binding, body: entry } = &self.values[worker] else { return None };
        let Value::Lambda { parameters, body, kind: Lambda::Curried } = &self.values[binding.value]
        else {
            return None;
        };
        let Value::Call { function, arguments, uncurried: false, .. } = &self.values[*entry] else {
            return None;
        };

        let target = binding.parameter.id;
        let arity = parameters.len();
        if !self.values[*function].is_local(target) || arguments.len() != arity {
            return None;
        }

        let mut pending = vec![*body];
        let mut calls = Vec::new();
        while let Some(id) = pending.pop() {
            match &self.values[id] {
                Value::Branch { then, else_, .. } => pending.extend([*then, *else_]),
                Value::Case { arms, .. } => pending.extend(arms.iter().map(|(_, body, _)| *body)),
                Value::Let { body, .. } => pending.push(*body),
                Value::Call { function, arguments, uncurried: false, .. }
                    if self.values[*function].is_local(target) && arguments.len() == arity =>
                {
                    calls.push(id);
                }
                _ => (),
            }
        }

        let uses = self.scratch.uses.get(&target)?;
        if calls.is_empty() || *uses != calls.len() + 1 {
            return None;
        }

        Some(TailWorker { parameters, arguments, body: *body, calls })
    }

    fn merge_worker(&mut self, outer: &Parameter, worker: ValueId) {
        let Value::Lambda { parameters, body, kind: Lambda::Curried } = &self.values[worker] else {
            return;
        };
        let [state, rest @ ..] = parameters.as_slice() else { return };
        let Some(TailWorker { parameters: [next], arguments: [initial], body, calls }) =
            self.tail_worker(*body)
        else {
            return;
        };

        if !self.values[*initial].is_local(state.id)
            || state.representation != next.representation
            || self.scratch.uses.get(&state.id) != Some(&1)
        {
            return;
        }

        let parameters = std::iter::once(next).chain(rest).cloned().collect::<Vec<_>>();
        let uses = &mut self.scratch.uses;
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
        self.candidate.observed.formed_loop = true;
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
                if !matches!(self.specialization, Some(Specialization::Method))
                    && self.candidate.progress.callbacks == callbacks
                {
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
            Value::Branch { condition, .. } => {
                *condition = self.quote(*condition, score, depth)?;
                self.quote_all(normal.branches()?, score, depth)?;
                2
            }
            Value::Case { scrutinees, arms } => {
                let size = case_cost(arms.len());
                self.quote_all(scrutinees, score, depth)?;
                self.quote_all(normal.branches()?, score, depth)?;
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
