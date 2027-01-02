use std::sync::Arc;

use functional::optimize::{local_uses, reachable_expressions};
use functional::tree::{
    Binding, Declaration, DeclarationKind, EffExpression, EffectExpression, ExpressionId,
    ExpressionKind, Global, Origin, Parameter, Representation,
};
use itertools::Itertools;
use rustc_hash::FxHashMap;

use crate::known::{KnownInstance, KnownStepConstructors, KnownTerm};
use crate::{Context, ConversionError, ConversionResult};

#[derive(Clone, Copy)]
enum EffOperation {
    Pure,
    LiftEffect,
    Service,
    Provide,
    Map,
    Apply,
    KeepFirst,
    KeepSecond,
    Bind,
    Fail,
    Catch,
    MapError,
    Attempt,
    When,
}

#[derive(Clone)]
enum Continuation {
    Inline { parameter: Parameter, body: ExpressionId, origin: Option<Origin> },
    Join { function: Parameter },
}

#[derive(Clone, Copy, Default)]
struct StatementEffects {
    performs: bool,
    controls: bool,
}

impl<'c, Q> Context<'c, Q>
where
    Q: checking::ExternalQueries,
{
    pub(super) fn known_eff_application(
        &mut self,
        known: KnownTerm,
        arguments: &[ExpressionId],
    ) -> ConversionResult<Option<ExpressionId>> {
        let mut selected = None;
        for (function, arity, operation) in [
            (KnownTerm::IrisEffectEffLiftEffect, 1, EffOperation::LiftEffect),
            (KnownTerm::IrisEffectEffService, 1, EffOperation::Service),
            (KnownTerm::IrisEffectEffProvide, 2, EffOperation::Provide),
            (KnownTerm::IrisEffectEffFail, 1, EffOperation::Fail),
            (KnownTerm::IrisEffectEffCatch, 2, EffOperation::Catch),
            (KnownTerm::IrisEffectEffMapError, 2, EffOperation::MapError),
            (KnownTerm::IrisEffectEffAttempt, 1, EffOperation::Attempt),
        ] {
            if arguments.len() == arity && known == function {
                selected = Some((operation, arguments.to_vec()));
                break;
            }
        }
        for (member, instance, arity, operation) in [
            (
                KnownTerm::ControlApplicativePure,
                KnownInstance::ApplicativeEff,
                1,
                EffOperation::Pure,
            ),
            (KnownTerm::DataFunctorMap, KnownInstance::FunctorEff, 2, EffOperation::Map),
            (KnownTerm::ControlApplyApply, KnownInstance::ApplyEff, 2, EffOperation::Apply),
            (KnownTerm::ControlBindBind, KnownInstance::BindEff, 2, EffOperation::Bind),
        ] {
            if selected.is_none()
                && let Some(operands) =
                    self.known_instance_member_arguments(known, arguments, member, instance)
                && operands.len() == arity
            {
                selected = Some((operation, operands.to_vec()));
            }
        }
        for (function, operation) in [
            (KnownTerm::ControlApplyApplyFirst, EffOperation::KeepFirst),
            (KnownTerm::ControlApplyApplySecond, EffOperation::KeepSecond),
        ] {
            if selected.is_none()
                && known == function
                && let [dictionary, operands @ ..] = arguments
                && operands.len() == 2
                && self.known_instance(*dictionary) == Some(KnownInstance::ApplyEff)
            {
                selected = Some((operation, operands.to_vec()));
            }
        }
        if selected.is_none()
            && let Some((action, continuation)) =
                self.known_discard_arguments(known, arguments, |context, dictionary| {
                    context.known_instance(dictionary) == Some(KnownInstance::BindEff)
                })
        {
            selected = Some((EffOperation::Bind, vec![action, continuation]));
        }
        if selected.is_none()
            && let Some((condition, action)) =
                self.known_conditional_arguments(known, arguments, |context, dictionary| {
                    context.known_instance(dictionary) == Some(KnownInstance::ApplicativeEff)
                })
            && let Some(unit) = self.unit_value()?
        {
            selected = Some((EffOperation::When, vec![condition, action, unit]));
        }
        let Some((operation, operands)) = selected else { return Ok(None) };
        if self.functional_core.known_step_constructors.is_none() {
            return Ok(None);
        }
        self.lower_eff(operation, &operands).map(Some)
    }

    fn lowering_constructor_value<F, A>(&mut self, constructor: F, arguments: A) -> ExpressionId
    where
        F: Fn(&KnownStepConstructors) -> &Global,
        A: IntoIterator<Item = ExpressionId>,
    {
        let Some(constructors) = &self.functional_core.known_step_constructors else {
            unreachable!("invariant violated: Eff lowering without its constructors")
        };
        let global = constructor(constructors).clone();
        self.constructor_value(&global, arguments)
    }

    fn lower_eff(
        &mut self,
        operation: EffOperation,
        operands: &[ExpressionId],
    ) -> ConversionResult<ExpressionId> {
        let (operands, bindings) =
            self.construction_operands(operands, |kind| match operation {
                EffOperation::Service => {
                    matches!(
                        kind,
                        ExpressionKind::SynthesizedEvidence { .. } | ExpressionKind::Record { .. }
                    )
                }
                _ => matches!(kind, ExpressionKind::Eff(EffExpression::Program { .. })),
            })?;

        let parameter = self.builder.fresh_parameter("environment".into(), Representation::Heap)?;
        let environment =
            self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
        let body = match (operation, operands.as_slice()) {
            (EffOperation::Pure, [value]) => *value,
            (EffOperation::Service, [dictionary]) => {
                let getter = self.service_getter(*dictionary)?;
                self.apply_eff_operand(getter, environment)?
            }
            (EffOperation::LiftEffect, [action]) => {
                self.builder.expression(ExpressionKind::Eff(EffExpression::Effect(*action)))
            }
            (EffOperation::Provide, [provided, program]) => {
                self.execute_eff(*program, *provided)?
            }
            (EffOperation::Bind, [program, continuation]) => {
                let value = self.execute_eff(*program, environment)?;
                let origin = self.builder.storage[*continuation].origin.or(self.builder.origin);
                let (parameter, continuation) = self.bound_continuation(*continuation)?;
                let body = self.execute_eff(continuation, environment)?;
                let binding = Binding { parameter, expression: value, source_order: 0, origin };
                self.eff_bindings(vec![binding], body)
            }
            (EffOperation::Map, [function, program]) => {
                let value = self.execute_eff(*program, environment)?;
                let parameter =
                    self.builder.fresh_parameter("mappedValue".into(), Representation::Uniform)?;
                let local =
                    self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
                let body = self.apply_eff_operand(*function, local)?;
                let binding = Binding {
                    parameter,
                    expression: value,
                    source_order: 0,
                    origin: self.builder.origin,
                };
                self.eff_bindings(vec![binding], body)
            }
            (EffOperation::Apply, [function, argument]) => {
                let (function, function_local) = self.sequenced_value(
                    *function,
                    environment,
                    "appliedFunction",
                    Representation::Heap,
                    0,
                )?;
                let (argument, argument_local) = self.sequenced_value(
                    *argument,
                    environment,
                    "appliedArgument",
                    Representation::Uniform,
                    1,
                )?;
                let body = self.application(function_local, [argument_local])?;
                self.eff_bindings(vec![function, argument], body)
            }
            (EffOperation::KeepFirst | EffOperation::KeepSecond, [first, second]) => {
                let (first, first_local) = self.sequenced_value(
                    *first,
                    environment,
                    "firstValue",
                    Representation::Uniform,
                    0,
                )?;
                let (second, second_local) = self.sequenced_value(
                    *second,
                    environment,
                    "secondValue",
                    Representation::Uniform,
                    1,
                )?;
                let body = match operation {
                    EffOperation::KeepFirst => first_local,
                    _ => second_local,
                };
                self.eff_bindings(vec![first, second], body)
            }
            (EffOperation::When, [condition, action, unit]) => {
                let then = self.execute_eff(*action, environment)?;
                let conditional =
                    ExpressionKind::IfThenElse { condition: *condition, then, else_: *unit };
                self.builder.expression(conditional)
            }
            (EffOperation::Fail, [error]) => {
                self.builder.expression(ExpressionKind::Eff(EffExpression::Fail(*error)))
            }
            (EffOperation::Catch, [program, handler]) => {
                let body = self.execute_eff(*program, environment)?;
                let parameter =
                    self.builder.fresh_parameter("caughtError".into(), Representation::Uniform)?;
                let error =
                    self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
                let handler = self.apply_eff_operand(*handler, error)?;
                let handler = self.execute_eff(handler, environment)?;
                let catch = EffExpression::Catch { body, parameter, handler };
                self.builder.expression(ExpressionKind::Eff(catch))
            }
            (EffOperation::MapError, [function, program]) => {
                let body = self.execute_eff(*program, environment)?;
                let parameter =
                    self.builder.fresh_parameter("caughtError".into(), Representation::Uniform)?;
                let error =
                    self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
                let error = self.apply_eff_operand(*function, error)?;
                let handler =
                    self.builder.expression(ExpressionKind::Eff(EffExpression::Fail(error)));
                let catch = EffExpression::Catch { body, parameter, handler };
                self.builder.expression(ExpressionKind::Eff(catch))
            }
            (EffOperation::Attempt, [program]) => {
                let value = self.execute_eff(*program, environment)?;
                let parameter =
                    self.builder.fresh_parameter("attemptValue".into(), Representation::Uniform)?;
                let local =
                    self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
                let succeeded =
                    self.lowering_constructor_value(|constructors| &constructors.right, [local]);
                let binding = Binding {
                    parameter,
                    expression: value,
                    source_order: 0,
                    origin: self.builder.origin,
                };
                let body = self.eff_bindings(vec![binding], succeeded);
                let parameter =
                    self.builder.fresh_parameter("caughtError".into(), Representation::Uniform)?;
                let error =
                    self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
                let handler =
                    self.lowering_constructor_value(|constructors| &constructors.left, [error]);
                let catch = EffExpression::Catch { body, parameter, handler };
                self.builder.expression(ExpressionKind::Eff(catch))
            }
            _ => unreachable!("invariant violated: invalid Eff application"),
        };
        let program = EffExpression::Program { environment: parameter, body };
        let program = self.builder.expression(ExpressionKind::Eff(program));
        Ok(self.eff_bindings(bindings, program))
    }

    fn sequenced_value(
        &mut self,
        program: ExpressionId,
        environment: ExpressionId,
        name: &str,
        representation: Representation,
        source_order: usize,
    ) -> ConversionResult<(Binding, ExpressionId)> {
        let expression = self.execute_eff(program, environment)?;
        let parameter = self.builder.fresh_parameter(name.into(), representation)?;
        let local = self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
        Ok((Binding { parameter, expression, source_order, origin: self.builder.origin }, local))
    }

    fn execute_eff(
        &mut self,
        program: ExpressionId,
        environment: ExpressionId,
    ) -> ConversionResult<ExpressionId> {
        let origin = self.builder.storage[program].origin;
        self.with_origin(origin, |context| match context.builder.storage[program].kind.clone() {
            ExpressionKind::Eff(EffExpression::Program { environment: parameter, body }) => {
                if local_uses(&context.builder.storage, body, parameter.id) == 0 {
                    return Ok(body);
                }
                let binding =
                    Binding { parameter, expression: environment, source_order: 0, origin: None };
                Ok(context.eff_bindings(vec![binding], body))
            }
            ExpressionKind::Let { recursive, bindings, body } => {
                let body = context.execute_eff(body, environment)?;
                Ok(context.builder.expression(ExpressionKind::Let { recursive, bindings, body }))
            }
            ExpressionKind::LetPattern { pattern, value, body } => {
                let body = context.execute_eff(body, environment)?;
                Ok(context.builder.expression(ExpressionKind::LetPattern { pattern, value, body }))
            }
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                let then = context.execute_eff(then, environment)?;
                let else_ = context.execute_eff(else_, environment)?;
                Ok(context.builder.expression(ExpressionKind::IfThenElse {
                    condition,
                    then,
                    else_,
                }))
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                let mut alternatives = alternatives.to_vec();
                for alternative in &mut alternatives {
                    alternative.expression =
                        context.execute_eff(alternative.expression, environment)?;
                }
                let alternatives = alternatives.into();
                Ok(context.builder.expression(ExpressionKind::Case { scrutinees, alternatives }))
            }
            ExpressionKind::Guarded { alternatives } => {
                let mut alternatives = alternatives.to_vec();
                for alternative in &mut alternatives {
                    alternative.expression =
                        context.execute_eff(alternative.expression, environment)?;
                }
                let alternatives = alternatives.into();
                Ok(context.builder.expression(ExpressionKind::Guarded { alternatives }))
            }
            _ => {
                let step = context.application(program, [environment])?;
                Ok(context.builder.expression(ExpressionKind::Eff(EffExpression::Step(step))))
            }
        })
    }

    pub(super) fn lower_eff_programs(
        &mut self,
        declarations: &[Declaration],
    ) -> ConversionResult<()> {
        let roots = declarations.iter().filter_map(|declaration| match declaration.kind {
            DeclarationKind::Value(expression) => Some(expression),
            DeclarationKind::Constructor { .. } | DeclarationKind::Foreign { .. } => None,
        });
        let reachable = reachable_expressions(&self.builder.storage, roots);
        let programs = reachable.iter().filter(|expression| {
            matches!(
                self.builder.storage[*expression].kind,
                ExpressionKind::Eff(EffExpression::Program { .. })
            )
        });
        let programs = programs.collect_vec();
        let mut effects = FxHashMap::default();
        for program in programs {
            let ExpressionKind::Eff(EffExpression::Program { environment, body }) =
                self.builder.storage[program].kind.clone()
            else {
                unreachable!("invariant violated: Eff program changed before lowering")
            };
            let origin = self.builder.storage[program].origin;
            let lowered = self.with_origin(origin, |context| {
                let effect = context.sequence_statement(body, None, &mut effects)?;
                let step = context.deferred_step(effect);
                Ok::<_, ConversionError>(context.builder.parameter_abstraction([environment], step))
            })?;
            let kind = ExpressionKind::clone(&self.builder.storage[lowered].kind);
            self.builder.storage.replace_expression_kind(program, kind);
        }
        Ok(())
    }

    fn statement_effects(
        &self,
        expression: ExpressionId,
        effects: &mut FxHashMap<ExpressionId, StatementEffects>,
    ) -> StatementEffects {
        if let Some(&cached) = effects.get(&expression) {
            return cached;
        }
        let mut children = Vec::new();
        let mut result = StatementEffects::default();
        match &self.builder.storage[expression].kind {
            ExpressionKind::Eff(EffExpression::Effect(_)) => result.performs = true,
            ExpressionKind::Eff(
                EffExpression::Step(_) | EffExpression::Fail(_) | EffExpression::Catch { .. },
            ) => result.controls = true,
            ExpressionKind::Let { bindings, body, .. } => {
                children.extend(bindings.iter().map(|binding| binding.expression));
                children.push(*body);
            }
            ExpressionKind::LetPattern { body, .. } => children.push(*body),
            ExpressionKind::IfThenElse { then, else_, .. } => children.extend([*then, *else_]),
            ExpressionKind::Case { alternatives, .. } => {
                children.extend(alternatives.iter().map(|alternative| alternative.expression));
            }
            ExpressionKind::Guarded { alternatives } => {
                children.extend(alternatives.iter().map(|alternative| alternative.expression));
            }
            _ => {}
        }
        for child in children {
            let child = self.statement_effects(child, effects);
            result.performs |= child.performs;
            result.controls |= child.controls;
        }
        effects.insert(expression, result);
        result
    }

    fn sequence_statement(
        &mut self,
        expression: ExpressionId,
        continuation: Option<Continuation>,
        effects: &mut FxHashMap<ExpressionId, StatementEffects>,
    ) -> ConversionResult<ExpressionId> {
        let origin = self.builder.storage[expression].origin;
        self.with_origin(origin, |context| {
            let statement = context.statement_effects(expression, effects);
            let needs_sequencing = match context.builder.storage[expression].kind {
                ExpressionKind::Guarded { .. } => {
                    !matches!(continuation, Some(Continuation::Inline { .. }))
                }
                ExpressionKind::Let { recursive: false, .. } => statement.performs,
                _ => false,
            };

            if !statement.controls && !needs_sequencing {
                if !statement.performs {
                    return Ok(context.finish_statement(expression, continuation));
                }
                let action = context.statement_action(expression, effects)?;
                let (parameter, body, origin) = match continuation {
                    Some(Continuation::Inline { parameter, body, origin }) => {
                        (parameter, body, origin)
                    }
                    continuation => {
                        let parameter = context
                            .builder
                            .fresh_parameter("value".into(), Representation::Uniform)?;
                        let value = context
                            .builder
                            .expression(ExpressionKind::Local { parameter: parameter.clone() });
                        (parameter, context.finish_statement(value, continuation), None)
                    }
                };
                let effect = EffectExpression::Bind { action, parameter, body };
                return Ok(context.with_origin(origin, |context| {
                    context.builder.expression(ExpressionKind::Effect { effect })
                }));
            }
            match context.builder.storage[expression].kind.clone() {
                ExpressionKind::Eff(EffExpression::Step(step)) => {
                    context.suspend(step, continuation)
                }
                ExpressionKind::Eff(EffExpression::Fail(error)) => {
                    let step = context
                        .lowering_constructor_value(|constructors| &constructors.throw, [error]);
                    Ok(context.builder.expression(ExpressionKind::Effect {
                        effect: EffectExpression::Pure(step),
                    }))
                }
                ExpressionKind::Eff(EffExpression::Catch { body, parameter, handler }) => {
                    let body = context.sequence_statement(body, None, effects)?;
                    let body = context.resumed_step(body);
                    let handler = context.sequence_statement(handler, None, effects)?;
                    let handler = context.resumed_step(handler);
                    let handler = context.builder.parameter_abstraction([parameter], handler);
                    let step = context.lowering_constructor_value(
                        |constructors| &constructors.catch,
                        [body, handler],
                    );
                    context.suspend(step, continuation)
                }
                ExpressionKind::Let { recursive: false, bindings, body } => {
                    let mut sequenced = context.sequence_statement(body, continuation, effects)?;
                    for binding in context.flattened_bindings(&bindings).iter().rev() {
                        let continuation = Continuation::Inline {
                            parameter: binding.parameter.clone(),
                            body: sequenced,
                            origin: binding.origin,
                        };
                        sequenced = context.sequence_statement(
                            binding.expression,
                            Some(continuation),
                            effects,
                        )?;
                    }
                    Ok(sequenced)
                }
                ExpressionKind::Let { recursive: true, bindings, body } => {
                    let body = context.sequence_statement(body, continuation, effects)?;
                    Ok(context.builder.expression(ExpressionKind::Let {
                        recursive: true,
                        bindings,
                        body,
                    }))
                }
                ExpressionKind::LetPattern { pattern, value, body } => {
                    let body = context.sequence_statement(body, continuation, effects)?;
                    Ok(context.builder.expression(ExpressionKind::LetPattern {
                        pattern,
                        value,
                        body,
                    }))
                }
                ExpressionKind::IfThenElse { condition, then, else_ } => {
                    context.join_branches(continuation, |context, continuation| {
                        let then =
                            context.sequence_statement(then, continuation.clone(), effects)?;
                        let else_ = context.sequence_statement(else_, continuation, effects)?;
                        Ok(ExpressionKind::IfThenElse { condition, then, else_ })
                    })
                }
                ExpressionKind::Case { scrutinees, alternatives } => {
                    context.join_branches(continuation, |context, continuation| {
                        let mut alternatives = alternatives.to_vec();
                        for alternative in &mut alternatives {
                            alternative.expression = context.sequence_statement(
                                alternative.expression,
                                continuation.clone(),
                                effects,
                            )?;
                        }
                        let alternatives = alternatives.into();
                        Ok(ExpressionKind::Case { scrutinees, alternatives })
                    })
                }
                ExpressionKind::Guarded { alternatives } => {
                    context.join_branches(continuation, |context, continuation| {
                        let mut alternatives = alternatives.to_vec();
                        for alternative in &mut alternatives {
                            alternative.expression = context.sequence_statement(
                                alternative.expression,
                                continuation.clone(),
                                effects,
                            )?;
                        }
                        Ok(ExpressionKind::Guarded { alternatives: alternatives.into() })
                    })
                }
                _ => unreachable!("invariant violated: Eff control flow outside a statement"),
            }
        })
    }

    fn flattened_bindings(&self, bindings: &[Binding]) -> Vec<Binding> {
        let mut flattened = Vec::with_capacity(bindings.len());
        let mut pending = bindings.iter().rev().cloned().collect_vec();
        while let Some(mut binding) = pending.pop() {
            if let ExpressionKind::Let { recursive: false, bindings: nested, body } =
                &self.builder.storage[binding.expression].kind
            {
                binding.expression = *body;
                pending.push(binding);
                pending.extend(nested.iter().rev().cloned());
                continue;
            }
            flattened.push(binding);
        }
        flattened
    }

    fn join_branches(
        &mut self,
        continuation: Option<Continuation>,
        branches: impl FnOnce(&mut Self, Option<Continuation>) -> ConversionResult<ExpressionKind>,
    ) -> ConversionResult<ExpressionId> {
        let Some(Continuation::Inline { parameter, body, origin }) = continuation else {
            let kind = branches(self, continuation)?;
            return Ok(self.builder.expression(kind));
        };
        let function = self.builder.fresh_parameter("join".into(), Representation::Heap)?;
        let join = self.with_origin(origin, |context| {
            context.builder.parameter_abstraction([parameter], body)
        });
        let kind = branches(self, Some(Continuation::Join { function: function.clone() }))?;
        let body = self.builder.expression(kind);
        let binding =
            Binding { parameter: function, expression: join, source_order: 0, origin: None };
        Ok(self.eff_bindings(vec![binding], body))
    }

    fn statement_action(
        &mut self,
        expression: ExpressionId,
        effects: &mut FxHashMap<ExpressionId, StatementEffects>,
    ) -> ConversionResult<ExpressionId> {
        if !self.statement_effects(expression, effects).performs
            && !matches!(self.builder.storage[expression].kind, ExpressionKind::Guarded { .. })
        {
            let effect = EffectExpression::Pure(expression);
            return Ok(self.builder.expression(ExpressionKind::Effect { effect }));
        }

        let origin = self.builder.storage[expression].origin;
        self.with_origin(origin, |context| {
            let kind = match context.builder.storage[expression].kind.clone() {
                ExpressionKind::Eff(EffExpression::Effect(action)) => return Ok(action),
                ExpressionKind::Let { recursive: false, bindings, body } => {
                    let mut action = context.statement_action(body, effects)?;
                    for binding in context.flattened_bindings(&bindings).iter().rev() {
                        action = if context.statement_effects(binding.expression, effects).performs
                        {
                            let bound = context.statement_action(binding.expression, effects)?;
                            let parameter = binding.parameter.clone();
                            let effect =
                                EffectExpression::Bind { action: bound, parameter, body: action };
                            context.with_origin(binding.origin, |context| {
                                context.builder.expression(ExpressionKind::Effect { effect })
                            })
                        } else {
                            context.eff_bindings(vec![binding.clone()], action)
                        };
                    }
                    return Ok(action);
                }
                ExpressionKind::Let { recursive: true, bindings, body } => {
                    let body = context.statement_action(body, effects)?;
                    ExpressionKind::Let { recursive: true, bindings, body }
                }
                ExpressionKind::LetPattern { pattern, value, body } => {
                    let body = context.statement_action(body, effects)?;
                    ExpressionKind::LetPattern { pattern, value, body }
                }
                ExpressionKind::IfThenElse { condition, then, else_ } => {
                    let then = context.statement_action(then, effects)?;
                    let else_ = context.statement_action(else_, effects)?;
                    ExpressionKind::IfThenElse { condition, then, else_ }
                }
                ExpressionKind::Case { scrutinees, alternatives } => {
                    let mut alternatives = alternatives.to_vec();
                    for alternative in &mut alternatives {
                        alternative.expression =
                            context.statement_action(alternative.expression, effects)?;
                    }
                    ExpressionKind::Case { scrutinees, alternatives: alternatives.into() }
                }
                ExpressionKind::Guarded { alternatives } => {
                    let mut alternatives = alternatives.to_vec();
                    for alternative in &mut alternatives {
                        alternative.expression =
                            context.statement_action(alternative.expression, effects)?;
                    }
                    ExpressionKind::Guarded { alternatives: alternatives.into() }
                }
                _ => unreachable!("invariant violated: Eff effect outside a statement"),
            };
            Ok(context.builder.expression(kind))
        })
    }

    fn finish_statement(
        &mut self,
        value: ExpressionId,
        continuation: Option<Continuation>,
    ) -> ExpressionId {
        match continuation {
            None => {
                let step =
                    self.lowering_constructor_value(|constructors| &constructors.pure, [value]);
                self.builder
                    .expression(ExpressionKind::Effect { effect: EffectExpression::Pure(step) })
            }
            Some(Continuation::Inline { parameter, body, origin }) => {
                let binding = Binding { parameter, expression: value, source_order: 0, origin };
                self.eff_bindings(vec![binding], body)
            }
            Some(Continuation::Join { function }) => {
                let function =
                    self.builder.expression(ExpressionKind::Local { parameter: function });
                self.builder.expression(ExpressionKind::Application {
                    function,
                    arguments: Arc::from([value]),
                    synthetic: true,
                })
            }
        }
    }

    fn suspend(
        &mut self,
        step: ExpressionId,
        continuation: Option<Continuation>,
    ) -> ConversionResult<ExpressionId> {
        let step = match continuation {
            None => step,
            Some(Continuation::Inline { parameter, body, origin }) => {
                let body = self.resumed_step(body);
                let continuation = self.with_origin(origin, |context| {
                    context.builder.parameter_abstraction([parameter], body)
                });
                self.lowering_constructor_value(
                    |constructors| &constructors.bind,
                    [step, continuation],
                )
            }
            Some(continuation @ Continuation::Join { .. }) => {
                let parameter =
                    self.builder.fresh_parameter("value".into(), Representation::Uniform)?;
                let value =
                    self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
                let body = self.finish_statement(value, Some(continuation));
                let body = self.resumed_step(body);
                let continuation = self.builder.parameter_abstraction([parameter], body);
                self.lowering_constructor_value(
                    |constructors| &constructors.bind,
                    [step, continuation],
                )
            }
        };
        Ok(self.builder.expression(ExpressionKind::Effect { effect: EffectExpression::Pure(step) }))
    }

    fn deferred_step(&mut self, effect: ExpressionId) -> ExpressionId {
        if let ExpressionKind::Effect { effect: EffectExpression::Pure(step) } =
            self.builder.storage[effect].kind
            && self.constructs_step(step)
        {
            return step;
        }
        self.run_step(effect)
    }

    fn resumed_step(&mut self, effect: ExpressionId) -> ExpressionId {
        if let ExpressionKind::Effect { effect: EffectExpression::Pure(step) } =
            self.builder.storage[effect].kind
        {
            return step;
        }
        self.run_step(effect)
    }

    fn run_step(&mut self, effect: ExpressionId) -> ExpressionId {
        let body = self.executed_effect(effect);
        let thunk = ExpressionKind::UncurriedAbstraction { parameters: Arc::from([]), body };
        let thunk = self.builder.expression(thunk);
        self.lowering_constructor_value(|constructors| &constructors.run, [thunk])
    }

    fn executed_effect(&mut self, effect: ExpressionId) -> ExpressionId {
        let origin = self.builder.storage[effect].origin;
        self.with_origin(origin, |context| {
            let kind = match context.builder.storage[effect].kind.clone() {
                ExpressionKind::Let { recursive, bindings, body } => {
                    let body = context.executed_effect(body);
                    ExpressionKind::Let { recursive, bindings, body }
                }
                ExpressionKind::LetPattern { pattern, value, body } => {
                    let body = context.executed_effect(body);
                    ExpressionKind::LetPattern { pattern, value, body }
                }
                ExpressionKind::IfThenElse { condition, then, else_ } => {
                    let then = context.executed_effect(then);
                    let else_ = context.executed_effect(else_);
                    ExpressionKind::IfThenElse { condition, then, else_ }
                }
                ExpressionKind::Case { scrutinees, mut alternatives } => {
                    let alternatives_mut = Arc::make_mut(&mut alternatives);
                    for alternative in alternatives_mut {
                        alternative.expression = context.executed_effect(alternative.expression);
                    }
                    ExpressionKind::Case { scrutinees, alternatives }
                }
                ExpressionKind::Guarded { mut alternatives } => {
                    let alternatives_mut = Arc::make_mut(&mut alternatives);
                    for alternative in alternatives_mut {
                        alternative.expression = context.executed_effect(alternative.expression);
                    }
                    ExpressionKind::Guarded { alternatives }
                }
                _ => ExpressionKind::UncurriedApplication {
                    function: effect,
                    arguments: Arc::from([]),
                    synthetic: false,
                },
            };
            context.builder.expression(kind)
        })
    }

    fn constructs_step(&self, expression: ExpressionId) -> bool {
        let mut pending = vec![expression];
        while let Some(expression) = pending.pop() {
            match &self.builder.storage[expression].kind {
                ExpressionKind::Literal { .. }
                | ExpressionKind::Constructor { .. }
                | ExpressionKind::Global { .. }
                | ExpressionKind::Local { .. }
                | ExpressionKind::Abstraction { .. }
                | ExpressionKind::UncurriedAbstraction { .. }
                | ExpressionKind::Effect { .. } => {}
                ExpressionKind::Record { fields } => {
                    pending.extend(fields.iter().map(|field| field.expression));
                }
                ExpressionKind::Construct { arguments, .. } => {
                    pending.extend(arguments.iter().copied());
                }
                ExpressionKind::Project { record: value, .. }
                | ExpressionKind::Unary { value, .. } => pending.push(*value),
                ExpressionKind::Binary { left, right, .. } => pending.extend([*left, *right]),
                _ => return false,
            }
        }
        true
    }
}
