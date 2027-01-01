use std::sync::Arc;

use functional::optimize::for_each_expression_child;
use functional::tree::{
    ArrayElement, BinaryOperator, EffectExpression, ExpressionId, ExpressionKind, Field, Global,
    GlobalId, Literal, LocalId, Origin, Parameter, RecordUpdate, Representation, Storage,
    SynthesizedEvidence, UnaryOperator,
};
use smol_str::SmolStr;

use crate::nbe::{
    Environment, Evaluator, InlineHint, KnownTerm, Lambda, LocalBinding, Receiver, Value, ValueId,
    direct_projection, direct_target, file, substitutable_projection,
};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn evaluate(&mut self, environment: &Environment, id: ExpressionId) -> Option<ValueId> {
        self.tick()?;
        let depth = self.depth;
        if depth >= 48 {
            return None;
        }

        self.depth = depth + 1;
        let result = self.expression(environment, id);
        self.depth = depth;
        result
    }

    fn only_projections(&self, storage: &Storage, body: ExpressionId, local: LocalId) -> bool {
        let mut pending = vec![(body, true)];
        let mut projected = false;
        while let Some((id, safe)) = pending.pop() {
            if self.tick().is_none() {
                return false;
            }

            let kind = &storage[id].kind;
            match kind {
                ExpressionKind::Local { parameter } if parameter.id == local => return false,
                ExpressionKind::Project { record, .. }
                    if safe
                        && matches!(&storage[*record].kind, ExpressionKind::Local { parameter } if parameter.id == local) =>
                {
                    projected = true;
                }
                ExpressionKind::Let { recursive: false, bindings, body } => {
                    pending.push((*body, safe));
                    pending.extend(bindings.iter().map(|binding| (binding.expression, true)));
                }
                _ => {
                    let safe = matches!(
                        kind,
                        ExpressionKind::Binary { .. }
                            | ExpressionKind::Unary { .. }
                            | ExpressionKind::Record { .. }
                            | ExpressionKind::Project { .. }
                    );
                    for_each_expression_child(kind, |child| pending.push((child, safe)));
                }
            }
        }

        projected
    }

    fn local_origin(&self, environment: &Environment, origin: Option<Origin>) -> Option<Origin> {
        let enclosing = self.call_origin;
        if environment.module.is_some() || (environment.unfolded && enclosing.is_some()) {
            return enclosing;
        }

        origin.or(enclosing)
    }

    fn callee(&mut self, environment: &Environment, head: ExpressionId) -> Option<ValueId> {
        let function = self.evaluate(environment, head)?;
        let storage = self.storage(environment.module.as_deref());

        if let ExpressionKind::Global { global } = &storage[head].kind {
            let source =
                environment.module.as_ref().map_or(self.context.file_id, |module| module.file_id);
            if file(global.id) != source {
                self.qualified.push(function);
            }
        } else if let Value::Global { global } = &self.values[function]
            && direct_projection(storage, head)
            && self.changes_receiver(global, Receiver::Record)
        {
            return None;
        }

        Some(function)
    }

    fn expression(&mut self, environment: &Environment, id: ExpressionId) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());
        let input = environment.module.is_none() && environment.bindings.is_empty();
        let expression = &storage[id].kind;

        let term = match expression {
            ExpressionKind::Global { global } => Value::Global { global: Global::clone(global) },
            ExpressionKind::Local { parameter } => {
                if let Some((_, value)) =
                    environment.bindings.iter().rev().find(|(key, _)| *key == parameter.id)
                {
                    if let Value::Local { parameter: local, origin: None } = &self.values[*value]
                        && environment.module.is_none()
                        && !environment.unfolded
                    {
                        return Some(self.values.alloc(Value::Local {
                            parameter: Parameter::clone(local),
                            origin: storage[id].origin,
                        }));
                    }

                    return Some(*value);
                }

                if environment.module.is_some() {
                    return None;
                }

                Value::Local {
                    parameter: Parameter::clone(parameter),
                    origin: self.local_origin(environment, storage[id].origin),
                }
            }
            ExpressionKind::Literal { literal: Literal::Integer(i) }
                if i32::try_from(*i).is_err() =>
            {
                return None;
            }
            ExpressionKind::Literal { literal } => Value::Literal {
                literal: Literal::clone(literal),
                origin: self.local_origin(environment, storage[id].origin),
            },
            ExpressionKind::TrivialEvidence => Value::Trivial,
            ExpressionKind::SynthesizedEvidence { evidence } => {
                Value::Evidence { evidence: SynthesizedEvidence::clone(evidence) }
            }
            ExpressionKind::Abstraction { parameters, body, implicit } => Value::Closure {
                environment: Environment::clone(environment),
                patterns: Arc::clone(parameters),
                offset: 0,
                body: *body,
                kind: if *implicit { Lambda::Implicit } else { Lambda::Curried },
            },
            ExpressionKind::UncurriedAbstraction { parameters, body } => Value::Closure {
                environment: Environment::clone(environment),
                patterns: Arc::clone(parameters),
                offset: 0,
                body: *body,
                kind: Lambda::Uncurried,
            },
            ExpressionKind::Application { synthetic, .. }
            | ExpressionKind::UncurriedApplication { synthetic, .. } => {
                let mut head = id;
                let mut spine = [id; 16];
                let mut start = spine.len();
                let uncurried = matches!(expression, ExpressionKind::UncurriedApplication { .. });
                while let ExpressionKind::Application { function, arguments, .. }
                | ExpressionKind::UncurriedApplication { function, arguments, .. } =
                    &storage[head].kind
                {
                    if arguments.len() > start
                        || matches!(storage[head].kind, ExpressionKind::UncurriedApplication { .. })
                            != uncurried
                    {
                        break;
                    }

                    self.tick()?;
                    let end = start;
                    start -= arguments.len();
                    spine.get_mut(start..end)?.copy_from_slice(arguments);
                    head = *function;
                    if uncurried {
                        break;
                    }
                }
                if head == id {
                    return None;
                }

                let function = self.callee(environment, head)?;
                if self.adapts_record_field(function) {
                    let target = direct_target(storage, head)?;
                    if !matches!(storage[target].kind, ExpressionKind::Application { .. }) {
                        return None;
                    }
                }

                if self.is_record_projection(function) && !direct_projection(storage, head) {
                    return None;
                }

                let arguments = spine.get(start..)?;
                let mut values = Vec::with_capacity(arguments.len());

                for &argument in arguments {
                    let value = if input && !self.specialize_builders && !self.specialize_workers {
                        self.argument(environment, argument)?
                    } else {
                        self.evaluate(environment, argument)?
                    };
                    if matches!(storage[head].kind, ExpressionKind::Abstraction { .. })
                        && substitutable_projection(storage, argument)
                        && (self.is_record_projection(value)
                            || matches!(&self.values[value], Value::Original { .. }))
                    {
                        values.push(self.values.alloc(Value::DirectProjection { value }));
                    } else {
                        values.push(value);
                    }
                }

                let enclosing = self.call_origin;
                self.call_origin = self.local_origin(environment, storage[id].origin);
                let result = self.apply(function, values, uncurried, *synthetic);
                self.call_origin = enclosing;

                return result;
            }
            ExpressionKind::Project { record, field } => {
                let record = self.evaluate(environment, *record)?;
                return self.project(record, field);
            }
            ExpressionKind::Record { fields } => {
                let fields = fields.iter().map(|field| {
                    let value = self.evaluate(environment, field.expression)?;
                    Some((Field::clone(&field.field), value))
                });

                Value::Record { fields: fields.collect::<Option<_>>()? }
            }
            ExpressionKind::Construct { constructor, arguments } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.evaluate(environment, *argument))
                    .collect::<Option<_>>()?;
                Value::Construct {
                    constructor: Global::clone(storage.constructor_global(*constructor)),
                    arguments,
                }
            }
            ExpressionKind::Array { elements } => Value::Array {
                items: elements
                    .iter()
                    .map(|argument| self.evaluate(environment, *argument))
                    .collect::<Option<_>>()?,
            },
            ExpressionKind::ArrayConcatenation { elements } => {
                let mut items = Vec::new();
                for element in elements.iter() {
                    let item = self.evaluate(environment, element.expression())?;
                    match element {
                        ArrayElement::Value(_) => items.push(item),
                        ArrayElement::Spread(_) => {
                            let Value::Array { items: values } = &self.values[item] else {
                                return None;
                            };
                            items.extend(values.iter().copied());
                        }
                    }
                }
                return Some(self.alloc_reduced(Value::Array { items }));
            }
            ExpressionKind::RecordUpdate { record, updates } => {
                let record = self.evaluate(environment, *record)?;
                if let [RecordUpdate::Write { field, expression }] = updates.as_ref()
                    && matches!(&self.values[record], Value::Local { .. })
                {
                    let value = self.evaluate(environment, *expression)?;
                    return Some(self.values.alloc(Value::Write {
                        record,
                        field: Field::clone(field),
                        value,
                    }));
                }

                let empty =
                    matches!(&self.values[record], Value::Record { fields } if fields.is_empty());
                if empty || matches!(&self.values[record], Value::Global { .. }) {
                    let base = (!empty).then_some(record);
                    let fields = updates.iter().map(|update| {
                        let RecordUpdate::Leaf { field, expression } = update else { return None };
                        let value = self.evaluate(environment, *expression)?;
                        Some((Field::clone(field), value))
                    });

                    let fields = fields.collect::<Option<_>>()?;
                    return Some(self.values.alloc(Value::Update { base, fields }));
                }

                let Value::Record { fields } = &self.values[record] else { return None };
                if !self.stable(record) {
                    return None;
                }

                let mut fields = fields.clone();
                for update in updates.iter() {
                    let RecordUpdate::Leaf { field, expression } = update else { return None };
                    let value = self.evaluate(environment, *expression)?;
                    if !self.stable(value) {
                        return None;
                    }

                    let (_, old) =
                        fields.iter_mut().rev().find(|(f, _)| f.identity == field.identity)?;
                    *old = value;
                }
                return Some(self.alloc_reduced(Value::Record { fields }));
            }
            ExpressionKind::Index { value, index } => {
                let array = self.evaluate(environment, *value)?;
                let index = self.evaluate(environment, *index)?;
                if let Value::Literal { literal: Literal::Integer(i), .. } = &self.values[index]
                    && let Some(items) = self.array_items(array)
                    && let Some(&element) = items.get(*i as usize)
                    && (matches!(self.values[array], Value::Array { .. })
                        || matches!(self.values[element], Value::Literal { .. }))
                {
                    return Some(self.reduce(element));
                }

                Value::Index { array, index }
            }
            ExpressionKind::Binary { operator, left, right } => {
                let left = self.evaluate(environment, *left)?;
                if matches!(
                    (operator, &self.values[left]),
                    (
                        BinaryOperator::BooleanAnd,
                        Value::Literal { literal: Literal::Boolean(false), .. }
                    ) | (
                        BinaryOperator::BooleanOr,
                        Value::Literal { literal: Literal::Boolean(true), .. }
                    )
                ) {
                    return Some(self.reduce(left));
                }
                let right = self.evaluate(environment, *right)?;
                return Some(self.binary(*operator, left, right));
            }
            ExpressionKind::Unary { operator, value } => {
                let value = self.evaluate(environment, *value)?;
                return Some(self.unary(*operator, value));
            }
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                let test = self.evaluate(environment, *condition)?;
                if let Value::Literal { literal: Literal::Boolean(result), .. } = &self.values[test]
                {
                    let branch = if *result { *then } else { *else_ };
                    let value = self.evaluate(environment, branch)?;
                    return Some(self.reduce(value));
                }

                let yes = self.evaluate(environment, *then)?;
                let no = self.evaluate(environment, *else_)?;
                match (&self.values[yes], &self.values[no]) {
                    (
                        Value::Literal { literal: Literal::Boolean(true), .. },
                        Value::Literal { literal: Literal::Boolean(false), .. },
                    ) => return Some(self.reduce(test)),
                    (
                        Value::Literal { literal: Literal::Boolean(false), .. },
                        Value::Literal { literal: Literal::Boolean(true), .. },
                    ) => {
                        let value = self.unary(UnaryOperator::BooleanNot, test);
                        return Some(self.reduce(value));
                    }
                    _ => Value::Branch { condition: test, then: yes, else_: no },
                }
            }
            ExpressionKind::Let { recursive: true, bindings, body } => {
                let [binding] = bindings.as_ref() else { return None };
                if !matches!(
                    storage[binding.expression].kind,
                    ExpressionKind::Abstraction { .. }
                        | ExpressionKind::UncurriedAbstraction { .. }
                ) {
                    return None;
                }

                let specializable =
                    environment.bindings.iter().any(|(_, value)| match &self.values[*value] {
                        Value::Closure { .. } => self.specialize_workers,
                        Value::Saved { inner, .. } => {
                            matches!(&self.values[*inner], Value::Closure { .. })
                        }
                        Value::Global {
                            global: Global { id: GlobalId::Instance(instance), .. },
                        } => self.context.functional_core.known_instances.contains_key(instance),
                        _ => false,
                    });
                if !specializable && !self.reify_method && self.ordering.is_none() {
                    return None;
                }

                let mut inner = environment.nested(1);
                for (_, value) in &mut inner.bindings {
                    if let Value::Saved { original, .. } = &self.values[*value]
                        && let Value::Original { expression: id } = &self.values[*original]
                        && matches!(&self.context.storage[*id].kind, ExpressionKind::Construct { arguments, .. } if arguments.is_empty())
                    {
                        *value = *original;
                    }
                }

                let parameter = &binding.parameter;
                let worker =
                    self.fresh(SmolStr::clone(&parameter.name), parameter.representation)?;
                inner.bindings.push((
                    parameter.id,
                    self.values
                        .alloc(Value::Local { parameter: Parameter::clone(&worker), origin: None }),
                ));

                let binding = LocalBinding {
                    parameter: worker,
                    value: self.evaluate(&inner, binding.expression)?,
                    origin: self.local_origin(environment, binding.origin),
                };
                Value::Recursive { binding, body: self.evaluate(&inner, *body)? }
            }
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let mut inner = environment.nested(bindings.len());
                let mut lets = Vec::new();
                for binding in bindings.iter() {
                    let parameter = &binding.parameter;
                    let mut value = self.evaluate(&inner, binding.expression)?;
                    let origin = self.local_origin(environment, binding.origin);

                    if let ExpressionKind::Global { global } = &storage[binding.expression].kind
                        && file(global.id) != self.context.file_id
                    {
                        let local = self.capture(
                            value,
                            &parameter.name,
                            parameter.representation,
                            origin,
                            &mut lets,
                        )?;
                        inner.bindings.push((parameter.id, local));
                        continue;
                    }

                    if self.propagate_facts
                        && bindings.len() == 1
                        && let Value::Record { fields } = &self.values[value]
                        && !self.stable(value)
                        && fields.iter().all(|(field, _)| field.name != "__proto__")
                        && self.only_projections(storage, *body, parameter.id)
                    {
                        let mut fields = fields.clone();
                        self.strict_fields(&mut fields, origin, &mut lets)?;
                        value = self.values.alloc(Value::Record { fields });
                        self.split_fields = true;
                    }

                    if !environment.unfolded
                        && self.is_record_projection(value)
                        && !self.detached.contains(&parameter.id)
                        && substitutable_projection(storage, binding.expression)
                    {
                        value = self.values.alloc(Value::DirectProjection { value });
                    }

                    let value = self.strict(
                        value,
                        &parameter.name,
                        parameter.representation,
                        origin,
                        &mut lets,
                    )?;

                    if !environment.unfolded && self.detached.contains(&parameter.id) {
                        self.detach_callback(value);
                    }

                    inner.bindings.push((parameter.id, value));
                }

                let body = self.evaluate(&inner, *body)?;
                return Some(self.wrap(lets, body));
            }
            ExpressionKind::LetPattern { pattern, value, body } => {
                let mut inner = environment.nested(1);
                let mut lets = Vec::new();
                let value = self.evaluate(environment, *value)?;
                let scrutinee = self.strict(
                    value,
                    "value",
                    Representation::Uniform,
                    self.local_origin(environment, storage[id].origin),
                    &mut lets,
                )?;

                if !self.match_pattern(storage, &mut inner.bindings, *pattern, scrutinee)? {
                    return None;
                }

                let body = self.evaluate(&inner, *body)?;
                let result = self.wrap(lets, body);
                return Some(self.reduce(result));
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                return self.case(environment, scrutinees, alternatives);
            }
            ExpressionKind::Effect { effect: EffectExpression::Pure(value) } => {
                Value::Pure { value: self.evaluate(environment, *value)? }
            }
            ExpressionKind::Effect {
                effect: EffectExpression::Bind { action, parameter, body },
            } => {
                let action = self.evaluate(environment, *action)?;
                let fresh =
                    self.fresh(SmolStr::clone(&parameter.name), parameter.representation)?;
                let mut inner = environment.nested(1);
                let bound = self
                    .values
                    .alloc(Value::Local { parameter: Parameter::clone(&fresh), origin: None });
                inner.bindings.push((parameter.id, bound));

                let level = self.level;
                self.level = level + 1;
                let result = self.evaluate(&inner, *body);
                self.level = level;

                let result = result?;
                if let Value::Pure { value } = &self.values[result]
                    && let Value::Local { parameter: local, .. } = &self.values[*value]
                    && local.id == fresh.id
                {
                    return Some(self.reduce(action));
                }

                Value::Bind {
                    action,
                    parameter: fresh,
                    body: result,
                    origin: self.local_origin(environment, storage[id].origin),
                }
            }
            ExpressionKind::Effect {
                effect: EffectExpression::UncurriedApplication { function, arguments },
            } if !input => {
                let function = self.callee(environment, *function)?;
                let arguments = arguments
                    .iter()
                    .map(|id| self.evaluate(environment, *id))
                    .collect::<Option<_>>()?;

                Value::EffectCall {
                    function,
                    arguments,
                    origin: self.local_origin(environment, storage[id].origin),
                }
            }
            _ if input => Value::Original { expression: id },
            _ => return None,
        };

        Some(self.values.alloc(term))
    }

    fn argument(&mut self, environment: &Environment, id: ExpressionId) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());
        let kind = &storage[id].kind;
        match kind {
            ExpressionKind::Local { .. }
            | ExpressionKind::Global { .. }
            | ExpressionKind::Literal { .. }
            | ExpressionKind::SynthesizedEvidence { .. }
            | ExpressionKind::TrivialEvidence => self.evaluate(environment, id),
            ExpressionKind::Application { function, arguments, .. }
                if arguments.len() == 1
                    && self
                        .context
                        .known_term(*function)
                        .and_then(KnownTerm::function_adapter)
                        .is_some() =>
            {
                self.evaluate(environment, id)
            }
            ExpressionKind::Application { arguments, synthetic: false, .. }
                if arguments.last().is_some_and(|&last| {
                    matches!(storage[last].kind, ExpressionKind::Abstraction { .. })
                }) =>
            {
                let original = self.values.alloc(Value::Original { expression: id });
                let reductions = self.reductions;
                let callbacks = self.callbacks;
                let forced = self.forced;
                let preferred = self.preferred;
                let simplified = self.simplified_match;
                let expanded = self.expanded_match;

                let value = self.evaluate(environment, id);
                self.reductions = reductions;
                self.callbacks = callbacks;
                self.preferred = preferred;

                if let Some(value) = value
                    && matches!(&self.values[value], Value::Closure { offset: 0, .. })
                {
                    return Some(self.values.alloc(Value::Saved { original, inner: value }));
                }

                self.forced = forced;
                self.simplified_match = simplified;
                self.expanded_match = expanded;
                Some(original)
            }
            ExpressionKind::Construct { .. }
            | ExpressionKind::Array { .. }
            | ExpressionKind::Record { .. }
            | ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Application { synthetic: true, .. }
            | ExpressionKind::UncurriedApplication { synthetic: true, .. } => {
                let original = self.values.alloc(Value::Original { expression: id });
                let reductions = self.reductions;
                let preferred = self.preferred;
                let value = self.evaluate(environment, id);
                self.preferred = preferred;

                if let Some(value) = value {
                    if self.stable(value) {
                        self.reductions = reductions;
                        let value = match &self.values[value] {
                            Value::Saved { inner, .. }
                            | Value::Method { hint: InlineHint::Explicit(0), member: inner } => {
                                *inner
                            }
                            _ => value,
                        };
                        return Some(self.values.alloc(Value::Saved { original, inner: value }));
                    }

                    if self.values[value].dictionary().is_some() {
                        return Some(value);
                    }
                }

                self.reductions = reductions;
                Some(original)
            }
            _ => Some(self.values.alloc(Value::Original { expression: id })),
        }
    }
}
