use std::sync::Arc;

use functional::tree::{ExpressionKind, GlobalId, PatternKind, Representation};

use crate::nbe::{
    Environment, Evaluator, InlineHint, KnownTerm, Lambda, Receiver, Value, ValueId, file,
};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn apply(
        &mut self,
        function: ValueId,
        arguments: Vec<ValueId>,
        uncurried: bool,
        synthetic: bool,
    ) -> Option<ValueId> {
        self.tick()?;
        let depth = self.depth;
        if depth >= 48 {
            return None;
        }

        let reductions = self.reductions;
        let callbacks = self.callbacks;
        let preferred = self.preferred;
        let built_record = self.built_record;
        let split_fields = self.split_fields;

        self.depth = depth + 1;
        let result = self.apply_inner(function, &arguments, uncurried, synthetic);
        self.depth = depth;

        if result.is_some() {
            return result;
        }

        self.reductions = reductions;
        self.callbacks = callbacks;
        self.preferred = preferred;
        self.built_record = built_record;
        self.split_fields = split_fields;

        if matches!(&self.values[function], Value::Closure { .. })
            && self.shared.borrow().contains_key(&function)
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

        if self.specialize_builders
            && !uncurried
            && let [argument] = arguments
            && let Value::Call { function: copy, arguments: source, uncurried: false, .. } =
                &self.values[*argument]
            && let Value::Global { global } = &self.values[*copy]
            && let GlobalId::Term(file, term) = global.id
            && self.context.functional_core.known_terms.get(&(file, term))
                == Some(&KnownTerm::RecordBuilderCopyRecord)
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

                let mut actual = Vec::with_capacity(arity);
                for argument in arguments {
                    actual.push(self.strict(
                        *argument,
                        "argument",
                        Representation::Uniform,
                        self.call_origin,
                        &mut lets,
                    )?);
                }

                let result = self.apply(callback, actual, !uncurried, false)?;
                self.detach_callback(callback);
                let result = self.wrap(lets, result);
                return Some(self.reduce(result));
            }
            Value::Method { hint: InlineHint::Preferred(minimum), member } => {
                let minimum = *minimum;
                let result = self.apply_inner(*member, arguments, uncurried, synthetic)?;
                if arguments.len() >= minimum {
                    self.preferred = true;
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
                self.forced = true;
                return Some(result);
            }
            Value::Saved { original, inner: value } => {
                let (original, value) = (*original, *value);
                let callbacks = self.callbacks;
                let result = self.apply_inner(value, arguments, uncurried, synthetic)?;
                if let Value::Local { parameter, .. } = &self.values[original] {
                    self.uses.borrow_mut().entry(parameter.id).or_default();
                }

                if let Value::Closure { patterns, offset, .. } = &self.values[value]
                    && let Some(parameters) = patterns.get(*offset..)
                    && arguments.len() >= parameters.len()
                {
                    self.callbacks = callbacks + parameters.len();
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
                let known = match global.id {
                    GlobalId::Term(file, term) => {
                        self.context.functional_core.known_terms.get(&(file, term)).copied()
                    }
                    _ => None,
                };

                if matches!(
                    known,
                    Some(
                        KnownTerm::RecordBuilderBuild
                            | KnownTerm::RecordBuilderBuildFromScratch
                            | KnownTerm::RecordBuilderCopyRecord
                            | KnownTerm::RecordUnsafeUnionUnsafeUnionFn
                    )
                ) {
                    self.builder_seen = true;
                }

                if self.specialize_builders {
                    let record = match (known, uncurried, arguments) {
                        (Some(KnownTerm::RecordBuilderBuildFromScratch), false, [builder]) => {
                            self.definition(&global, arguments.len())?;
                            self.build_record(*builder, None)
                        }
                        (Some(KnownTerm::RecordUnsafeUnionUnsafeUnionFn), true, [left, right]) => {
                            let module = self.module(file(global.id))?;
                            let hint = self.definitions.directives.imported(&module, &global);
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
                            if self.changes_receiver(target, Receiver::Namespace(file(global.id))) {
                                return None;
                            }

                            self.qualified.push(value);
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
            Value::Closure { environment, patterns, offset, body, kind } => {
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

                let mut inner = environment.nested(parameters.len().min(arguments.len()));
                let storage = self.storage(inner.module.as_deref());
                let (offset, body, kind) = (*offset, *body, *kind);
                let patterns = Arc::clone(patterns);
                let parameters = patterns.get(offset..)?;

                for (&pattern, argument) in parameters.iter().zip(arguments) {
                    let (name, representation) = match &storage[pattern].kind {
                        PatternKind::Variable(parameter) => {
                            (parameter.name.as_str(), parameter.representation)
                        }
                        _ => ("arg", Representation::Uniform),
                    };

                    let known = match &self.values[*argument] {
                        Value::Saved { inner: value, .. } => &self.values[*value],
                        value => value,
                    };
                    let capture =
                        matches!(storage[body].kind, ExpressionKind::UncurriedAbstraction { .. })
                            && matches!(storage[pattern].kind, PatternKind::Variable(_))
                            && matches!(known, Value::Construct { .. });

                    let mut argument = *argument;
                    let origin = self.call_origin;

                    if self.propagate_facts
                        && let PatternKind::Named { pattern, .. } = storage[pattern].kind
                        && matches!(storage[pattern].kind, PatternKind::Constructor { .. })
                    {
                        if let Value::Original { expression } = self.values[argument]
                            && matches!(
                                self.context.storage[expression].kind,
                                ExpressionKind::Construct { .. }
                            )
                        {
                            argument = self.evaluate(&Environment::default(), expression)?;
                        }

                        if let Value::Construct { constructor, arguments } = &self.values[argument]
                            && !self.stable(argument)
                        {
                            let constructor = constructor.clone();
                            let mut arguments = arguments.clone();
                            for field in &mut arguments {
                                *field = self.strict(
                                    *field,
                                    "field",
                                    Representation::Uniform,
                                    origin,
                                    &mut lets,
                                )?;
                            }

                            argument =
                                self.values.alloc(Value::Construct { constructor, arguments });
                            self.split_fields = true;
                        }
                    }

                    let value = if capture {
                        self.capture(argument, name, representation, origin, &mut lets)?
                    } else {
                        self.strict(argument, name, representation, origin, &mut lets)?
                    };

                    if !self.match_pattern(storage, &mut inner.bindings, pattern, value)? {
                        return None;
                    }
                }

                if arguments.len() < parameters.len() {
                    let partial = Value::Closure {
                        environment: inner,
                        patterns,
                        offset: offset + arguments.len(),
                        body,
                        kind,
                    };
                    let partial = self.values.alloc(partial);
                    let result = self.wrap(lets, partial);
                    return Some(self.reduce(result));
                }

                if self.specialize_workers && self.shared.borrow().contains_key(&function) {
                    self.callbacks += 1;
                }

                (self.evaluate(&inner, body)?, arguments.get(parameters.len()..)?)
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
                self.callbacks += 2;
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
