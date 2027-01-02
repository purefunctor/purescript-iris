use std::sync::Arc;

use functional::tree::{
    BinaryOperator, ExpressionKind, Field, FieldIdentity, Global, GlobalId, Origin, Parameter,
    PatternKind, Representation, Storage,
};

use crate::normalize::{
    Environment, Evaluator, InlineHint, KnownTerm, Lambda, LocalBinding, Value, ValueId, known,
};

pub enum Inputs<'a> {
    Apply { arguments: &'a [ValueId], lets: &'a mut Vec<LocalBinding> },
    Reflect { parameters: &'a mut Vec<Parameter> },
}

#[derive(Clone, Copy)]
pub struct Spine<'a> {
    pub arguments: &'a [ValueId],
    pub uncurried: bool,
    pub synthetic: bool,
}

impl<'a> Spine<'a> {
    pub fn curried(arguments: &'a [ValueId]) -> Spine<'a> {
        Spine { arguments, uncurried: false, synthetic: false }
    }

    pub fn uncurried(arguments: &'a [ValueId]) -> Spine<'a> {
        Spine { arguments, uncurried: true, synthetic: false }
    }

    pub fn residual(self, function: ValueId, origin: Option<Origin>) -> Value {
        let Spine { arguments, uncurried, synthetic } = self;
        Value::Call { function, arguments: arguments.to_vec(), uncurried, synthetic, origin }
    }
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn instantiate(&mut self, function: ValueId, mut inputs: Inputs<'_>) -> Option<ValueId> {
        let Value::Closure { environment, patterns, offset, body, kind } = &self.values[function]
        else {
            return None;
        };

        let (offset, body, kind) = (*offset, *body, *kind);
        let patterns = Arc::clone(patterns);
        let remaining = patterns.get(offset..)?;
        let arity = match &inputs {
            Inputs::Apply { arguments, .. } => arguments.len(),
            Inputs::Reflect { .. } => remaining.len(),
        };
        let mut inner = environment.nested(arity);
        let storage = self.storage(inner.module.as_deref());

        for &pattern in remaining.iter().take(arity) {
            let binder = &storage[pattern].kind;
            let value = match &mut inputs {
                Inputs::Reflect { parameters } => {
                    let fresh = match binder {
                        PatternKind::Variable(parameter) | PatternKind::Named { parameter, .. } => {
                            self.fresh(parameter.name.clone(), parameter.representation)?
                        }
                        PatternKind::Wildcard => {
                            self.fresh("arg".into(), Representation::Uniform)?
                        }
                        _ => return None,
                    };
                    let local = self.reflect(&fresh);
                    parameters.push(fresh);
                    local
                }
                Inputs::Apply { arguments, lets } => {
                    let (&value, rest) = arguments.split_first()?;
                    *arguments = rest;
                    self.strict_argument(storage, binder, &storage[body].kind, value, lets)?
                }
            };

            self.match_pattern(storage, &mut inner.bindings, pattern, value).ok()?;
        }

        if arity < remaining.len() {
            return Some(self.values.alloc(Value::Closure {
                environment: inner,
                patterns,
                offset: offset + arity,
                body,
                kind,
            }));
        }

        if matches!(inputs, Inputs::Apply { .. }) && self.scratch.shared.contains_key(&function) {
            self.progress.callbacks += 1;
        }

        self.evaluate(&inner, body)
    }

    fn strict_argument(
        &mut self,
        storage: &Storage,
        binder: &PatternKind,
        body: &ExpressionKind,
        mut value: ValueId,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        let origin = self.call_origin;
        if let PatternKind::Variable(parameter) = binder {
            let name = &parameter.name;
            let representation = parameter.representation;

            if matches!(body, ExpressionKind::UncurriedAbstraction { .. })
                && matches!(self.values[known(self.values, value)], Value::Construct { .. })
            {
                return self.capture(value, name, representation, origin, lets);
            }

            return self.strict(value, name, representation, origin, lets);
        }

        if let PatternKind::Named { pattern, .. } = binder
            && matches!(storage[*pattern].kind, PatternKind::Constructor { .. })
        {
            if let Value::Original { expression } = self.values[value]
                && matches!(
                    self.context.builder.storage[expression].kind,
                    ExpressionKind::Construct { .. }
                )
            {
                value = self.evaluate(&Environment::default(), expression)?;
            }

            value = self.split_fields(storage, binder, value, origin, lets)?;
        }

        self.strict(value, "arg", Representation::Uniform, origin, lets)
    }

    pub fn split_fields(
        &mut self,
        storage: &Storage,
        pattern: &PatternKind,
        value: ValueId,
        origin: Option<Origin>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        let value = self.collect_lets(value, lets);
        if self.stable(value) {
            return Some(value);
        }

        let mut pattern = pattern;
        while let PatternKind::Named { pattern: nested, .. } = pattern {
            pattern = &storage[*nested].kind;
        }

        let result = match (pattern, &self.values[value]) {
            (
                PatternKind::Constructor { global, arguments: patterns },
                Value::Construct { constructor, arguments },
            ) if global.id == constructor.id && patterns.len() == arguments.len() => {
                let constructor = constructor.clone();
                let mut arguments = arguments.clone();
                for (item, &pattern) in arguments.iter_mut().zip(patterns.iter()) {
                    *item =
                        self.strict_field(storage, &storage[pattern].kind, *item, origin, lets)?;
                }
                Value::Construct { constructor, arguments }
            }
            (PatternKind::Record(patterns), Value::Record { fields }) => {
                let mut fields = fields.clone();
                for (field, item) in &mut fields {
                    let pattern = patterns.iter().find(|p| p.field.identity == field.identity);
                    let binder =
                        pattern.map_or(&PatternKind::Wildcard, |p| &storage[p.pattern].kind);
                    *item = self.strict_field(storage, binder, *item, origin, lets)?;
                }
                Value::Record { fields }
            }
            _ => return Some(value),
        };

        Some(self.values.alloc(result))
    }

    fn strict_field(
        &mut self,
        storage: &Storage,
        pattern: &PatternKind,
        value: ValueId,
        origin: Option<Origin>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        self.scratch.tick()?;
        let (name, representation) = match pattern {
            PatternKind::Variable(parameter) => (parameter.name.as_str(), parameter.representation),
            _ => ("field", Representation::Uniform),
        };
        let value = self.split_fields(storage, pattern, value, origin, lets)?;
        self.strict(value, name, representation, origin, lets)
    }

    pub fn apply(&mut self, function: ValueId, spine: Spine<'_>) -> Option<ValueId> {
        self.enter()?;
        let checkpoint = self.progress;
        let result = self.reduce_call(function, spine);
        self.depth -= 1;

        if result.is_some() {
            return result;
        }

        self.progress = checkpoint;

        if matches!(self.values[function], Value::Primitive { .. }) {
            return None;
        }

        if matches!(&self.values[function], Value::Closure { .. })
            && self.scratch.shared.contains_key(&function)
        {
            return None;
        }

        Some(self.values.alloc(spine.residual(function, self.call_origin)))
    }

    pub fn stable_adapter(&self, value: ValueId) -> Option<(ValueId, usize, bool)> {
        let Value::Call { function, arguments, uncurried: false, .. } = &self.values[value] else {
            return None;
        };
        let Value::Global { global } = &self.values[*function] else { return None };
        let (arity, uncurried) = self.known_term(global.id)?.function_adapter()?;
        let [callback] = arguments.as_slice() else { return None };

        match &self.values[*callback] {
            Value::Local { .. } => {}
            Value::Saved { original, .. }
                if matches!(&self.values[*original], Value::Local { .. }) => {}
            Value::Saved { inner, .. } => {
                let Value::Closure { patterns, offset: 0, kind: Lambda::Curried, .. } =
                    &self.values[*inner]
                else {
                    return None;
                };

                if patterns.len() < arity {
                    return None;
                }
            }
            Value::Call { .. } => {
                self.stable_adapter(*callback)?;
            }
            _ => return None,
        }

        Some((*callback, arity, uncurried))
    }

    fn extend_call(&mut self, function: ValueId, spine: Spine<'_>) -> Option<ValueId> {
        let Some((callback, arity, uncurried)) = self.stable_adapter(function) else {
            let Value::Call { function: head, arguments, uncurried: false, .. } =
                &self.values[function]
            else {
                return None;
            };
            if spine.uncurried {
                return None;
            }

            let arguments = [arguments.as_slice(), spine.arguments].concat();
            return self.apply(*head, Spine { arguments: &arguments, ..spine });
        };

        if spine.uncurried != uncurried || spine.arguments.len() != arity {
            return None;
        }

        let mut lets = Vec::new();
        let origin = self.call_origin;
        let mut arguments = spine.arguments.to_vec();
        for argument in &mut arguments {
            *argument =
                self.strict(*argument, "argument", Representation::Uniform, origin, &mut lets)?;
        }

        let spine = Spine { arguments: &arguments, uncurried: !uncurried, synthetic: false };
        let result = self.apply(callback, spine)?;
        let result = self.wrap(lets, result);
        Some(self.reduce(result))
    }

    fn apply_method(
        &mut self,
        member: ValueId,
        hint: InlineHint,
        spine: Spine<'_>,
    ) -> Option<ValueId> {
        let count = spine.arguments.len();
        match hint {
            InlineHint::Default => None,
            InlineHint::Preferred(minimum) => {
                let result = self.reduce_call(member, spine)?;
                if count >= minimum {
                    self.progress.preferred = true;
                } else if matches!(self.values[result], Value::Closure { .. }) {
                    let hint = InlineHint::Preferred(minimum - count);
                    return Some(self.values.alloc(Value::Method { hint, member: result }));
                }

                Some(result)
            }
            InlineHint::Explicit(minimum) if count < minimum => {
                let arity = match &self.values[member] {
                    Value::Closure { patterns, offset, .. } => patterns.len() - offset,
                    Value::Primitive { left: None, .. } => 2,
                    _ => return None,
                };
                if minimum == usize::MAX || count >= arity {
                    return None;
                }

                let hint = InlineHint::Explicit(minimum - count);
                let member = self.reduce_call(member, spine)?;
                let mut lets = Vec::new();
                let member = self.collect_lets(member, &mut lets);
                let method = self.values.alloc(Value::Method { hint, member });
                Some(self.wrap(lets, method))
            }
            InlineHint::Explicit(_) => {
                let result = self.apply(member, spine)?;
                self.progress.forced = true;
                Some(result)
            }
        }
    }

    fn apply_saved(
        &mut self,
        original: ValueId,
        inner: ValueId,
        spine: Spine<'_>,
    ) -> Option<ValueId> {
        let callbacks = self.progress.callbacks;
        let result = self.reduce_call(inner, spine)?;
        if let Value::Local { parameter, .. } = &self.values[original] {
            self.scratch.uses.entry(parameter.id).or_default();
        }

        if let Value::Closure { patterns, offset, .. } = &self.values[inner]
            && let Some(parameters) = patterns.get(*offset..)
            && spine.arguments.len() >= parameters.len()
        {
            self.progress.callbacks = callbacks + parameters.len();
        }

        Some(result)
    }

    pub fn apply_remaining(&mut self, value: ValueId, spine: Spine<'_>) -> Option<ValueId> {
        if spine.arguments.is_empty() {
            return Some(value);
        }

        self.apply(value, spine)
    }

    fn reduce_call(&mut self, function: ValueId, spine: Spine<'_>) -> Option<ValueId> {
        let Spine { arguments, uncurried, .. } = spine;
        let mut lets = Vec::new();

        if !uncurried
            && let [argument] = arguments
            && let Value::Call { function: copy, arguments: source, uncurried: false, .. } =
                &self.values[*argument]
            && let Value::Global { global } = &self.values[*copy]
            && self.known_term(global.id) == Some(KnownTerm::RecordBuilderCopyRecord)
            && let [record] = source.as_slice()
            && let Some(result) = self.build_record(function, Some((*record, *argument)))
        {
            return Some(self.reduce(result));
        }

        let (value, remaining) = match &self.values[function] {
            Value::Call { .. } => return self.extend_call(function, spine),
            &Value::Method { hint, member } => return self.apply_method(member, hint, spine),
            &Value::Saved { original, inner } => return self.apply_saved(original, inner, spine),
            Value::Let { binding, body } | Value::Recursive { binding, body } => {
                let recursive = matches!(self.values[function], Value::Recursive { .. });
                let binding = binding.clone();
                let body = self.apply(*body, spine)?;
                if recursive {
                    return Some(self.values.alloc(Value::Recursive { binding, body }));
                }

                return Some(self.values.alloc(Value::Let { binding, body }));
            }
            Value::Global { global } => {
                return self.apply_global(function, global.clone(), spine);
            }
            Value::Constructor { global, arity, arguments: prefix } if !uncurried => {
                let mut fields = prefix.clone();
                fields.extend_from_slice(arguments);
                let global = global.clone();
                if fields.len() < *arity {
                    return Some(self.values.alloc(Value::Constructor {
                        global,
                        arity: *arity,
                        arguments: fields,
                    }));
                }
                if fields.len() != *arity {
                    return None;
                }
                return Some(
                    self.alloc_reduced(Value::Construct { constructor: global, arguments: fields }),
                );
            }
            Value::Closure { patterns, offset, kind, .. } => {
                let parameters = patterns.get(*offset..)?;
                if (*kind == Lambda::Uncurried) != uncurried
                    || (uncurried && parameters.len() != arguments.len())
                {
                    return None;
                }

                if let [argument] = arguments
                    && parameters.len() == 1
                    && matches!(self.values[*argument], Value::Case { .. } | Value::Branch { .. })
                {
                    let mut branch = self.values[*argument].clone();
                    for body in branch.branches()? {
                        *body = self.apply(function, Spine { arguments: &[*body], ..spine })?;
                    }

                    return Some(self.values.alloc(branch));
                }

                let count = parameters.len().min(arguments.len());
                let (actual, rest) = arguments.split_at(count);
                let inputs = Inputs::Apply { arguments: actual, lets: &mut lets };
                (self.instantiate(function, inputs)?, rest)
            }
            Value::Getter { field } if !uncurried => {
                let (record, remaining) = arguments.split_first()?;
                (self.project(*record, &field.clone())?, remaining)
            }
            Value::Void { action: None, .. } if !uncurried => {
                let [action] = arguments else { return None };
                let value = Value::Void { action: Some(*action), origin: self.call_origin };
                return Some(self.alloc_reduced(value));
            }
            Value::Reflect { literal } if !uncurried => {
                let literal = literal.clone();
                let (proxy, remaining) = arguments.split_first()?;
                self.strict(*proxy, "proxy", Representation::Heap, self.call_origin, &mut lets)?;
                let value = Value::Literal { literal, origin: self.call_origin };
                (self.values.alloc(value), remaining)
            }
            &Value::Primitive { operator, left } if !uncurried => {
                let origin = self.call_origin;
                let (mut left, mut right, remaining) = match (left, arguments) {
                    (None, [one]) => {
                        let left =
                            self.strict(*one, "left", Representation::Uniform, origin, &mut lets)?;
                        let section = Value::Primitive { operator, left: Some(left) };
                        let value = self.alloc_reduced(section);
                        return Some(self.wrap(lets, value));
                    }
                    (None, [x, y, rest @ ..]) => (*x, *y, rest),
                    (Some(x), [y, rest @ ..]) => (x, *y, rest),
                    _ => return None,
                };

                if matches!(operator, BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr)
                    && !self.stable(right)
                {
                    left = self.strict(left, "left", Representation::Uniform, origin, &mut lets)?;
                    right =
                        self.strict(right, "right", Representation::Uniform, origin, &mut lets)?;
                }

                self.progress.callbacks += 2;
                (self.operation(operator, left, right), remaining)
            }
            _ => return None,
        };

        let result = self.apply_remaining(value, Spine { arguments: remaining, ..spine })?;
        let result = self.wrap(lets, result);
        Some(self.reduce(result))
    }

    fn apply_global(
        &mut self,
        function: ValueId,
        global: Global,
        spine: Spine<'_>,
    ) -> Option<ValueId> {
        let Spine { arguments, uncurried, .. } = spine;
        let known = self.known_term(global.id);

        if let Some(term) = known
            && let Some(value) = self.library(function, &global, term, spine)
        {
            return Some(self.reduce(value));
        }

        let value = self.unfold(&global, arguments.len())?;
        match &self.values[value] {
            Value::Global { .. } => {
                let call = self.apply(value, spine)?;
                Some(self.reduce(call))
            }
            Value::Closure { .. } => {
                if self.irreducible_accessor(value, &global, arguments) {
                    return None;
                }

                let result = self.reduce_call(value, spine)?;

                if !uncurried
                    && known.is_some_and(KnownTerm::unfold_as_method)
                    && matches!(self.values[result], Value::Closure { .. })
                    && let [dictionary] = arguments
                    && matches!(&self.values[*dictionary], Value::Global { .. })
                    && self.stable(*dictionary)
                {
                    let original = self.values.alloc(spine.residual(function, self.call_origin));
                    return Some(self.values.alloc(Value::Saved { original, inner: result }));
                }

                Some(self.methods(&global, arguments, result))
            }
            Value::Method { .. } | Value::Call { .. } => self.reduce_call(value, spine),
            _ => None,
        }
    }

    fn irreducible_accessor(
        &mut self,
        closure: ValueId,
        global: &Global,
        arguments: &[ValueId],
    ) -> bool {
        let Value::Closure { environment, body, offset: 0, .. } = &self.values[closure] else {
            return false;
        };
        let storage = self.storage(environment.module.as_deref());
        let ExpressionKind::Project { field, .. } = &storage[*body].kind else { return false };
        let FieldIdentity::Member(file, term) = field.identity else { return false };
        let [dictionary, ..] = arguments else { return false };
        if global.id != GlobalId::Term(file, term) {
            return false;
        }

        let field = Field::clone(field);
        let Some(member) = self.project(*dictionary, &field) else {
            return matches!(self.values[*dictionary], Value::Global { .. });
        };

        let Value::Call { function, .. } = &self.values[member] else { return false };
        matches!(&self.values[*function], Value::Global { global: accessor } if accessor.id == global.id)
    }
}
