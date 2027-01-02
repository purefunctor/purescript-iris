use functional::tree::{ExpressionKind, Origin, Parameter, PatternKind, Representation};

use crate::normalize::apply::{Inputs, Spine};
use crate::normalize::policy::{COST_LIMIT, Cost, QUOTE_LIMIT, Specialization, case_cost, cost};
use crate::normalize::worker::merge_worker;
use crate::normalize::{Evaluator, InlineHint, Lambda, Strategy, Value, ValueId};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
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
                if let Some((parameter, body)) = context.builder.effect_lambda(expression) {
                    let body = self.values.alloc(Value::Original { expression: body });
                    return Some((parameter, body, 1));
                }

                let ExpressionKind::Abstraction { parameters, body, .. } =
                    &context.builder.storage[expression].kind
                else {
                    return None;
                };
                let &[pattern] = parameters.as_ref() else { return None };

                let (parameter, pattern) = match &context.builder.storage[pattern].kind {
                    PatternKind::Named { parameter, pattern } => {
                        (Parameter::clone(parameter), *pattern)
                    }
                    _ => (self.fresh("bindValue".into(), Representation::Uniform)?, pattern),
                };
                let body = self.values.alloc(Value::LetPattern {
                    pattern,
                    parameter: Parameter::clone(&parameter),
                    body: *body,
                    origin: context.builder.storage[expression].origin,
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
                Some((parameter, self.values.alloc(call), 4))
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
            Value::Method { hint: InlineHint::Explicit(1..), member }
                if matches!(self.values[*member], Value::Primitive { .. }) =>
            {
                return None;
            }
            Value::Method { hint: InlineHint::Explicit(usize::MAX), .. }
            | Value::Void { action: None, .. }
            | Value::Reflect { .. }
            | Value::Constructor { .. }
            | Value::Building { .. }
            | Value::Getter { .. }
            | Value::Lambda { .. }
            | Value::LetPattern { .. } => return None,
            Value::Method { member: inner, .. } | Value::Saved { original: inner, .. } => {
                return self.quote(*inner, score, depth);
            }
            Value::Let { binding, body } => {
                return self.place(binding.clone(), *body, score, depth);
            }
            Value::Original { expression } => {
                let original = cost(&self.context.builder.storage, *expression, COST_LIMIT);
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
                let mut parameters = Vec::new();
                self.level += 1;
                let inputs = Inputs::Reflect { parameters: &mut parameters };
                let body = self.instantiate(value, inputs)?;
                let body = self.quote(body, score, depth)?;
                self.level -= 1;

                let size = 3 * parameters.len();
                normal = Value::Lambda { parameters, body, kind: *kind };
                size
            }
            Value::Primitive { operator, left } => {
                let mut parameters = Vec::new();
                let mut argument = |name: &str| {
                    let parameter = self.fresh(name.into(), Representation::Uniform)?;
                    let local = self.reflect(&parameter);
                    parameters.push(parameter);
                    Some(local)
                };

                let left = left.or_else(|| argument("left"))?;
                let right = argument("right")?;
                let body = self.operation(*operator, left, right);
                self.level += 1;
                let body = self.quote(body, score, depth)?;
                self.level -= 1;

                let size = 3 * parameters.len();
                normal = Value::Lambda { parameters, body, kind: Lambda::Curried };
                size
            }
            Value::Recursive { binding, body } => {
                let before = self.candidate.progress;
                binding.value = self.quote(binding.value, score, depth)?;
                let after = self.candidate.progress;
                let specialized = match self.specialization {
                    Some(Specialization::Method) => true,
                    Some(Specialization::Dictionary) => {
                        score.dictionary_worker = true;
                        after.reductions > before.reductions
                    }
                    _ => after.callbacks > before.callbacks,
                };
                if !specialized {
                    return None;
                }

                if self.strategy == Strategy::Worker {
                    let uses = &mut self.scratch.uses;
                    self.candidate.observed.formed_loop |=
                        merge_worker(self.values, uses, &binding.parameter, binding.value);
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
            Value::Modify { function, reference, .. } => {
                *reference = self.quote(*reference, score, depth)?;
                let parameter = self.fresh("value".into(), Representation::Uniform)?;
                let argument = self.reflect(&parameter);

                self.level += 1;
                let body = self.apply(*function, Spine::curried(&[argument]))?;
                let body = self.quote(body, score, depth)?;
                self.level -= 1;

                let parameters = vec![parameter];
                *function =
                    self.values.alloc(Value::Lambda { parameters, body, kind: Lambda::Curried });
                8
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
        Some(self.values.alloc(normal))
    }
}
