use functional::tree::{BinaryOperator, ExpressionKind};

use crate::normalize::policy::Cost;
use crate::normalize::{Evaluator, LocalBinding, Value, ValueId, file};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn place(
        &mut self,
        mut binding: LocalBinding,
        body: ValueId,
        score: &mut Cost,
        depth: usize,
    ) -> Option<ValueId> {
        let local = binding.parameter.id;
        if self.values[body].is_local(local) {
            return self.quote(binding.value, score, depth);
        }

        let start = score.structure;
        let body = if self.stable_adapter(binding.value).is_some() {
            let body = self.quote(body, score, depth)?;
            if self.scratch.uses.get(&local) == Some(&0) {
                return Some(body);
            }

            binding.value = self.quote(binding.value, score, depth)?;
            body
        } else {
            binding.value = self.quote(binding.value, score, depth)?;
            self.quote(body, score, depth)?
        };

        if self.scratch.uses.get(&local) == Some(&1)
            && let Some(hole) = self.walk(&binding, body, score.structure - start <= 32)
        {
            score.structure -= 1;
            if hole == body {
                return Some(binding.value);
            }

            self.values[hole] = self.values[binding.value].clone();
            return Some(body);
        }

        if !matches!(self.values[binding.value], Value::Write { .. }) {
            score.structure += 4;
        }

        Some(self.values.alloc(Value::Let { binding, body }))
    }

    fn walk(&self, binding: &LocalBinding, mut position: ValueId, small: bool) -> Option<ValueId> {
        let bound = |id: &ValueId| self.values[*id].is_local(binding.parameter.id);
        let demanded = |id: &&ValueId| !self.stable_except(**id, Some(binding.parameter.id));
        let effect = |id: ValueId| match self.values[id] {
            Value::EffectCall { .. } | Value::Bind { .. } => true,
            Value::Original { expression } => {
                matches!(
                    self.context.builder.storage[expression].kind,
                    ExpressionKind::Effect { .. }
                )
            }
            _ => false,
        };

        while !bound(&position) {
            position = *match &self.values[position] {
                Value::Call { function, arguments, uncurried, .. } => {
                    let count = if *uncurried { arguments.len() } else { 1 };
                    std::iter::once(function).chain(arguments.iter().take(count)).find(demanded)
                }
                Value::Void { action: Some(action), origin } => (*origin == binding.origin
                    || (bound(action) && effect(binding.value)))
                .then_some(action),
                Value::Bind { action, body, origin, .. } => {
                    let local = *origin == binding.origin && (effect(*body) || small);
                    (bound(action) && (effect(binding.value) || local)).then_some(action)
                }
                Value::Let { binding, body } => {
                    let imported = matches!(
                        &self.values[binding.value],
                        Value::Global { global } if file(global.id) != self.context.file_id
                    );
                    Some(if imported { body } else { &binding.value })
                }
                Value::Project { record: first, .. }
                | Value::Unary { value: first, .. }
                | Value::Branch { condition: first, .. }
                | Value::Binary {
                    operator: BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr,
                    left: first,
                    ..
                } => Some(first),
                Value::Binary { left, right, .. } | Value::Index { array: left, index: right } => {
                    [left, right].into_iter().find(demanded)
                }
                Value::Case { scrutinees, .. } => scrutinees.iter().find(demanded),
                aggregate => aggregate.elements().and_then(|mut elements| elements.find(demanded)),
            }?;
        }

        Some(position)
    }
}
