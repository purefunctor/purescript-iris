use std::rc::Rc;
use std::sync::Arc;

use smol_str::SmolStr;

use crate::tree::{
    ArrayElement, BinaryOperator, EffectExpression, ExpressionId, ExpressionKind, Field, Global,
    GlobalId, Literal, Origin, Parameter, RecordUpdate, Representation, SynthesizedEvidence,
    UnaryOperator,
};

use super::{
    Environment, Evaluator, InlineHint, KnownTerm, Lambda, LocalBinding, Receiver, SharedValue,
    Value, direct_projection, substitutable_projection,
};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    pub fn evaluate(&self, environment: &Environment, id: ExpressionId) -> Option<SharedValue> {
        self.tick()?;
        let depth = self.depth.get();
        if depth >= 48 {
            return None;
        }

        self.depth.set(depth + 1);
        let result = self.expression(environment, id);
        self.depth.set(depth);
        result
    }

    fn local_origin(&self, environment: &Environment, origin: Option<Origin>) -> Option<Origin> {
        let enclosing = self.call_origin.get();
        if environment.module.is_some() || (environment.unfolded && enclosing.is_some()) {
            return enclosing;
        }

        origin.or(enclosing)
    }

    fn callee(&self, environment: &Environment, head: ExpressionId) -> Option<SharedValue> {
        let function = self.evaluate(environment, head)?;
        let storage = self.storage(environment);

        if let ExpressionKind::Global { global } = &storage[head].kind {
            let source =
                environment.module.as_ref().map_or(self.context.file_id, |module| module.file_id);
            if super::file(global.id) != source {
                self.qualified.borrow_mut().push(Rc::clone(&function));
            }
        } else if let Value::Global(global) = function.as_ref()
            && direct_projection(storage, head)
            && self.changes_receiver(global, Receiver::Record)
        {
            return None;
        }

        Some(function)
    }

    fn expression(&self, environment: &Environment, id: ExpressionId) -> Option<SharedValue> {
        let storage = self.storage(environment);
        let input = environment.module.is_none() && environment.bindings.is_empty();
        let expression = &storage[id].kind;

        let term = match expression {
            ExpressionKind::Global { global } => Value::Global(Global::clone(global)),
            ExpressionKind::Local { parameter } => {
                if let Some((_, value)) =
                    environment.bindings.iter().rev().find(|(key, _)| *key == parameter.id)
                {
                    if let Value::Local(local, None) = value.as_ref()
                        && environment.module.is_none()
                        && !environment.unfolded
                    {
                        return Some(Rc::new(Value::Local(
                            Parameter::clone(local),
                            storage[id].origin,
                        )));
                    }

                    return Some(Rc::clone(value));
                }

                if environment.module.is_some() {
                    return None;
                }

                Value::Local(
                    Parameter::clone(parameter),
                    self.local_origin(environment, storage[id].origin),
                )
            }
            ExpressionKind::Literal { literal: Literal::Integer(i) }
                if i32::try_from(*i).is_err() =>
            {
                return None;
            }
            ExpressionKind::Literal { literal } => Value::Literal(
                Literal::clone(literal),
                self.local_origin(environment, storage[id].origin),
            ),
            ExpressionKind::TrivialEvidence => Value::Trivial,
            ExpressionKind::SynthesizedEvidence { evidence } => {
                Value::Evidence(SynthesizedEvidence::clone(evidence))
            }
            ExpressionKind::Abstraction { parameters, body, implicit } => Value::Closure(
                Environment::clone(environment),
                Arc::clone(parameters),
                0,
                *body,
                if *implicit { Lambda::Implicit } else { Lambda::Curried },
            ),
            ExpressionKind::UncurriedAbstraction { parameters, body } => Value::Closure(
                Environment::clone(environment),
                Arc::clone(parameters),
                0,
                *body,
                Lambda::Uncurried,
            ),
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
                if self.adapts_record_field(&function) {
                    let target = super::direct_target(storage, head)?;
                    if !matches!(storage[target].kind, ExpressionKind::Application { .. }) {
                        return None;
                    }
                }

                if function.is_record_projection() && !direct_projection(storage, head) {
                    return None;
                }

                let arguments = spine.get(start..)?;
                let mut values = Vec::with_capacity(arguments.len());

                for &argument in arguments {
                    let value = if input && !self.specialize_builders {
                        self.argument(environment, argument)?
                    } else {
                        self.evaluate(environment, argument)?
                    };
                    if matches!(storage[head].kind, ExpressionKind::Abstraction { .. })
                        && substitutable_projection(storage, argument)
                        && (value.is_record_projection()
                            || matches!(value.as_ref(), Value::Original(_)))
                    {
                        values.push(Rc::new(Value::DirectProjection(value)));
                    } else {
                        values.push(value);
                    }
                }

                let enclosing =
                    self.call_origin.replace(self.local_origin(environment, storage[id].origin));
                let result = self.apply(function, values, uncurried, *synthetic);
                self.call_origin.set(enclosing);

                return result;
            }
            ExpressionKind::Project { record, field } => {
                return self.project(self.evaluate(environment, *record)?, field);
            }
            ExpressionKind::Record { fields } => {
                let fields = fields.iter().map(|field| {
                    let value = self.evaluate(environment, field.expression)?;
                    Some((Field::clone(&field.field), value))
                });

                Value::Record(fields.collect::<Option<_>>()?)
            }
            ExpressionKind::Construct { constructor, arguments } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.evaluate(environment, *argument))
                    .collect::<Option<_>>()?;
                Value::Construct(Global::clone(storage.constructor_global(*constructor)), arguments)
            }
            ExpressionKind::Array { elements } => Value::Array(
                elements
                    .iter()
                    .map(|argument| self.evaluate(environment, *argument))
                    .collect::<Option<_>>()?,
            ),
            ExpressionKind::ArrayConcatenation { elements } => {
                let mut items = Vec::new();
                for element in elements.iter() {
                    let item = self.evaluate(environment, element.expression())?;
                    match element {
                        ArrayElement::Value(_) => items.push(item),
                        ArrayElement::Spread(_) => {
                            let Value::Array(values) = item.as_ref() else { return None };
                            items.extend(values.iter().cloned());
                        }
                    }
                }
                return Some(self.reduce(Rc::new(Value::Array(items))));
            }
            ExpressionKind::RecordUpdate { record, updates } => {
                let record = self.evaluate(environment, *record)?;
                if let [RecordUpdate::Write { field, expression }] = updates.as_ref()
                    && matches!(record.as_ref(), Value::Local(..))
                {
                    let value = self.evaluate(environment, *expression)?;
                    return Some(Rc::new(Value::Write(record, Field::clone(field), value)));
                }

                let empty = matches!(record.as_ref(), Value::Record(fields) if fields.is_empty());
                if empty || matches!(record.as_ref(), Value::Global(_)) {
                    let base = (!empty).then_some(record);
                    let fields = updates.iter().map(|update| {
                        let RecordUpdate::Leaf { field, expression } = update else { return None };
                        let value = self.evaluate(environment, *expression)?;
                        Some((Field::clone(field), value))
                    });

                    return Some(Rc::new(Value::Update(base, fields.collect::<Option<_>>()?)));
                }

                let Value::Record(fields) = record.as_ref() else { return None };
                if !self.stable(&record) {
                    return None;
                }

                let mut fields = fields.clone();
                for update in updates.iter() {
                    let RecordUpdate::Leaf { field, expression } = update else { return None };
                    let value = self.evaluate(environment, *expression)?;
                    if !self.stable(&value) {
                        return None;
                    }

                    let (_, old) =
                        fields.iter_mut().rev().find(|(f, _)| f.identity == field.identity)?;
                    *old = value;
                }
                return Some(self.reduce(Rc::new(Value::Record(fields))));
            }
            ExpressionKind::Index { value, index } => {
                let array = self.evaluate(environment, *value)?;
                let index = self.evaluate(environment, *index)?;
                if let (Value::Array(values), Value::Literal(Literal::Integer(i), _)) =
                    (array.as_ref(), index.as_ref())
                    && self.stable(&array)
                    && let Some(element) = values.get(*i as usize)
                {
                    return Some(self.reduce(Rc::clone(element)));
                }
                Value::Index(array, index)
            }
            ExpressionKind::Binary { operator, left, right } => {
                let left = self.evaluate(environment, *left)?;
                if matches!(
                    (operator, left.as_ref()),
                    (BinaryOperator::BooleanAnd, Value::Literal(Literal::Boolean(false), _))
                        | (BinaryOperator::BooleanOr, Value::Literal(Literal::Boolean(true), _))
                ) {
                    return Some(self.reduce(left));
                }
                return Some(self.binary(*operator, left, self.evaluate(environment, *right)?));
            }
            ExpressionKind::Unary { operator, value } => {
                return Some(self.unary(*operator, self.evaluate(environment, *value)?));
            }
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                let test = self.evaluate(environment, *condition)?;
                if let Value::Literal(Literal::Boolean(result), _) = test.as_ref() {
                    let branch = if *result { *then } else { *else_ };
                    return Some(self.reduce(self.evaluate(environment, branch)?));
                }

                let yes = self.evaluate(environment, *then)?;
                let no = self.evaluate(environment, *else_)?;
                match (yes.as_ref(), no.as_ref()) {
                    (
                        Value::Literal(Literal::Boolean(true), _),
                        Value::Literal(Literal::Boolean(false), _),
                    ) => return Some(self.reduce(test)),
                    (
                        Value::Literal(Literal::Boolean(false), _),
                        Value::Literal(Literal::Boolean(true), _),
                    ) => {
                        return Some(self.reduce(self.unary(UnaryOperator::BooleanNot, test)));
                    }
                    _ => Value::Branch(test, yes, no),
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
                    environment.bindings.iter().any(|(_, value)| match value.as_ref() {
                        Value::Saved(_, inner) => matches!(inner.as_ref(), Value::Closure(..)),
                        Value::Global(Global { id: GlobalId::Instance(instance), .. }) => {
                            self.context.functional_core.known_instances.contains_key(instance)
                        }
                        _ => false,
                    });
                if !specializable && !self.reify_method && self.ordering.is_none() {
                    return None;
                }

                let mut inner = environment.nested(1);
                for (_, value) in &mut inner.bindings {
                    if let Value::Saved(original, _) = value.as_ref()
                        && let Value::Original(id) = original.as_ref()
                        && matches!(&self.context.storage[*id].kind, ExpressionKind::Construct { arguments, .. } if arguments.is_empty())
                    {
                        *value = Rc::clone(original);
                    }
                }

                let parameter = &binding.parameter;
                let worker =
                    self.fresh(SmolStr::clone(&parameter.name), parameter.representation)?;
                inner
                    .bindings
                    .push((parameter.id, Rc::new(Value::Local(Parameter::clone(&worker), None))));

                let binding = LocalBinding {
                    parameter: worker,
                    value: self.evaluate(&inner, binding.expression)?,
                    origin: self.local_origin(environment, binding.origin),
                };
                Value::Recursive(binding, self.evaluate(&inner, *body)?)
            }
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let mut inner = environment.nested(bindings.len());
                let mut lets = Vec::new();
                for binding in bindings.iter() {
                    let parameter = &binding.parameter;
                    let mut value = self.evaluate(&inner, binding.expression)?;
                    let origin = self.local_origin(environment, binding.origin);

                    if let ExpressionKind::Global { global } = &storage[binding.expression].kind
                        && super::file(global.id) != self.context.file_id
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

                    if !environment.unfolded
                        && value.is_record_projection()
                        && !self.detached.contains(&parameter.id)
                        && substitutable_projection(storage, binding.expression)
                    {
                        value = Rc::new(Value::DirectProjection(value));
                    }

                    let value = self.strict(
                        value,
                        &parameter.name,
                        parameter.representation,
                        origin,
                        &mut lets,
                    )?;

                    if !environment.unfolded && self.detached.contains(&parameter.id) {
                        self.detach_callback(&value);
                    }

                    inner.bindings.push((parameter.id, value));
                }

                let body = self.evaluate(&inner, *body)?;
                return Some(self.wrap(lets, body));
            }
            ExpressionKind::LetPattern { pattern, value, body } => {
                let mut inner = environment.nested(1);
                let mut lets = Vec::new();
                let scrutinee = self.strict(
                    self.evaluate(environment, *value)?,
                    "value",
                    Representation::Uniform,
                    self.local_origin(environment, storage[id].origin),
                    &mut lets,
                )?;

                if !self.match_pattern(storage, &mut inner.bindings, *pattern, &scrutinee)? {
                    return None;
                }

                return Some(self.reduce(self.wrap(lets, self.evaluate(&inner, *body)?)));
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                return self.case(environment, scrutinees, alternatives);
            }
            ExpressionKind::Effect { effect: EffectExpression::Pure(value) } => {
                Value::Pure(self.evaluate(environment, *value)?)
            }
            ExpressionKind::Effect {
                effect: EffectExpression::Bind { action, parameter, body },
            } => {
                let action = self.evaluate(environment, *action)?;
                let fresh =
                    self.fresh(SmolStr::clone(&parameter.name), parameter.representation)?;
                let mut inner = environment.nested(1);
                let bound = Rc::new(Value::Local(Parameter::clone(&fresh), None));
                inner.bindings.push((parameter.id, bound));

                let level = self.level.get();
                self.level.set(level + 1);
                let result = self.evaluate(&inner, *body);
                self.level.set(level);

                let result = result?;
                if let Value::Pure(value) = result.as_ref()
                    && let Value::Local(local, _) = value.as_ref()
                    && local.id == fresh.id
                {
                    return Some(self.reduce(action));
                }

                Value::Bind(
                    action,
                    fresh,
                    result,
                    self.local_origin(environment, storage[id].origin),
                )
            }
            ExpressionKind::Effect {
                effect: EffectExpression::UncurriedApplication { function, arguments },
            } if !input => {
                let function = self.callee(environment, *function)?;
                let arguments = arguments
                    .iter()
                    .map(|id| self.evaluate(environment, *id))
                    .collect::<Option<_>>()?;

                Value::EffectCall(
                    function,
                    arguments,
                    self.local_origin(environment, storage[id].origin),
                )
            }
            _ if input => Value::Original(id),
            _ => return None,
        };

        Some(Rc::new(term))
    }

    fn argument(&self, environment: &Environment, id: ExpressionId) -> Option<SharedValue> {
        let storage = self.storage(environment);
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
                let original = Rc::new(Value::Original(id));
                let reductions = self.reductions.get();
                let callbacks = self.callbacks.get();
                let forced = self.forced.get();
                let preferred = self.preferred.get();
                let simplified = self.simplified_match.get();
                let expanded = self.expanded_match.get();

                let value = self.evaluate(environment, id);
                self.reductions.set(reductions);
                self.callbacks.set(callbacks);
                self.preferred.set(preferred);

                if let Some(value) = value
                    && matches!(value.as_ref(), Value::Closure(_, _, 0, ..))
                {
                    return Some(Rc::new(Value::Saved(original, value)));
                }

                self.forced.set(forced);
                self.simplified_match.set(simplified);
                self.expanded_match.set(expanded);
                Some(original)
            }
            ExpressionKind::Construct { .. }
            | ExpressionKind::Array { .. }
            | ExpressionKind::Record { .. }
            | ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Application { synthetic: true, .. }
            | ExpressionKind::UncurriedApplication { synthetic: true, .. } => {
                let original = Rc::new(Value::Original(id));
                let reductions = self.reductions.get();
                let preferred = self.preferred.get();
                let value = self.evaluate(environment, id);
                self.preferred.set(preferred);

                if let Some(value) = value {
                    if self.stable(&value) {
                        self.reductions.set(reductions);
                        let value = match value.as_ref() {
                            Value::Saved(_, inner)
                            | Value::Method(InlineHint::Explicit(0), inner) => Rc::clone(inner),
                            _ => value,
                        };
                        return Some(Rc::new(Value::Saved(original, value)));
                    }

                    if value.dictionary().is_some() {
                        return Some(value);
                    }
                }

                self.reductions.set(reductions);
                Some(original)
            }
            _ => Some(Rc::new(Value::Original(id))),
        }
    }
}
