use std::sync::Arc;

use functional::tree::{ExpressionKind, Parameter, PatternKind, Representation, Storage};

use crate::nbe::{
    Environment, Evaluator, InlineHint, KnownTerm, Lambda, LocalBinding, Receiver, Strategy, Value,
    ValueId, file,
};

pub enum Inputs<'a> {
    Apply { arguments: &'a [ValueId], lets: &'a mut Vec<LocalBinding> },
    Reflect { parameters: &'a mut Vec<Parameter> },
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

        if matches!(inputs, Inputs::Apply { .. })
            && self.strategy == Strategy::Worker
            && self.scratch.shared.contains_key(&function)
        {
            self.candidate.progress.callbacks += 1;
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
                && matches!(self.values[self.known(value)], Value::Construct { .. })
            {
                return self.capture(value, name, representation, origin, lets);
            }

            return self.strict(value, name, representation, origin, lets);
        }

        if self.propagate_facts
            && let PatternKind::Named { pattern, .. } = binder
            && matches!(storage[*pattern].kind, PatternKind::Constructor { .. })
        {
            if let Value::Original { expression } = self.values[value]
                && matches!(self.context.storage[expression].kind, ExpressionKind::Construct { .. })
            {
                value = self.evaluate(&Environment::default(), expression)?;
            }

            if let Value::Construct { constructor, arguments } = &self.values[value]
                && !self.stable(value)
            {
                let constructor = constructor.clone();
                let mut arguments = arguments.clone();
                self.strict_arguments(&mut arguments, "field", lets)?;
                value = self.values.alloc(Value::Construct { constructor, arguments });
                self.candidate.progress.split_fields = true;
            }
        }

        self.strict(value, "arg", Representation::Uniform, origin, lets)
    }

    fn strict_arguments(
        &mut self,
        arguments: &mut [ValueId],
        name: &str,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<()> {
        for argument in arguments {
            *argument =
                self.strict(*argument, name, Representation::Uniform, self.call_origin, lets)?;
        }
        Some(())
    }

    pub fn apply(
        &mut self,
        function: ValueId,
        arguments: Vec<ValueId>,
        uncurried: bool,
        synthetic: bool,
    ) -> Option<ValueId> {
        self.enter()?;
        let checkpoint = self.candidate.progress;
        let result = self.apply_inner(function, &arguments, uncurried, synthetic);
        self.depth -= 1;

        if result.is_some() {
            return result;
        }

        self.candidate.progress = checkpoint;

        if matches!(&self.values[function], Value::Closure { .. })
            && self.scratch.shared.contains_key(&function)
        {
            return None;
        }

        Some(self.values.alloc(Value::Call {
            function,
            arguments,
            uncurried,
            synthetic,
            origin: self.call_origin,
        }))
    }

    fn apply_inner(
        &mut self,
        function: ValueId,
        arguments: &[ValueId],
        uncurried: bool,
        synthetic: bool,
    ) -> Option<ValueId> {
        let mut lets = Vec::new();

        if self.strategy == Strategy::Builder
            && !uncurried
            && let [argument] = arguments
            && let Value::Call { function: copy, arguments: source, uncurried: false, .. } =
                &self.values[*argument]
            && let Value::Global { global } = &self.values[*copy]
            && self.known_term(global) == Some(KnownTerm::RecordBuilderCopyRecord)
            && let [record] = source.as_slice()
            && let Some(result) = self.build_record(function, Some((*record, *argument)))
        {
            return Some(self.reduce(result));
        }

        let (value, remaining) = match &self.values[function] {
            Value::Call { .. } => {
                let (callback, arity, expects_uncurried) = self.stable_adapter(function)?;
                if uncurried != expects_uncurried || arguments.len() != arity {
                    return None;
                }

                let mut actual = arguments.to_vec();
                self.strict_arguments(&mut actual, "argument", &mut lets)?;
                let result = self.apply(callback, actual, !uncurried, false)?;
                self.detach_callback(callback);
                let result = self.wrap(lets, result);
                return Some(self.reduce(result));
            }
            Value::Method { hint: InlineHint::Preferred(minimum), member } => {
                let minimum = *minimum;
                let result = self.apply_inner(*member, arguments, uncurried, synthetic)?;
                if arguments.len() >= minimum {
                    self.candidate.progress.preferred = true;
                } else if matches!(&self.values[result], Value::Closure { .. }) {
                    let hint = InlineHint::Preferred(minimum - arguments.len());
                    return Some(self.values.alloc(Value::Method { hint, member: result }));
                }

                return Some(result);
            }
            Value::Method { hint: InlineHint::Explicit(minimum), member } => {
                if arguments.len() < *minimum {
                    let Value::Closure { patterns, offset, .. } = &self.values[*member] else {
                        return None;
                    };
                    if *minimum == usize::MAX || arguments.len() >= patterns.len() - offset {
                        return None;
                    }

                    let hint = InlineHint::Explicit(minimum - arguments.len());
                    let partial = self.apply_inner(*member, arguments, uncurried, synthetic)?;
                    return Some(self.values.alloc(Value::Method { hint, member: partial }));
                }

                let result = self.apply(*member, arguments.to_vec(), uncurried, synthetic)?;
                self.candidate.observed.forced = true;
                return Some(result);
            }
            Value::Saved { original, inner: value } => {
                let (original, value) = (*original, *value);
                let callbacks = self.candidate.progress.callbacks;
                let result = self.apply_inner(value, arguments, uncurried, synthetic)?;
                if let Value::Local { parameter, .. } = &self.values[original] {
                    self.scratch.uses.entry(parameter.id).or_default();
                }

                if let Value::Closure { patterns, offset, .. } = &self.values[value]
                    && let Some(parameters) = patterns.get(*offset..)
                    && arguments.len() >= parameters.len()
                {
                    self.candidate.progress.callbacks = callbacks + parameters.len();
                }
                return Some(result);
            }
            Value::Let { binding, body } => {
                let binding = binding.clone();
                let projection = self.is_record_projection(*body);
                let value = self.apply(*body, arguments.to_vec(), uncurried, synthetic)?;
                let result = self.values.alloc(Value::Let { binding, body: value });
                if projection {
                    return Some(self.reduce(result));
                }

                return Some(result);
            }
            Value::Recursive { binding, body } => {
                let binding = binding.clone();
                let value = self.apply(*body, arguments.to_vec(), uncurried, synthetic)?;
                return Some(self.values.alloc(Value::Recursive { binding, body: value }));
            }
            Value::Global { global } => {
                let global = global.clone();
                let known = self.known_term(&global);

                if matches!(
                    known,
                    Some(
                        KnownTerm::RecordBuilderBuild
                            | KnownTerm::RecordBuilderBuildFromScratch
                            | KnownTerm::RecordBuilderCopyRecord
                            | KnownTerm::RecordUnsafeUnionUnsafeUnionFn
                    )
                ) {
                    self.candidate.observed.builder_seen = true;
                }

                if self.strategy == Strategy::Builder {
                    let record = match (known, uncurried, arguments) {
                        (Some(KnownTerm::RecordBuilderBuildFromScratch), false, [builder]) => {
                            self.definition(&global, arguments.len())?;
                            self.build_record(*builder, None)
                        }
                        (Some(KnownTerm::RecordUnsafeUnionUnsafeUnionFn), true, [left, right]) => {
                            let directives = self.definitions.directives;
                            let module = self.definitions.module(self.context, file(global.id))?;
                            let hint = directives.imported(module, &global);
                            if let Some(InlineHint::Explicit(minimum)) = hint
                                && arguments.len() < minimum
                            {
                                return None;
                            }

                            self.union_records(*left, *right)
                        }
                        _ => None,
                    };

                    if let Some(record) = record {
                        return Some(self.reduce(record));
                    }
                }

                let known = known.filter(|_| !uncurried);
                if let Some(known) = known {
                    if let Some(value) = self.foreign(known, arguments) {
                        return Some(self.reduce(value));
                    }

                    if matches!(known, KnownTerm::DataFunctionUncurriedRunFn(2..))
                        && let [argument] = arguments
                        && matches!(&self.values[*argument], Value::Global { .. })
                        && self.stable(*argument)
                    {
                        return Some(self.alloc_reduced(Value::Call {
                            function,
                            arguments: arguments.to_vec(),
                            uncurried: false,
                            synthetic: true,
                            origin: self.call_origin,
                        }));
                    }
                }

                let value = self.unfold(&global, arguments.len())?;
                match &self.values[value] {
                    Value::Global { global: target } => {
                        if self.is_qualified(function) {
                            if self
                                .changes_receiver(target.id, Receiver::Namespace(file(global.id)))
                            {
                                return None;
                            }

                            self.candidate.qualified.push(value);
                        }

                        let call = self.apply(value, arguments.to_vec(), uncurried, synthetic)?;
                        return Some(self.reduce(call));
                    }
                    Value::Closure { .. } => {
                        let result = self.apply_inner(value, arguments, uncurried, synthetic)?;

                        if known.is_some_and(KnownTerm::unfold_as_method)
                            && let [dictionary] = arguments
                            && matches!(&self.values[*dictionary], Value::Global { .. })
                            && self.stable(*dictionary)
                            && matches!(&self.values[result], Value::Closure { .. })
                        {
                            let original = Value::Call {
                                function,
                                arguments: arguments.to_vec(),
                                uncurried,
                                synthetic,
                                origin: self.call_origin,
                            };
                            let original = self.values.alloc(original);
                            return Some(
                                self.values.alloc(Value::Saved { original, inner: result }),
                            );
                        }

                        return Some(self.methods(&global, arguments, result));
                    }
                    Value::Method { .. } => {
                        return self.apply_inner(value, arguments, uncurried, synthetic);
                    }
                    Value::Call { function: head, arguments: prefix, uncurried: false, .. }
                        if !uncurried =>
                    {
                        let actual = prefix.iter().chain(arguments).copied().collect();
                        return self.apply(*head, actual, false, synthetic);
                    }
                    _ => return None,
                }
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
                {
                    match &self.values[*argument] {
                        Value::Case { scrutinees, arms } => {
                            let scrutinees = scrutinees.clone();
                            let mut branches = arms.clone();
                            for (_, value, _) in &mut branches {
                                *value =
                                    self.apply(function, vec![*value], uncurried, synthetic)?;
                            }

                            return Some(
                                self.values.alloc(Value::Case { scrutinees, arms: branches }),
                            );
                        }
                        Value::Branch { condition, then: yes, else_: no } => {
                            let (condition, no) = (*condition, *no);
                            let yes = self.apply(function, vec![*yes], uncurried, synthetic)?;
                            let no = self.apply(function, vec![no], uncurried, synthetic)?;
                            return Some(self.values.alloc(Value::Branch {
                                condition,
                                then: yes,
                                else_: no,
                            }));
                        }
                        _ => (),
                    }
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
            Value::Primitive { operator } if !uncurried => {
                let [left, right, remaining @ ..] = arguments else { return None };
                self.candidate.progress.callbacks += 2;
                (self.binary(*operator, *left, *right), remaining)
            }
            _ => return None,
        };

        let result = if remaining.is_empty() {
            value
        } else {
            if self.is_record_projection(value) || self.adapts_record_field(value) {
                return None;
            }

            self.apply(value, remaining.to_vec(), false, synthetic)?
        };

        let result = self.wrap(lets, result);
        Some(self.reduce(result))
    }
}
