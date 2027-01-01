use functional::optimize::for_each_expression_child;
use functional::tree::{
    DeclarationKind, ExpressionId, ExpressionKind, FieldIdentity, Global, GlobalId, Literal,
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
    pub fn visible(&self, global: &Global) -> Option<()> {
        let id = file(global.id);
        if id == self.context.file_id {
            return Some(());
        }

        let module = self.module(id)?;
        let index = *self.definitions.indices.borrow().get(&global.id)?;
        let declaration = module.declarations.get(index)?;
        if declaration.exported {
            return Some(());
        }

        if !matches!(declaration.kind, DeclarationKind::Foreign { .. }) {
            return None;
        }

        match self.context.queries.foreign_binding(id, &declaration.global.item_name) {
            Ok(binding) if binding.stable => {
                self.definitions.foreign.borrow_mut().insert(global.id);
                Some(())
            }
            Ok(_) => None,
            Err(error) => {
                self.definitions.error.replace(Some(error));
                None
            }
        }
    }

    pub fn is_qualified(&self, value: ValueId) -> bool {
        self.candidate.qualified.contains(&value)
    }

    pub fn needs_detachment(&self, value: ValueId) -> bool {
        let Value::Global { global } = &self.values[value] else { return false };
        file(global.id) != self.context.file_id
            && !self.is_qualified(value)
            && self.changes_receiver(global, Receiver::Detached)
    }

    pub fn changes_receiver(&self, global: &Global, receiver: Receiver) -> bool {
        let mut id = global.id;
        for _ in self.depth..48 {
            let module = if file(id) == self.context.file_id {
                None
            } else {
                let Some(module) = self.module(file(id)) else { return true };
                Some(module)
            };
            let (declarations, storage) = match &module {
                Some(module) => (module.declarations.as_ref(), &module.storage),
                None => (self.definitions.local, &self.context.storage),
            };
            let indices = self.definitions.indices.borrow();
            let Some(declaration) = indices.get(&id).and_then(|&index| declarations.get(index))
            else {
                return true;
            };

            if id == global.id {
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
                        self.definitions.error.replace(Some(error));
                        true
                    }
                };
            }

            let DeclarationKind::Value(root) = declaration.kind else { return true };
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
        let (function, origin) = match &mut call {
            Value::Call { function, origin, .. } | Value::EffectCall { function, origin, .. } => {
                (function, *origin)
            }
            _ => return Some(call),
        };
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
        let (normal, cost) = match self.values[value] {
            Value::Method { hint, member } if hint != InlineHint::Explicit(usize::MAX) => {
                return self.quote(member, score, depth);
            }
            Value::Saved { original, .. } | Value::DirectProjection { value: original } => {
                return self.quote(original, score, depth);
            }
            Value::Original { expression: id } => {
                let original = cost(&self.context.storage, id, COST_LIMIT);
                score.structure += original.structure;
                score.text += original.text;
                return Some(value);
            }
            Value::Global { ref global } => {
                self.visible(global)?;
                score.globals.push(global.id);
                score.structure += 1;
                return Some(value);
            }
            Value::Local { ref parameter, origin } => {
                *self.scratch.uses.entry(parameter.id).or_default() += 1;
                score.structure += 1;
                return Some(
                    self.values.alloc(Value::Local { parameter: parameter.clone(), origin }),
                );
            }
            Value::Literal { ref literal, .. } => {
                score.add_literal(literal);
                return Some(value);
            }
            Value::Trivial | Value::Evidence { .. } => {
                score.structure += 1;
                return Some(value);
            }
            Value::Closure { kind, .. } => {
                let mut parameters = Vec::new();
                self.level += 1;
                let body =
                    self.instantiate(value, Inputs::Reflect { parameters: &mut parameters })?;
                let body = self.quote(body, score, depth)?;
                self.level -= 1;

                let size = 3 * parameters.len();
                (Value::Lambda { parameters, body, kind }, size)
            }
            Value::Recursive { ref binding, body } => {
                let callbacks = self.candidate.progress.callbacks;
                let mut binding = binding.clone();
                binding.value = self.quote(binding.value, score, depth)?;
                if !self.reify_method && self.candidate.progress.callbacks == callbacks {
                    return None;
                }

                if self.strategy == Strategy::Worker {
                    self.merge_worker(&binding.parameter, binding.value);
                }

                (Value::Recursive { binding, body: self.quote(body, score, depth)? }, 4)
            }
            Value::Let { ref binding, body } => {
                return self.place(binding.clone(), body, score, depth);
            }
            Value::BindWith { action, continuation, origin } => {
                let action = self.quote(action, score, depth)?;
                let continuation = self.quote(continuation, score, depth)?;
                let (parameter, body, cost) = match &self.values[continuation] {
                    Value::Original { expression: id }
                        if let Some((parameter, body)) = self.context.effect_lambda(*id) =>
                    {
                        (parameter, self.values.alloc(Value::Original { expression: body }), 1)
                    }
                    Value::Original { expression: id } => {
                        let lambda = &self.context.storage[*id];
                        let ExpressionKind::Abstraction { parameters, body, .. } = &lambda.kind
                        else {
                            return None;
                        };
                        let [pattern] = parameters.as_ref() else { return None };

                        let (parameter, pattern) = match &self.context.storage[*pattern].kind {
                            PatternKind::Named { parameter, pattern } => {
                                (Parameter::clone(parameter), *pattern)
                            }
                            _ => {
                                (self.fresh("bindValue".into(), Representation::Uniform)?, *pattern)
                            }
                        };

                        let body = Value::LetPattern {
                            pattern,
                            parameter: Parameter::clone(&parameter),
                            body: *body,
                            origin: lambda.origin,
                        };
                        (parameter, self.values.alloc(body), 1)
                    }
                    Value::Lambda { parameters, body, kind: Lambda::Curried } => {
                        let [parameter] = parameters.as_slice() else { return None };
                        (Parameter::clone(parameter), *body, 1)
                    }
                    Value::Global { .. } | Value::Local { .. } => {
                        let parameter = self.fresh("bindValue".into(), Representation::Uniform)?;
                        let value = self.reflect(&parameter);
                        let body = Value::Call {
                            function: continuation,
                            arguments: vec![value],
                            uncurried: false,
                            synthetic: false,
                            origin,
                        };

                        let body = self.detach_call(body)?;
                        (parameter, self.values.alloc(body), 4)
                    }
                    _ => return None,
                };

                (Value::Bind { action, parameter, body, origin }, cost)
            }
            Value::Bind { action, ref parameter, body, origin } => {
                let parameter = parameter.clone();
                let action = self.quote(action, score, depth)?;
                let level = self.level;
                self.level = level + 1;
                let body = self.quote(body, score, depth)?;
                self.level = level;

                (Value::Bind { action, parameter, body, origin }, 4)
            }
            Value::Void { action: None, .. }
            | Value::Reflect { .. }
            | Value::Building { .. }
            | Value::Method { .. }
            | Value::Getter { .. }
            | Value::Primitive { .. }
            | Value::Lambda { .. }
            | Value::LetPattern { .. } => {
                return None;
            }
            ref residual => {
                let mut normal = residual.clone();
                if let Value::Construct { constructor, .. } = &normal {
                    self.visible(constructor)?;
                }

                let mut visit = |id: &mut ValueId| {
                    *id = self.quote(*id, score, depth)?;
                    Some(())
                };

                let size = match &mut normal {
                    Value::Call { function, arguments, uncurried, synthetic, .. } => {
                        visit(function)?;
                        arguments.iter_mut().try_for_each(visit)?;
                        if *uncurried && !*synthetic { 1 } else { arguments.len().max(1) * 2 }
                    }
                    Value::EffectCall { function, arguments, .. } => {
                        visit(function)?;
                        arguments.iter_mut().try_for_each(visit)?;
                        3
                    }
                    Value::Construct { arguments, .. } => {
                        arguments.iter_mut().try_for_each(visit)?;
                        2
                    }
                    Value::Record { fields } | Value::Update { base: None, fields } => {
                        fields.iter_mut().map(|(_, field)| field).try_for_each(visit)?;
                        1 + fields.len() * 3
                    }
                    Value::Update { base: Some(base), fields } => {
                        visit(base)?;
                        fields.iter_mut().map(|(_, field)| field).try_for_each(visit)?;
                        1 + fields.len() * 3
                    }
                    Value::Write { record, value, .. } => {
                        visit(record)?;
                        visit(value)?;
                        3
                    }
                    Value::Array { items } => {
                        items.iter_mut().try_for_each(visit)?;
                        1
                    }
                    Value::Project { record, field } => {
                        visit(record)?;
                        1 + field.name.len() / 3
                    }
                    Value::Index { array: left, index: right }
                    | Value::Binary { left, right, .. } => {
                        visit(left)?;
                        visit(right)?;
                        1
                    }
                    Value::Branch { condition, then, else_ } => {
                        visit(condition)?;
                        visit(then)?;
                        visit(else_)?;
                        2
                    }
                    Value::Case { scrutinees, arms } => {
                        scrutinees
                            .iter_mut()
                            .chain(arms.iter_mut().map(|(_, body, _)| body))
                            .try_for_each(visit)?;
                        case_cost(arms.len())
                    }
                    Value::Unary { value, .. } => {
                        visit(value)?;
                        1
                    }
                    Value::Pure { value } => {
                        visit(value)?;
                        2
                    }
                    Value::Void { action: Some(value), .. } => {
                        visit(value)?;
                        3
                    }
                    _ => return None,
                };

                score.updates |= matches!(normal, Value::Update { .. });
                (self.detach_call(normal)?, size)
            }
        };

        score.structure += cost;
        Some(self.values.alloc(normal))
    }
}
