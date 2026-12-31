use std::rc::Rc;
use std::sync::Arc;

use crate::tree::{ExpressionKind, GlobalId, Literal, PatternKind, Representation};

use super::{
    Evaluator, InlineHint, KnownTerm, Lambda, LocalBinding, Receiver, SharedValue, Value, file,
};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    pub fn apply(
        &self,
        function: SharedValue,
        arguments: Vec<SharedValue>,
        uncurried: bool,
        synthetic: bool,
    ) -> Option<SharedValue> {
        self.tick()?;
        let depth = self.depth.get();
        if depth >= 48 {
            return None;
        }

        let reductions = self.reductions.get();
        let callbacks = self.callbacks.get();
        let preferred = self.preferred.get();
        let built_record = self.built_record.get();
        self.depth.set(depth + 1);
        let result = self.apply_inner(&function, &arguments, uncurried, synthetic);
        self.depth.set(depth);

        if result.is_some() {
            return result;
        }

        self.reductions.set(reductions);
        self.callbacks.set(callbacks);
        self.preferred.set(preferred);
        self.built_record.set(built_record);

        if matches!(function.as_ref(), Value::Closure(..))
            && self.shared.borrow().contains_key(&Rc::as_ptr(&function))
        {
            return None;
        }

        Some(Rc::new(Value::Call {
            function,
            arguments,
            uncurried,
            synthetic,
            origin: self.call_origin.get(),
        }))
    }

    fn apply_inner(
        &self,
        function: &SharedValue,
        arguments: &[SharedValue],
        uncurried: bool,
        synthetic: bool,
    ) -> Option<SharedValue> {
        let mut lets = Vec::new();

        if self.specialize_builders
            && !uncurried
            && let [argument] = arguments
            && let Value::Call { function: copy, arguments: source, uncurried: false, .. } =
                argument.as_ref()
            && let Value::Global(global) = copy.as_ref()
            && let GlobalId::Term(file, term) = global.id
            && self.context.functional_core.known_terms.get(&(file, term))
                == Some(&KnownTerm::RecordBuilderCopyRecord)
            && let [record] = source.as_slice()
            && let Some(result) = self.build_record(function, Some((record, argument)))
        {
            return Some(self.reduce(result));
        }

        let (value, remaining) = match function.as_ref() {
            Value::Call { .. } => {
                let (callback, arity, expects_uncurried) = self.stable_adapter(function)?;
                if uncurried != expects_uncurried || arguments.len() != arity {
                    return None;
                }

                let mut actual = Vec::with_capacity(arity);
                for argument in arguments {
                    actual.push(self.strict(
                        Rc::clone(argument),
                        "argument",
                        Representation::Uniform,
                        self.call_origin.get(),
                        &mut lets,
                    )?);
                }

                let result = self.apply(Rc::clone(callback), actual, !uncurried, false)?;
                self.detach_callback(callback);
                return Some(self.reduce(self.wrap(lets, result)));
            }
            Value::Method(InlineHint::Preferred(minimum), member) => {
                let result = self.apply_inner(member, arguments, uncurried, synthetic)?;
                if arguments.len() >= *minimum {
                    self.preferred.set(true);
                } else if matches!(result.as_ref(), Value::Closure(..)) {
                    let hint = InlineHint::Preferred(minimum - arguments.len());
                    return Some(Rc::new(Value::Method(hint, result)));
                }

                return Some(result);
            }
            Value::Method(InlineHint::Explicit(minimum), member) => {
                if arguments.len() < *minimum {
                    let Value::Closure(_, patterns, offset, ..) = member.as_ref() else {
                        return None;
                    };
                    if *minimum == usize::MAX || arguments.len() >= patterns.len() - offset {
                        return None;
                    }

                    let partial = self.apply_inner(member, arguments, uncurried, synthetic)?;
                    let hint = InlineHint::Explicit(minimum - arguments.len());
                    return Some(Rc::new(Value::Method(hint, partial)));
                }

                let result =
                    self.apply(Rc::clone(member), arguments.to_vec(), uncurried, synthetic)?;
                self.forced.set(true);
                return Some(result);
            }
            Value::Saved(original, value) => {
                let callbacks = self.callbacks.get();
                let result = self.apply_inner(value, arguments, uncurried, synthetic)?;
                if let Value::Local(parameter, _) = original.as_ref() {
                    self.uses.borrow_mut().entry(parameter.id).or_default();
                }

                if let Value::Closure(_, patterns, offset, ..) = value.as_ref()
                    && let Some(parameters) = patterns.get(*offset..)
                    && arguments.len() >= parameters.len()
                {
                    self.callbacks.set(callbacks + parameters.len());
                }
                return Some(result);
            }
            Value::Let(binding, body) => {
                let value =
                    self.apply(Rc::clone(body), arguments.to_vec(), uncurried, synthetic)?;
                let result = Rc::new(Value::Let(LocalBinding::clone(binding), value));
                if body.is_record_projection() {
                    return Some(self.reduce(result));
                }

                return Some(result);
            }
            Value::Recursive(binding, body) => {
                let value =
                    self.apply(Rc::clone(body), arguments.to_vec(), uncurried, synthetic)?;
                return Some(Rc::new(Value::Recursive(LocalBinding::clone(binding), value)));
            }
            Value::Global(global) => {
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
                    self.builder_seen.set(true);
                }

                if self.specialize_builders {
                    let record = match (known, uncurried, arguments) {
                        (Some(KnownTerm::RecordBuilderBuildFromScratch), false, [builder]) => {
                            self.definition(global, arguments.len())?;
                            self.build_record(builder, None)
                        }
                        (Some(KnownTerm::RecordUnsafeUnionUnsafeUnionFn), true, [left, right]) => {
                            let module = self.module(file(global.id))?;
                            let hint = self.definitions.directives.imported(&module, global);
                            if let Some(InlineHint::Explicit(minimum)) = hint
                                && arguments.len() < minimum
                            {
                                return None;
                            }

                            self.union_records(left, right)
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
                        && matches!(argument.as_ref(), Value::Global(_))
                        && self.stable(argument)
                    {
                        return Some(self.reduce(Rc::new(Value::Call {
                            function: Rc::clone(function),
                            arguments: arguments.to_vec(),
                            uncurried: false,
                            synthetic: true,
                            origin: self.call_origin.get(),
                        })));
                    }
                }

                let value = self.unfold(global, arguments.len())?;
                match value.as_ref() {
                    Value::Global(target) => {
                        if self.is_qualified(function) {
                            if self.changes_receiver(target, Receiver::Namespace(file(global.id))) {
                                return None;
                            }

                            self.qualified.borrow_mut().push(Rc::clone(&value));
                        }

                        let call = self.apply(value, arguments.to_vec(), uncurried, synthetic)?;
                        return Some(self.reduce(call));
                    }
                    Value::Closure(..) => {
                        let result = self.apply_inner(&value, arguments, uncurried, synthetic)?;

                        if known.is_some_and(KnownTerm::unfold_as_method)
                            && let [dictionary] = arguments
                            && matches!(dictionary.as_ref(), Value::Global(_))
                            && self.stable(dictionary)
                            && matches!(result.as_ref(), Value::Closure(..))
                        {
                            let original = Value::Call {
                                function: Rc::clone(function),
                                arguments: arguments.to_vec(),
                                uncurried,
                                synthetic,
                                origin: self.call_origin.get(),
                            };
                            return Some(Rc::new(Value::Saved(Rc::new(original), result)));
                        }

                        return Some(self.methods(global, arguments, result));
                    }
                    Value::Method(..) => {
                        return self.apply_inner(&value, arguments, uncurried, synthetic);
                    }
                    Value::Call { function: head, arguments: prefix, uncurried: false, .. }
                        if !uncurried =>
                    {
                        let actual = prefix.iter().chain(arguments).cloned().collect();
                        return self.apply(Rc::clone(head), actual, false, synthetic);
                    }
                    _ => return None,
                }
            }
            Value::Closure(environment, patterns, offset, body, kind) => {
                let parameters = patterns.get(*offset..)?;
                if (*kind == Lambda::Uncurried) != uncurried
                    || (uncurried && parameters.len() != arguments.len())
                {
                    return None;
                }

                if let [argument] = arguments
                    && parameters.len() == 1
                {
                    match argument.as_ref() {
                        Value::Case(scrutinees, arms) => {
                            let branches = arms.iter().map(|(arm_patterns, value, origin)| {
                                let result = self.apply(
                                    Rc::clone(function),
                                    vec![Rc::clone(value)],
                                    uncurried,
                                    synthetic,
                                )?;

                                Some((arm_patterns.clone(), result, *origin))
                            });
                            let branches = branches.collect::<Option<_>>()?;

                            return Some(Rc::new(Value::Case(scrutinees.clone(), branches)));
                        }
                        Value::Branch(condition, yes, no) => {
                            let yes = self.apply(
                                Rc::clone(function),
                                vec![Rc::clone(yes)],
                                uncurried,
                                synthetic,
                            )?;
                            let no = self.apply(
                                Rc::clone(function),
                                vec![Rc::clone(no)],
                                uncurried,
                                synthetic,
                            )?;
                            return Some(Rc::new(Value::Branch(Rc::clone(condition), yes, no)));
                        }
                        _ => (),
                    }
                }

                let storage = self.storage(environment);
                let mut inner = environment.nested(parameters.len().min(arguments.len()));
                for (&pattern, argument) in parameters.iter().zip(arguments) {
                    let (name, representation) = match &storage[pattern].kind {
                        PatternKind::Variable(parameter) => {
                            (parameter.name.as_str(), parameter.representation)
                        }
                        _ => ("arg", Representation::Uniform),
                    };

                    let known = match argument.as_ref() {
                        Value::Saved(_, value) => value.as_ref(),
                        value => value,
                    };
                    let capture =
                        matches!(storage[*body].kind, ExpressionKind::UncurriedAbstraction { .. })
                            && matches!(storage[pattern].kind, PatternKind::Variable(_))
                            && matches!(known, Value::Construct(..));

                    let argument = Rc::clone(argument);
                    let origin = self.call_origin.get();
                    let value = if capture {
                        self.capture(argument, name, representation, origin, &mut lets)?
                    } else {
                        self.strict(argument, name, representation, origin, &mut lets)?
                    };

                    if !self.match_pattern(storage, &mut inner.bindings, pattern, &value)? {
                        return None;
                    }
                }

                if arguments.len() < parameters.len() {
                    let partial = Value::Closure(
                        inner,
                        Arc::clone(patterns),
                        offset + arguments.len(),
                        *body,
                        *kind,
                    );
                    return Some(self.reduce(self.wrap(lets, Rc::new(partial))));
                }

                (self.evaluate(&inner, *body)?, arguments.get(parameters.len()..)?)
            }
            Value::Getter(field) if !uncurried => {
                let (record, remaining) = arguments.split_first()?;
                (self.project(Rc::clone(record), field)?, remaining)
            }
            Value::Void(None, _) if !uncurried => {
                let [action] = arguments else { return None };
                let value = Value::Void(Some(Rc::clone(action)), self.call_origin.get());
                return Some(self.reduce(Rc::new(value)));
            }
            Value::Reflect(literal) if !uncurried => {
                let (proxy, remaining) = arguments.split_first()?;
                self.strict(
                    Rc::clone(proxy),
                    "proxy",
                    Representation::Heap,
                    self.call_origin.get(),
                    &mut lets,
                )?;
                let value = Value::Literal(Literal::clone(literal), self.call_origin.get());
                (Rc::new(value), remaining)
            }
            Value::Primitive(operator) if !uncurried => {
                let [left, right, remaining @ ..] = arguments else { return None };
                self.callbacks.set(self.callbacks.get() + 2);
                (self.binary(*operator, Rc::clone(left), Rc::clone(right)), remaining)
            }
            _ => return None,
        };

        let result = if remaining.is_empty() {
            value
        } else {
            if value.is_record_projection() || self.adapts_record_field(&value) {
                return None;
            }

            self.apply(value, remaining.to_vec(), false, synthetic)?
        };

        Some(self.reduce(self.wrap(lets, result)))
    }
}
