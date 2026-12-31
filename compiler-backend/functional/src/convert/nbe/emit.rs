use std::sync::Arc;

use crate::tree::{
    Binding, CaseAlternative, EffectExpression, ExpressionId, ExpressionKind, Field, Global,
    Literal, Parameter, PatternKind, RecordField, RecordUpdate, Representation,
    SynthesizedEvidence,
};

use super::{Context, ConversionResult, Lambda, SharedValue, Value, file};

pub fn emit<Q>(context: &mut Context<'_, Q>, value: &SharedValue) -> ConversionResult<ExpressionId>
where
    Q: checking::ExternalQueries,
{
    let origin = match value.as_ref() {
        Value::Local(_, origin)
        | Value::Literal(_, origin)
        | Value::Call { origin, .. }
        | Value::EffectCall(_, _, origin)
        | Value::LetPattern(_, _, _, origin)
        | Value::Void(_, origin)
        | Value::Bind(_, _, _, origin) => *origin,
        _ => None,
    };
    context.with_origin(origin, |context| emit_expression(context, value))
}

fn emit_expression<Q>(
    context: &mut Context<'_, Q>,
    value: &SharedValue,
) -> ConversionResult<ExpressionId>
where
    Q: checking::ExternalQueries,
{
    let kind = match value.as_ref() {
        Value::Original(id) => return Ok(*id),
        Value::Global(global) => {
            context.register_dependency(file(global.id), None)?;
            ExpressionKind::Global { global: Global::clone(global) }
        }
        Value::Local(parameter, _) => {
            ExpressionKind::Local { parameter: Parameter::clone(parameter) }
        }
        Value::LetPattern(pattern, parameter, body, _) => ExpressionKind::LetPattern {
            pattern: *pattern,
            value: context
                .expression(ExpressionKind::Local { parameter: Parameter::clone(parameter) }),
            body: *body,
        },
        Value::Literal(literal, _) => ExpressionKind::Literal { literal: Literal::clone(literal) },
        Value::Evidence(evidence) => {
            ExpressionKind::SynthesizedEvidence { evidence: SynthesizedEvidence::clone(evidence) }
        }
        Value::Trivial => ExpressionKind::TrivialEvidence,
        Value::Lambda(parameters, body, kind) => {
            let parameters = parameters
                .iter()
                .map(|parameter| {
                    context.pattern(PatternKind::Variable(Parameter::clone(parameter)))
                })
                .collect();
            let body = emit(context, body)?;

            match kind {
                Lambda::Uncurried => ExpressionKind::UncurriedAbstraction { parameters, body },
                _ => ExpressionKind::Abstraction {
                    parameters,
                    body,
                    implicit: *kind == Lambda::Implicit,
                },
            }
        }
        Value::Let(local, body) | Value::Recursive(local, body) => {
            let recursive = matches!(value.as_ref(), Value::Recursive(..));
            let expression = context.with_origin(local.origin, |ctx| emit(ctx, &local.value))?;
            let binding = Binding {
                parameter: Parameter::clone(&local.parameter),
                expression,
                source_order: 0,
                origin: local.origin.or(context.origin),
            };
            ExpressionKind::Let {
                recursive,
                bindings: Arc::from([binding]),
                body: emit(context, body)?,
            }
        }
        Value::Call { function, arguments, uncurried, synthetic, .. } => {
            let function = emit(context, function)?;
            let arguments = arguments
                .iter()
                .map(|value| emit(context, value))
                .collect::<ConversionResult<_>>()?;

            if *uncurried {
                ExpressionKind::UncurriedApplication { function, arguments, synthetic: *synthetic }
            } else {
                ExpressionKind::Application { function, arguments, synthetic: *synthetic }
            }
        }
        Value::Construct(global, arguments) => {
            context.register_dependency(file(global.id), None)?;
            let constructor =
                context.expression(ExpressionKind::Constructor { global: Global::clone(global) });
            let arguments = arguments
                .iter()
                .map(|value| emit(context, value))
                .collect::<ConversionResult<_>>()?;
            ExpressionKind::Construct { constructor, arguments }
        }
        Value::Record(fields) => {
            let fields = fields.iter().map(|(field, value)| {
                Ok(RecordField { field: Field::clone(field), expression: emit(context, value)? })
            });
            ExpressionKind::Record { fields: fields.collect::<ConversionResult<_>>()? }
        }
        Value::Update(record, fields) => {
            let record = match record {
                Some(record) => emit(context, record)?,
                None => context.expression(ExpressionKind::Record { fields: Arc::from([]) }),
            };
            let updates = fields.iter().map(|(field, value)| {
                Ok(RecordUpdate::Leaf {
                    field: Field::clone(field),
                    expression: emit(context, value)?,
                })
            });
            ExpressionKind::RecordUpdate {
                record,
                updates: updates.collect::<ConversionResult<_>>()?,
            }
        }
        Value::Write(record, field, value) => {
            let record = emit(context, record)?;
            let expression = emit(context, value)?;
            let write = RecordUpdate::Write { field: Field::clone(field), expression };
            ExpressionKind::RecordUpdate { record, updates: Arc::from([write]) }
        }
        Value::Array(items) => ExpressionKind::Array {
            elements: items
                .iter()
                .map(|value| emit(context, value))
                .collect::<ConversionResult<_>>()?,
        },
        Value::Project(value, field) => {
            ExpressionKind::Project { record: emit(context, value)?, field: Field::clone(field) }
        }
        Value::Index(array, index) => {
            ExpressionKind::Index { value: emit(context, array)?, index: emit(context, index)? }
        }
        Value::Case(values, arms) => {
            let scrutinees =
                values.iter().map(|value| emit(context, value)).collect::<ConversionResult<_>>()?;
            let alternatives = arms.iter().map(|(patterns, value, origin)| {
                context.with_origin(*origin, |context| {
                    let patterns = patterns.iter().map(|pattern| pattern.emit(context));
                    Ok(CaseAlternative {
                        patterns: patterns.collect::<ConversionResult<_>>()?,
                        expression: emit(context, value)?,
                        origin: context.origin,
                    })
                })
            });
            ExpressionKind::Case {
                scrutinees,
                alternatives: alternatives.collect::<ConversionResult<_>>()?,
            }
        }
        Value::Branch(condition, then, else_) => ExpressionKind::IfThenElse {
            condition: emit(context, condition)?,
            then: emit(context, then)?,
            else_: emit(context, else_)?,
        },
        Value::Unary(operator, value) => {
            ExpressionKind::Unary { operator: *operator, value: emit(context, value)? }
        }
        Value::Binary(operator, left, right) => ExpressionKind::Binary {
            operator: *operator,
            left: emit(context, left)?,
            right: emit(context, right)?,
        },
        Value::Pure(value) => {
            ExpressionKind::Effect { effect: EffectExpression::Pure(emit(context, value)?) }
        }
        Value::Void(Some(action), _) => {
            let action = match action.as_ref() {
                Value::Local(..) => emit_expression(context, action)?,
                _ => emit(context, action)?,
            };
            let unit = context.unit_value()?.expect("void requires a known unit term");

            if context.storage[action].origin != context.origin
                && !matches!(context.storage[action].kind, ExpressionKind::Effect { .. })
            {
                let mut bindings = Vec::new();
                let local = context.let_bound_local(
                    action,
                    "action",
                    Representation::Heap,
                    &mut bindings,
                )?;
                let effect = context.void_effect(local, unit)?;
                let body = context.expression(ExpressionKind::Effect { effect });
                return Ok(context.expression(ExpressionKind::Let {
                    recursive: false,
                    bindings: bindings.into(),
                    body,
                }));
            }

            ExpressionKind::Effect { effect: context.void_effect(action, unit)? }
        }
        Value::Bind(action, parameter, body, _) => ExpressionKind::Effect {
            effect: EffectExpression::Bind {
                action: emit(context, action)?,
                parameter: Parameter::clone(parameter),
                body: emit(context, body)?,
            },
        },
        Value::EffectCall(function, arguments, _) => ExpressionKind::Effect {
            effect: EffectExpression::UncurriedApplication {
                function: emit(context, function)?,
                arguments: arguments
                    .iter()
                    .map(|argument| emit(context, argument))
                    .collect::<ConversionResult<_>>()?,
            },
        },
        Value::Closure(..)
        | Value::BindWith(..)
        | Value::Void(None, _)
        | Value::Building(..)
        | Value::Saved(..)
        | Value::Method(..)
        | Value::DirectProjection(_)
        | Value::Getter(_)
        | Value::Reflect(_)
        | Value::Primitive(_) => {
            unreachable!("invariant violated: unquoted value reached emission")
        }
    };

    Ok(context.expression(kind))
}
