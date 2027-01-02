use std::ops::ControlFlow;
use std::sync::Arc;

use functional::tree::{
    ArrayElement, BinaryOperator, Binding, DeclarationKind, EffectExpression, ExpressionId,
    ExpressionKind, Field, FieldIdentity, Global, GlobalId, Guard, GuardedAlternative, InlineHint,
    Literal, LocalId, Origin, Parameter, PatternId, RecordUpdate, Representation, Storage,
    SynthesizedEvidence, UnaryOperator,
};

use crate::normalize::apply::Spine;
use crate::normalize::{Environment, Evaluator, Lambda, LocalBinding, Value, ValueId, file, known};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn evaluate(&mut self, environment: &Environment, id: ExpressionId) -> Option<ValueId> {
        self.enter()?;
        let checkpoint = self.progress;
        let result = self.expression(environment, id);
        self.depth -= 1;

        if result.is_none() {
            self.progress = checkpoint;
            if environment.module.is_none() && environment.bindings.is_empty() {
                return Some(self.values.alloc(Value::Original { expression: id }));
            }
        }

        result
    }

    fn local_origin(&self, environment: &Environment, origin: Option<Origin>) -> Option<Origin> {
        let enclosing = self.call_origin;
        if environment.module.is_some() || (environment.unfolded && enclosing.is_some()) {
            return enclosing;
        }

        origin.or(enclosing)
    }

    fn sequence(
        &mut self,
        environment: &Environment,
        expressions: &[ExpressionId],
    ) -> Option<Vec<ValueId>> {
        expressions.iter().map(|expression| self.evaluate(environment, *expression)).collect()
    }

    fn literal_reference(&mut self, global: &Global) -> Option<Literal> {
        let (environment, root, hint) = self.lookup(global)?;
        if matches!(hint, Some(InlineHint::Explicit(1..))) {
            return None;
        }

        let storage = self.storage(environment.module.as_deref());
        let ExpressionKind::Literal { literal } = &storage[root].kind else { return None };
        match literal {
            Literal::String(text) if text.as_utf16().len() > 32 => None,
            Literal::Integer(i) if i32::try_from(*i).is_err() => None,
            _ => Some(literal.clone()),
        }
    }

    fn expression(&mut self, environment: &Environment, id: ExpressionId) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());
        let input = environment.module.is_none() && environment.bindings.is_empty();
        let origin = storage[id].origin;
        let expression = &storage[id].kind;

        let term = match expression {
            ExpressionKind::Global { global } => {
                if let Some(literal) = self.literal_reference(global) {
                    let origin = self.local_origin(environment, origin);
                    return Some(self.alloc_reduced(Value::Literal { literal, origin }));
                }

                Value::Global { global: Global::clone(global) }
            }
            ExpressionKind::Local { parameter } => {
                return self.local(environment, parameter, origin);
            }
            ExpressionKind::Literal { literal: Literal::Integer(i) }
                if i32::try_from(*i).is_err() =>
            {
                return None;
            }
            ExpressionKind::Literal { literal } => Value::Literal {
                literal: Literal::clone(literal),
                origin: self.local_origin(environment, origin),
            },
            ExpressionKind::TrivialEvidence => Value::Trivial,
            ExpressionKind::SynthesizedEvidence { evidence } => {
                Value::Evidence { evidence: SynthesizedEvidence::clone(evidence) }
            }
            ExpressionKind::Abstraction { parameters, body, .. }
            | ExpressionKind::UncurriedAbstraction { parameters, body } => Value::Closure {
                environment: Environment::clone(environment),
                patterns: Arc::clone(parameters),
                offset: 0,
                body: *body,
                kind: match expression {
                    ExpressionKind::Abstraction { implicit: true, .. } => Lambda::Implicit,
                    ExpressionKind::Abstraction { .. } => Lambda::Curried,
                    _ => Lambda::Uncurried,
                },
            },
            ExpressionKind::Application { synthetic, .. } => {
                return self.application(environment, id, false, *synthetic);
            }
            ExpressionKind::UncurriedApplication { synthetic, .. } => {
                return self.application(environment, id, true, *synthetic);
            }
            ExpressionKind::Project { record, field } => {
                let record = self.evaluate(environment, *record)?;
                return self.project_member(record, field);
            }
            ExpressionKind::Record { fields } => {
                let fields = fields.iter().map(|field| {
                    let value = self.evaluate(environment, field.expression)?;
                    Some((Field::clone(&field.field), value))
                });

                Value::Record { fields: fields.collect::<Option<_>>()? }
            }
            ExpressionKind::RecordUpdate { record, updates } => {
                return self.update(environment, *record, updates);
            }
            ExpressionKind::Constructor { global } if !input => {
                let (declaration, _) = self.definitions.resolve(self.context, global.id)?;
                let DeclarationKind::Constructor { arity, .. } = declaration.kind else {
                    return None;
                };
                Value::Constructor { global: global.clone(), arity, arguments: Vec::new() }
            }
            ExpressionKind::Construct { constructor, arguments } => {
                let arguments = self.sequence(environment, arguments)?;
                let constructor = Global::clone(storage.constructor_global(*constructor));
                Value::Construct { constructor, arguments }
            }
            ExpressionKind::Array { elements } => {
                Value::Array { items: self.sequence(environment, elements)? }
            }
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
            ExpressionKind::Index { value, index } => {
                return self.index(environment, *value, *index);
            }
            ExpressionKind::Unary { operator, value } => {
                let value = self.evaluate(environment, *value)?;
                return Some(self.unary(*operator, value));
            }
            ExpressionKind::Binary { operator, left, right } => {
                let left = self.evaluate(environment, *left)?;
                if matches!(
                    (operator, self.values[left].boolean()),
                    (BinaryOperator::BooleanAnd, Some(false))
                        | (BinaryOperator::BooleanOr, Some(true))
                ) {
                    return Some(self.reduce(left));
                }

                let right = self.evaluate(environment, *right)?;
                return Some(self.binary(*operator, left, right));
            }
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                return self.if_then_else(environment, *condition, *then, *else_);
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                return self.case(environment, scrutinees, alternatives);
            }
            ExpressionKind::Guarded { alternatives } if !input => {
                return self.guarded(Some(environment), alternatives);
            }
            ExpressionKind::Let { recursive: true, bindings, body } => {
                let [binding] = bindings.as_ref() else { return None };
                return self.recursive(environment, binding, *body);
            }
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let mut inner = environment.nested(bindings.len());
                let mut lets = Vec::new();
                for binding in bindings.iter() {
                    let value = self.evaluate(&inner, binding.expression)?;
                    let value = self.bound(environment, binding, value, &mut lets)?;
                    inner.bindings.push((binding.parameter.id, value));
                }

                let body = self.evaluate(&inner, *body)?;
                return Some(self.wrap(lets, body));
            }
            ExpressionKind::LetPattern { pattern, value, body } => {
                return self.let_pattern(environment, *pattern, *value, *body, origin);
            }
            ExpressionKind::Effect { effect: EffectExpression::Pure(value) } => {
                Value::Pure { value: self.evaluate(environment, *value)? }
            }
            ExpressionKind::Effect {
                effect: EffectExpression::Bind { action, parameter, body },
            } => {
                return self.effect_bind(environment, *action, parameter, *body, origin);
            }
            ExpressionKind::Effect {
                effect: EffectExpression::UncurriedApplication { function, arguments },
            } if !input => {
                let function = self.evaluate(environment, *function)?;
                let arguments = self.sequence(environment, arguments)?;
                Value::EffectCall {
                    function,
                    arguments,
                    origin: self.local_origin(environment, origin),
                }
            }
            _ => return None,
        };

        Some(self.values.alloc(term))
    }

    fn index(
        &mut self,
        environment: &Environment,
        value: ExpressionId,
        index: ExpressionId,
    ) -> Option<ValueId> {
        let array = self.evaluate(environment, value)?;
        let index = self.evaluate(environment, index)?;
        if let Value::Literal { literal: Literal::Integer(i), .. } = &self.values[index]
            && let Some(items) = self.array_items(array)
            && let Some(&element) = items.get(*i as usize)
            && (matches!(self.values[array], Value::Array { .. })
                || matches!(self.values[element], Value::Literal { .. }))
        {
            return Some(self.reduce(element));
        }

        Some(self.values.alloc(Value::Index { array, index }))
    }

    fn if_then_else(
        &mut self,
        environment: &Environment,
        condition: ExpressionId,
        then: ExpressionId,
        else_: ExpressionId,
    ) -> Option<ValueId> {
        let condition = self.evaluate(environment, condition)?;
        if let Some(result) = self.values[condition].boolean() {
            let branch = if result { then } else { else_ };
            let value = self.evaluate(environment, branch)?;
            return Some(self.reduce(value));
        }

        let then = self.evaluate(environment, then)?;
        let else_ = self.evaluate(environment, else_)?;
        match (self.values[then].boolean(), self.values[else_].boolean()) {
            (Some(true), Some(false)) => Some(self.reduce(condition)),
            (Some(false), Some(true)) => {
                let value = self.unary(UnaryOperator::BooleanNot, condition);
                Some(self.reduce(value))
            }
            _ => Some(self.values.alloc(Value::Branch { condition, then, else_ })),
        }
    }

    fn let_pattern(
        &mut self,
        environment: &Environment,
        pattern: PatternId,
        value: ExpressionId,
        body: ExpressionId,
        origin: Option<Origin>,
    ) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());
        let mut inner = environment.nested(1);
        let mut lets = Vec::new();
        let binder = &storage[pattern].kind;
        let value = self.evaluate(environment, value)?;
        let origin = self.local_origin(environment, origin);
        let value = self.split_fields(storage, binder, value, origin, &mut lets)?;

        let scrutinee = self.strict(value, "value", Representation::Uniform, origin, &mut lets)?;

        self.match_pattern(storage, &mut inner.bindings, pattern, scrutinee).ok()?;

        let body = self.evaluate(&inner, body)?;
        let result = self.wrap(lets, body);
        Some(self.reduce(result))
    }

    fn effect_bind(
        &mut self,
        environment: &Environment,
        action: ExpressionId,
        parameter: &Parameter,
        body: ExpressionId,
        origin: Option<Origin>,
    ) -> Option<ValueId> {
        let action = self.evaluate(environment, action)?;
        let mut inner = environment.nested(1);
        let fresh = self.bind_fresh(&mut inner, parameter)?;

        let level = self.level;
        self.level = level + 1;
        let result = self.evaluate(&inner, body);
        self.level = level;

        let result = result?;
        if let Value::Pure { value } = &self.values[result]
            && let Value::Local { parameter: local, .. } = &self.values[*value]
            && local.id == fresh.id
        {
            return Some(self.reduce(action));
        }

        let origin = self.local_origin(environment, origin);
        Some(self.values.alloc(Value::Bind { action, parameter: fresh, body: result, origin }))
    }

    pub fn guarded(
        &mut self,
        environment: Option<&Environment>,
        alternatives: &[GuardedAlternative],
    ) -> Option<ValueId> {
        let mut branches = Vec::new();
        let body = self.guards(environment, alternatives, &mut branches)?.break_value()?;
        Some(self.finish_guards(branches, body))
    }

    pub fn finish_guards(&mut self, branches: Vec<(ValueId, ValueId)>, body: ValueId) -> ValueId {
        branches.into_iter().rev().fold(body, |else_, (condition, then)| {
            self.values.alloc(Value::Branch { condition, then, else_ })
        })
    }

    pub fn guards(
        &mut self,
        environment: Option<&Environment>,
        alternatives: &[GuardedAlternative],
        branches: &mut Vec<(ValueId, ValueId)>,
    ) -> Option<ControlFlow<ValueId>> {
        let storage = self.storage(environment.and_then(|env| env.module.as_deref()));
        let operand = |evaluator: &mut Evaluator<'_, '_, Q>, expression| match environment {
            Some(environment) => evaluator.evaluate(environment, expression),
            None => Some(evaluator.values.alloc(Value::Original { expression })),
        };

        for arm in alternatives {
            if branches.len() >= 32 {
                return None;
            }

            if let [Guard::Pattern { expression, pattern }] = arm.guards.as_ref() {
                let origin = self.call_origin;
                let body =
                    self.let_pattern(environment?, *pattern, *expression, arm.expression, origin)?;
                return Some(ControlFlow::Break(body));
            }

            let [Guard::Boolean(first), rest @ ..] = arm.guards.as_ref() else { return None };

            let mut condition = operand(self, *first)?;
            let known =
                self.values[condition].boolean().or_else(|| self.guard_value(storage, *first));
            if known == Some(false) {
                continue;
            }

            for guard in rest {
                let Guard::Boolean(test) = *guard else { return None };
                let right = operand(self, test)?;
                condition = self.binary(BinaryOperator::BooleanAnd, condition, right);
            }

            let body = operand(self, arm.expression)?;
            if rest.is_empty() && known == Some(true) {
                return Some(ControlFlow::Break(body));
            }

            branches.push((condition, body));
        }

        Some(ControlFlow::Continue(()))
    }

    fn guard_value(&mut self, storage: &Storage, test: ExpressionId) -> Option<bool> {
        match &storage[test].kind {
            ExpressionKind::Global { global } => {
                let value = self.unfold(global, 0)?;
                self.values[value].boolean()
            }
            ExpressionKind::Literal { literal: Literal::Boolean(value) } => Some(*value),
            _ => None,
        }
    }

    fn local(
        &mut self,
        environment: &Environment,
        parameter: &Parameter,
        origin: Option<Origin>,
    ) -> Option<ValueId> {
        let bound = environment.bindings.iter().rev().find(|(key, _)| *key == parameter.id);
        let Some(&(_, value)) = bound else {
            if environment.module.is_some() {
                return None;
            }

            let parameter = Parameter::clone(parameter);
            let origin = self.local_origin(environment, origin);
            return Some(self.values.alloc(Value::Local { parameter, origin }));
        };

        if let Value::Local { parameter, origin: None } = &self.values[value]
            && environment.module.is_none()
            && !environment.unfolded
        {
            let parameter = Parameter::clone(parameter);
            return Some(self.values.alloc(Value::Local { parameter, origin }));
        }

        Some(value)
    }

    fn application(
        &mut self,
        environment: &Environment,
        id: ExpressionId,
        uncurried: bool,
        synthetic: bool,
    ) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());

        const CAPACITY: usize = 16;
        let mut head = id;
        let mut spine = [id; CAPACITY];
        let mut start = spine.len();
        while let ExpressionKind::Application { function, arguments, .. }
        | ExpressionKind::UncurriedApplication { function, arguments, .. } =
            &storage[head].kind
        {
            let matching = uncurried
                == matches!(storage[head].kind, ExpressionKind::UncurriedApplication { .. });
            if arguments.len() > start || !matching {
                break;
            }

            self.scratch.tick()?;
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

        let curried = !uncurried && start > 0;
        let (function, dictionary) = self.application_head(environment, head, curried)?;

        let offset = start - usize::from(dictionary.is_some());
        let mut arguments = [function; CAPACITY];
        let arguments = arguments.get_mut(offset..)?;
        let (leading, slots) = arguments.split_at_mut(start - offset);
        if let (Some(dictionary), [slot]) = (dictionary, leading) {
            *slot = dictionary;
        }

        for (&argument, slot) in spine.get(start..)?.iter().zip(slots.iter_mut()) {
            let value = self.evaluate(environment, argument)?;
            *slot = if environment.module.is_none()
                && environment.bindings.is_empty()
                && matches!(self.values[value], Value::Closure { .. })
            {
                let original = self.values.alloc(Value::Original { expression: argument });
                self.values.alloc(Value::Saved { original, inner: value })
            } else {
                value
            };
        }

        let enclosing = self.call_origin;
        self.call_origin = self.local_origin(environment, storage[id].origin);
        let result = self.apply(function, Spine { arguments, uncurried, synthetic });
        self.call_origin = enclosing;

        result
    }

    fn application_head(
        &mut self,
        environment: &Environment,
        head: ExpressionId,
        curried: bool,
    ) -> Option<(ValueId, Option<ValueId>)> {
        let storage = self.storage(environment.module.as_deref());
        let ExpressionKind::Project { record, field } = &storage[head].kind else {
            return Some((self.evaluate(environment, head)?, None));
        };
        let FieldIdentity::Member(file, term) = field.identity else {
            return Some((self.evaluate(environment, head)?, None));
        };

        let field = Field::clone(field);
        let dictionary = self.evaluate(environment, *record)?;
        let instance = matches!(
            &self.values[known(self.values, dictionary)],
            Value::Global { global: Global { id: GlobalId::Instance(_), .. } }
        );
        if !curried || !instance {
            return Some((self.project_member(dictionary, &field)?, None));
        }

        let global = Global { id: GlobalId::Term(file, term), item_name: field.name };
        let accessor = self.values.alloc(Value::Global { global });
        Some((accessor, Some(dictionary)))
    }

    fn update(
        &mut self,
        environment: &Environment,
        record: ExpressionId,
        updates: &[RecordUpdate],
    ) -> Option<ValueId> {
        let record = self.evaluate(environment, record)?;
        if let [RecordUpdate::Write { field, expression }] = updates
            && matches!(&self.values[record], Value::Local { .. })
        {
            let value = self.evaluate(environment, *expression)?;
            let field = Field::clone(field);
            return Some(self.values.alloc(Value::Write { record, field, value }));
        }

        let base = match &self.values[record] {
            Value::Record { fields } if fields.is_empty() => None,
            Value::Global { .. } => Some(record),
            Value::Record { fields } if self.stable(record) => {
                let mut fields = fields.clone();
                for update in updates {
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
            _ => return None,
        };

        let fields = updates.iter().map(|update| {
            let RecordUpdate::Leaf { field, expression } = update else { return None };
            let value = self.evaluate(environment, *expression)?;
            Some((Field::clone(field), value))
        });

        let fields = fields.collect::<Option<_>>()?;
        Some(self.values.alloc(Value::Update { base, fields }))
    }

    fn recursive(
        &mut self,
        environment: &Environment,
        binding: &Binding,
        body: ExpressionId,
    ) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());
        if !matches!(
            storage[binding.expression].kind,
            ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. }
        ) {
            return None;
        }

        let mut inner = environment.nested(1);
        self.prepare_captures(&mut inner);
        if !self.can_specialize(&inner) {
            return None;
        }

        let binding = LocalBinding {
            parameter: self.bind_fresh(&mut inner, &binding.parameter)?,
            value: self.evaluate(&inner, binding.expression)?,
            origin: self.local_origin(environment, binding.origin),
        };
        let body = self.evaluate(&inner, body)?;
        Some(self.values.alloc(Value::Recursive { binding, body }))
    }

    pub fn can_specialize(&self, environment: &Environment) -> bool {
        let specializes = |&(_, value): &(LocalId, ValueId)| match &self.values[value] {
            Value::Closure { .. } | Value::Primitive { .. } => true,
            Value::Saved { inner, .. } => {
                matches!(self.values[*inner], Value::Closure { .. } | Value::Primitive { .. })
            }
            Value::Global { global: Global { id: GlobalId::Instance(instance), .. } } => {
                self.context.functional_core.known_instances.contains_key(instance)
            }
            _ => false,
        };

        self.specialization.is_some() || environment.bindings.iter().any(specializes)
    }

    fn prepare_captures(&mut self, environment: &mut Environment) {
        for (_, value) in &mut environment.bindings {
            if let Value::Saved { original, .. } = &self.values[*value]
                && let Value::Original { expression } = &self.values[*original]
                && matches!(&self.context.builder.storage[*expression].kind, ExpressionKind::Construct { arguments, .. } if arguments.is_empty())
            {
                *value = *original;
            }

            if self.progress.forced
                && let Value::Global { global } = &self.values[*value]
                && let GlobalId::Term(file, _) = global.id
                && file == self.context.file_id
                && let Some((source, root, None)) = self.lookup(&global.clone())
                && matches!(
                    self.context.builder.storage[root].kind,
                    ExpressionKind::Abstraction { .. }
                )
                && let Some(inner) = self.evaluate(&source, root)
            {
                *value = self.values.alloc(Value::Saved { original: *value, inner });
            }
        }
    }

    fn bound(
        &mut self,
        environment: &Environment,
        binding: &Binding,
        value: ValueId,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());
        let Parameter { name, representation, .. } = &binding.parameter;
        let origin = self.local_origin(environment, binding.origin);

        if let ExpressionKind::Global { global } = &storage[binding.expression].kind
            && file(global.id) != self.context.file_id
        {
            return self.capture(value, name, *representation, origin, lets);
        }

        self.strict(value, name, *representation, origin, lets)
    }
}
