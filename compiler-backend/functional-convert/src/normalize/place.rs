use functional::tree::{BinaryOperator, ExpressionKind};

use crate::normalize::policy::Cost;
use crate::normalize::receiver::is_record_projection;
use crate::normalize::{Evaluator, LocalBinding, Value, ValueId, file};

enum Placement {
    Substitute(ValueId),
    Detach(ValueId),
    Keep,
    Projection,
}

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
        let callee = self.can_substitute_callee(binding.value);
        let body = if let Some((callback, ..)) = self.stable_adapter(binding.value) {
            let body = self.quote(body, score, depth)?;
            if self.scratch.uses.get(&local) == Some(&0) {
                self.detach_callback(callback);
                return Some(body);
            }

            binding.value = self.quote(binding.value, score, depth)?;
            body
        } else {
            binding.value = self.quote(binding.value, score, depth)?;
            self.quote(body, score, depth)?
        };

        let callee = callee && !self.candidate.detached.contains(&local);
        let placement = if self.scratch.uses.get(&local) == Some(&1) {
            self.walk(&binding, body, callee, score.structure - start <= 32)
        } else {
            Placement::Keep
        };

        if let Placement::Substitute(hole) = placement {
            score.structure -= 1;
            if hole == body {
                return Some(binding.value);
            }

            self.values[hole] = self.values[binding.value].clone();
            return Some(body);
        }

        if !callee {
            self.candidate.detached.push(local);
        }

        score.structure += if matches!(placement, Placement::Projection) { 1 } else { 4 };
        if let Placement::Detach(call) = placement {
            let inner = self.values.alloc(self.values[call].clone());
            self.values[call] = Value::Let { binding, body: inner };
            return Some(body);
        }

        Some(self.values.alloc(Value::Let { binding, body }))
    }

    fn walk(
        &self,
        binding: &LocalBinding,
        mut position: ValueId,
        callee: bool,
        small: bool,
    ) -> Placement {
        let bound = |id: &ValueId| self.values[*id].is_local(binding.parameter.id);
        let demanded = |id: &&ValueId| !self.stable_except(**id, Some(binding.parameter.id));
        let original = |id: ValueId| match self.values[id] {
            Value::Original { expression } => Some(&self.context.storage[expression].kind),
            _ => None,
        };
        let effect = |id| {
            matches!(self.values[id], Value::EffectCall { .. } | Value::Bind { .. })
                || matches!(original(id), Some(ExpressionKind::Effect { .. }))
        };

        let mut argument = false;
        while !bound(&position) {
            let next = match &self.values[position] {
                Value::Call { function, uncurried, .. }
                    if bound(function) && (*uncurried || !callee) =>
                {
                    if argument && !callee {
                        return Placement::Detach(position);
                    }
                    if is_record_projection(self.values, binding.value)
                        || matches!(original(binding.value), Some(ExpressionKind::Project { .. }))
                    {
                        return Placement::Projection;
                    }
                    return Placement::Keep;
                }
                Value::Call { function, arguments, uncurried, .. } => {
                    argument = self.stable(*function);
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
            };
            let Some(next) = next else { return Placement::Keep };
            position = *next;
        }

        Placement::Substitute(position)
    }
}
