use std::ops::ControlFlow;
use std::sync::Arc;

use functional::optimize::for_each_expression_child;
use functional::tree::{
    ArrayElement, BinaryOperator, Binding, EffectExpression, ExpressionId, ExpressionKind, Field,
    FieldIdentity, Global, GlobalId, Guard, GuardedAlternative, Literal, LocalId, Origin,
    Parameter, PatternId, RecordUpdate, Representation, Storage, SynthesizedEvidence,
    UnaryOperator,
};

use crate::inline::call;
use crate::normalize::apply::Spine;
use crate::normalize::receiver::{Receiver, is_record_projection};
use crate::normalize::{
    Environment, Evaluator, InlineHint, KnownTerm, Lambda, LocalBinding, Scratch, Strategy, Value,
    ValueId, file, known,
};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn evaluate(&mut self, environment: &Environment, id: ExpressionId) -> Option<ValueId> {
        self.enter()?;
        let result = self.expression(environment, id);
        self.depth -= 1;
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

    fn expression(&mut self, environment: &Environment, id: ExpressionId) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());
        let input = environment.module.is_none() && environment.bindings.is_empty();
        let origin = storage[id].origin;
        let expression = &storage[id].kind;

        let term = match expression {
            ExpressionKind::Global { global } => Value::Global { global: Global::clone(global) },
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
                return self.project(record, field);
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
            ExpressionKind::Guarded { alternatives }
                if !input && self.strategy == Strategy::Worker =>
            {
                return self.guarded(Some(environment), alternatives);
            }
            ExpressionKind::Let { recursive: true, bindings, body } => {
                let [binding] = bindings.as_ref() else { return None };
                return self.recursive(environment, binding, *body);
            }
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let mut inner = environment.nested(bindings.len());
                let mut lets = Vec::new();
                let only = (bindings.len() == 1).then_some(*body);
                for binding in bindings.iter() {
                    let value = self.evaluate(&inner, binding.expression)?;
                    let value = self.bound(environment, binding, value, only, &mut lets)?;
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
                let function = self.callee(environment, *function)?;
                let arguments = self.sequence(environment, arguments)?;
                Value::EffectCall {
                    function,
                    arguments,
                    origin: self.local_origin(environment, origin),
                }
            }
            _ if input => Value::Original { expression: id },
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
        let mut value = self.evaluate(environment, value)?;
        let origin = self.local_origin(environment, origin);

        if self.expansion.facts {
            value = self.split_fields(storage, binder, value, origin, &mut lets)?;
        }

        let scrutinee = self.strict(value, "value", Representation::Uniform, origin, &mut lets)?;

        self.match_pattern(storage, &mut inner.bindings, pattern, scrutinee).ok()?;

        let body = self.evaluate(&inner, body)?;
        let body = self.match_result(storage, &[pattern], body, origin)?;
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
            if !rest.is_empty() && self.strategy != Strategy::Worker {
                return None;
            }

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
        let Some(value) = environment.binding(parameter.id) else {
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

    pub fn callee(&mut self, environment: &Environment, head: ExpressionId) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());

        if let ExpressionKind::Project { record, field } = &storage[head].kind
            && matches!(field.identity, FieldIdentity::Label(_))
        {
            let record = self.evaluate(environment, *record)?;
            let progress = self.candidate.progress;
            let function = self.project(record, field)?;
            let retains_receiver = match &self.values[function] {
                Value::Closure { .. } | Value::Primitive { .. } => false,
                Value::Global { global } => self.changes_receiver(global.id, Receiver::Record),
                _ => true,
            };

            if retains_receiver {
                self.candidate.progress = progress;
                return Some(self.projection(record, field));
            }

            return Some(function);
        }

        let function = self.evaluate(environment, head)?;
        if let ExpressionKind::Global { global } = &storage[head].kind {
            let source =
                environment.module.as_ref().map_or(self.context.file_id, |module| module.file_id);
            if file(global.id) != source {
                self.candidate.qualified.push(function);
            }
        } else if let Value::Global { global } = &self.values[function]
            && let Some(target) = self.call_target(environment, head)
            && matches!(storage[target].kind, ExpressionKind::Project { .. })
            && self.changes_receiver(global.id, Receiver::Record)
        {
            return None;
        }

        Some(function)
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

        let mut function = self.callee(environment, head)?;
        let target = || self.call_target(environment, head);

        if self.adapts_record_field(function)
            && !matches!(storage[target()?].kind, ExpressionKind::Application { .. })
        {
            return None;
        }

        let mut lets = Vec::new();
        if is_record_projection(self.values, function)
            && !target().is_some_and(|target| {
                matches!(storage[target].kind, ExpressionKind::Project { .. })
            })
        {
            if !matches!(
                storage[head].kind,
                ExpressionKind::IfThenElse { .. } | ExpressionKind::Case { .. }
            ) {
                return None;
            }

            let origin = self.local_origin(environment, storage[head].origin);
            function =
                self.strict(function, "callback", Representation::Heap, origin, &mut lets)?;
            self.detach_callback(function);
        }

        let substitutes = environment.module.is_none() && self.immediate.lambdas.contains(&head);
        let mut arguments = [function; CAPACITY];
        let arguments = arguments.get_mut(start..)?;
        for (&argument, slot) in spine.get(start..)?.iter().zip(arguments.iter_mut()) {
            let value = self.argument(environment, argument)?;
            let direct = substitutes
                && self.substitutable_projection(environment, argument)
                && (is_record_projection(self.values, value)
                    || matches!(&self.values[value], Value::Original { .. }));
            *slot =
                if direct { self.values.alloc(Value::DirectProjection { value }) } else { value };
        }

        let enclosing = self.call_origin;
        self.call_origin = self.local_origin(environment, storage[id].origin);
        let result = self.apply(function, Spine { arguments, uncurried, synthetic });
        self.call_origin = enclosing;

        Some(self.wrap(lets, result?))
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
        ) || !self.can_specialize(environment)
        {
            return None;
        }

        let mut inner = environment.nested(1);
        self.restore_constructors(&mut inner);

        let binding = LocalBinding {
            parameter: self.bind_fresh(&mut inner, &binding.parameter)?,
            value: self.evaluate(&inner, binding.expression)?,
            origin: self.local_origin(environment, binding.origin),
        };
        let body = self.evaluate(&inner, body)?;
        Some(self.values.alloc(Value::Recursive { binding, body }))
    }

    fn can_specialize(&self, environment: &Environment) -> bool {
        let specializes = |&(_, value): &(LocalId, ValueId)| match &self.values[value] {
            Value::Closure { .. } => self.strategy == Strategy::Worker,
            Value::Primitive { .. } => true,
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

    fn restore_constructors(&self, environment: &mut Environment) {
        for (_, value) in &mut environment.bindings {
            if let Value::Saved { original, .. } = &self.values[*value]
                && let Value::Original { expression } = &self.values[*original]
                && matches!(&self.context.storage[*expression].kind, ExpressionKind::Construct { arguments, .. } if arguments.is_empty())
            {
                *value = *original;
            }
        }
    }

    fn bound(
        &mut self,
        environment: &Environment,
        binding: &Binding,
        mut value: ValueId,
        only: Option<ExpressionId>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        let storage = self.storage(environment.module.as_deref());
        let Parameter { id, name, representation } = &binding.parameter;
        let origin = self.local_origin(environment, binding.origin);

        if let ExpressionKind::Global { global } = &storage[binding.expression].kind
            && file(global.id) != self.context.file_id
        {
            return self.capture(value, name, *representation, origin, lets);
        }

        if self.expansion.facts
            && let Some(body) = only
            && let Value::Record { fields } = &self.values[value]
            && !self.stable(value)
            && fields.iter().all(|(field, _)| field.name != "__proto__")
            && only_projections(self.scratch, storage, body, *id)
        {
            let mut fields = fields.clone();
            self.strict_fields(&mut fields, origin, lets)?;
            value = self.values.alloc(Value::Record { fields });
            self.candidate.progress.split_fields = true;
        }

        let detached = self.detached.contains(id);
        if !environment.unfolded
            && is_record_projection(self.values, value)
            && !detached
            && self.substitutable_projection(environment, binding.expression)
        {
            value = self.values.alloc(Value::DirectProjection { value });
        }

        let value = self.strict(value, name, *representation, origin, lets)?;
        if !environment.unfolded && detached {
            self.detach_callback(value);
        }

        Some(value)
    }

    fn argument(&mut self, environment: &Environment, id: ExpressionId) -> Option<ValueId> {
        let input = environment.module.is_none() && environment.bindings.is_empty();
        if !input || self.strategy != Strategy::Ordinary {
            return self.evaluate(environment, id);
        }

        let storage = &self.context.storage;
        let callback = match &storage[id].kind {
            ExpressionKind::Local { .. }
            | ExpressionKind::Global { .. }
            | ExpressionKind::Literal { .. }
            | ExpressionKind::SynthesizedEvidence { .. }
            | ExpressionKind::TrivialEvidence => return self.evaluate(environment, id),
            ExpressionKind::IfThenElse { .. }
                if self.call_target(environment, id).is_some_and(|target| {
                    matches!(storage[target].kind, ExpressionKind::Literal { .. })
                }) =>
            {
                return self.evaluate(environment, id);
            }
            ExpressionKind::Application { function, arguments, .. }
                if arguments.len() == 1
                    && self
                        .context
                        .known_term(*function)
                        .and_then(KnownTerm::function_adapter)
                        .is_some() =>
            {
                return self.evaluate(environment, id);
            }
            ExpressionKind::Construct { .. }
            | ExpressionKind::Array { .. }
            | ExpressionKind::Record { .. }
            | ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Application { synthetic: true, .. }
            | ExpressionKind::UncurriedApplication { synthetic: true, .. } => false,
            ExpressionKind::Application { arguments, .. }
                if arguments.last().is_some_and(|&last| {
                    matches!(storage[last].kind, ExpressionKind::Abstraction { .. })
                }) =>
            {
                true
            }
            ExpressionKind::Application { .. }
                if self.expansion.facts
                    && let Some((head, arguments, _)) = call(storage, id)
                    && arguments.len() == 2
                    && self.context.known_term(head) == Some(KnownTerm::DataArrayIndex) =>
            {
                false
            }
            _ => return Some(self.values.alloc(Value::Original { expression: id })),
        };

        let original = self.values.alloc(Value::Original { expression: id });
        let checkpoint = self.candidate.progress;
        let observed = self.candidate.observed;
        let result = self.evaluate(environment, id);

        if !callback
            && let Some(value) = result
            && !self.stable(value)
            && self.values[value].dictionary().is_some()
        {
            self.candidate.progress.preferred = checkpoint.preferred;
            return Some(value);
        }

        let progress = std::mem::replace(&mut self.candidate.progress, checkpoint);
        self.candidate.progress.split_fields = progress.split_fields;
        if !callback {
            self.candidate.progress.callbacks = progress.callbacks;
        } else if !result
            .is_some_and(|value| matches!(self.values[value], Value::Closure { offset: 0, .. }))
        {
            self.candidate.observed = observed;
            return Some(original);
        }

        let Some(value) = result.filter(|&value| self.stable(value)) else { return Some(original) };
        let inner = match self.values[value] {
            Value::Method { hint: InlineHint::Explicit(0), member } => member,
            _ => known(self.values, value),
        };
        Some(self.values.alloc(Value::Saved { original, inner }))
    }
}

fn only_projections(
    scratch: &Scratch,
    storage: &Storage,
    body: ExpressionId,
    local: LocalId,
) -> bool {
    let mut pending = vec![(body, true)];
    let mut projected = false;
    while let Some((id, safe)) = pending.pop() {
        if scratch.tick().is_none() {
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
