use std::sync::Arc;

use functional::tree::{
    Binding, CaseAlternative, EffectExpression, ExpressionId, ExpressionKind, Field, Global,
    GlobalId, Literal, Parameter, PatternKind, RecordField, RecordUpdate, Representation,
    SynthesizedEvidence,
};
use la_arena::Arena;

use crate::normalize::{Context, ConversionResult, Lambda, Value, ValueId, file};

pub fn emit<Q>(
    context: &mut Context<'_, Q>,
    arena: &Arena<Value>,
    value: ValueId,
) -> ConversionResult<ExpressionId>
where
    Q: checking::ExternalQueries,
{
    let origin = match &arena[value] {
        Value::Local { origin, .. }
        | Value::Literal { origin, .. }
        | Value::Call { origin, .. }
        | Value::EffectCall { origin, .. }
        | Value::Modify { origin, .. }
        | Value::LetPattern { origin, .. }
        | Value::Void { origin, .. }
        | Value::Bind { origin, .. } => *origin,
        _ => None,
    };
    context.with_origin(origin, |context| emit_expression(context, arena, value))
}

fn emit_all<Q>(
    context: &mut Context<'_, Q>,
    arena: &Arena<Value>,
    values: &[ValueId],
) -> ConversionResult<Arc<[ExpressionId]>>
where
    Q: checking::ExternalQueries,
{
    values.iter().map(|value| emit(context, arena, *value)).collect()
}

fn emit_expression<Q>(
    context: &mut Context<'_, Q>,
    arena: &Arena<Value>,
    value: ValueId,
) -> ConversionResult<ExpressionId>
where
    Q: checking::ExternalQueries,
{
    let kind = match &arena[value] {
        Value::Original { expression: id } => return Ok(*id),
        Value::Global { global } => {
            context.register_dependency(file(global.id));
            ExpressionKind::Global { global: Global::clone(global) }
        }
        Value::Local { parameter, .. } => {
            ExpressionKind::Local { parameter: Parameter::clone(parameter) }
        }
        Value::LetPattern { pattern, parameter, body, .. } => ExpressionKind::LetPattern {
            pattern: *pattern,
            value: context
                .builder
                .expression(ExpressionKind::Local { parameter: Parameter::clone(parameter) }),
            body: *body,
        },
        Value::Literal { literal, .. } => {
            ExpressionKind::Literal { literal: Literal::clone(literal) }
        }
        Value::Evidence { evidence } => {
            ExpressionKind::SynthesizedEvidence { evidence: SynthesizedEvidence::clone(evidence) }
        }
        Value::Trivial => ExpressionKind::TrivialEvidence,
        Value::Lambda { parameters, body, kind } => {
            let parameters = parameters
                .iter()
                .map(|parameter| {
                    context.builder.pattern(PatternKind::Variable(Parameter::clone(parameter)))
                })
                .collect();
            let body = emit(context, arena, *body)?;

            match kind {
                Lambda::Uncurried => ExpressionKind::UncurriedAbstraction { parameters, body },
                _ => ExpressionKind::Abstraction {
                    parameters,
                    body,
                    implicit: *kind == Lambda::Implicit,
                },
            }
        }
        Value::Let { binding: local, body } | Value::Recursive { binding: local, body } => {
            let recursive = matches!(&arena[value], Value::Recursive { .. });
            let expression =
                context.with_origin(local.origin, |ctx| emit(ctx, arena, local.value))?;
            let binding = Binding {
                parameter: Parameter::clone(&local.parameter),
                expression,
                source_order: 0,
                origin: local.origin.or(context.builder.origin),
            };
            ExpressionKind::Let {
                recursive,
                bindings: Arc::from([binding]),
                body: emit(context, arena, *body)?,
            }
        }
        Value::Call { function, arguments, uncurried, synthetic, .. } => {
            let function = emit(context, arena, *function)?;
            let arguments = emit_all(context, arena, arguments)?;

            if *uncurried {
                ExpressionKind::UncurriedApplication { function, arguments, synthetic: *synthetic }
            } else {
                ExpressionKind::Application { function, arguments, synthetic: *synthetic }
            }
        }
        Value::Construct { constructor: global, arguments } => {
            context.register_dependency(file(global.id));
            let constructor = context
                .builder
                .expression(ExpressionKind::Constructor { global: Global::clone(global) });
            let arguments = emit_all(context, arena, arguments)?;
            ExpressionKind::Construct { constructor, arguments }
        }
        Value::Record { fields } | Value::Update { base: None, fields } => {
            let fields = fields.iter().map(|(field, value)| {
                Ok(RecordField {
                    field: Field::clone(field),
                    expression: emit(context, arena, *value)?,
                })
            });
            ExpressionKind::Record { fields: fields.collect::<ConversionResult<_>>()? }
        }
        Value::Update { base: Some(record), fields } => {
            let record = emit(context, arena, *record)?;
            let updates = fields.iter().map(|(field, value)| {
                Ok(RecordUpdate::Leaf {
                    field: Field::clone(field),
                    expression: emit(context, arena, *value)?,
                })
            });
            ExpressionKind::RecordUpdate {
                record,
                updates: updates.collect::<ConversionResult<_>>()?,
            }
        }
        Value::Write { record, field, value } => {
            let record = emit(context, arena, *record)?;
            let expression = emit(context, arena, *value)?;
            let write = RecordUpdate::Write { field: Field::clone(field), expression };
            ExpressionKind::RecordUpdate { record, updates: Arc::from([write]) }
        }
        Value::Array { items } => {
            ExpressionKind::Array { elements: emit_all(context, arena, items)? }
        }
        Value::Project { record: value, field } => ExpressionKind::Project {
            record: emit(context, arena, *value)?,
            field: Field::clone(field),
        },
        Value::Index { array, index } => ExpressionKind::Index {
            value: emit(context, arena, *array)?,
            index: emit(context, arena, *index)?,
        },
        Value::Case { scrutinees: values, arms } => {
            let scrutinees = emit_all(context, arena, values)?;
            let alternatives = arms.iter().map(|(patterns, value, origin)| {
                context.with_origin(*origin, |context| {
                    let patterns = patterns.iter().map(|pattern| pattern.emit(context));
                    Ok(CaseAlternative {
                        patterns: patterns.collect::<ConversionResult<_>>()?,
                        expression: emit(context, arena, *value)?,
                        origin: context.builder.origin,
                    })
                })
            });
            ExpressionKind::Case {
                scrutinees,
                alternatives: alternatives.collect::<ConversionResult<_>>()?,
            }
        }
        Value::Branch { condition, then, else_ } => ExpressionKind::IfThenElse {
            condition: emit(context, arena, *condition)?,
            then: emit(context, arena, *then)?,
            else_: emit(context, arena, *else_)?,
        },
        Value::Unary { operator, value } => {
            ExpressionKind::Unary { operator: *operator, value: emit(context, arena, *value)? }
        }
        Value::Binary { operator, left, right } => ExpressionKind::Binary {
            operator: *operator,
            left: emit(context, arena, *left)?,
            right: emit(context, arena, *right)?,
        },
        Value::Pure { value } => {
            ExpressionKind::Effect { effect: EffectExpression::Pure(emit(context, arena, *value)?) }
        }
        Value::Void { action: Some(action), .. } => {
            let action = match &arena[*action] {
                Value::Local { .. } => emit_expression(context, arena, *action)?,
                _ => emit(context, arena, *action)?,
            };
            let (file, term) =
                context.functional_core.known_unit_term.expect("void requires a known unit term");
            context.register_dependency(file);
            let global = Global { id: GlobalId::Term(file, term), item_name: "unit".into() };
            let unit = context.builder.expression(ExpressionKind::Global { global });

            if context.builder.storage[action].origin != context.builder.origin
                && !matches!(context.builder.storage[action].kind, ExpressionKind::Effect { .. })
            {
                let mut bindings = Vec::new();
                let local = context.builder.let_bound_local(
                    action,
                    "action",
                    Representation::Heap,
                    &mut bindings,
                )?;
                let effect = context.builder.void_effect(local, unit)?;
                let body = context.builder.expression(ExpressionKind::Effect { effect });
                return Ok(context.builder.expression(ExpressionKind::Let {
                    recursive: false,
                    bindings: bindings.into(),
                    body,
                }));
            }

            ExpressionKind::Effect { effect: context.builder.void_effect(action, unit)? }
        }
        Value::Bind { action, parameter, body, .. } => ExpressionKind::Effect {
            effect: EffectExpression::Bind {
                action: emit(context, arena, *action)?,
                parameter: Parameter::clone(parameter),
                body: emit(context, arena, *body)?,
            },
        },
        Value::EffectCall { function, arguments, .. } => ExpressionKind::Effect {
            effect: EffectExpression::UncurriedApplication {
                function: emit(context, arena, *function)?,
                arguments: emit_all(context, arena, arguments)?,
            },
        },
        Value::Modify { function, reference, .. } => {
            let Value::Lambda { parameters, body, .. } = &arena[*function] else {
                unreachable!("quoted modification requires a lambda")
            };
            let [parameter] = parameters.as_slice() else {
                unreachable!("quoted modification requires one parameter")
            };
            let value = emit(context, arena, *body)?;
            let reference = emit(context, arena, *reference)?;
            let written =
                context.builder.expression(context.builder.storage[reference].kind.clone());
            let effect = EffectExpression::ReferenceWrite { reference: written, value };
            let body = context.builder.expression(ExpressionKind::Effect { effect });
            let effect = EffectExpression::ReferenceRead(reference);
            let action = context.builder.expression(ExpressionKind::Effect { effect });
            let effect = EffectExpression::Bind { action, parameter: parameter.clone(), body };
            ExpressionKind::Effect { effect }
        }
        Value::Closure { .. }
        | Value::Constructor { .. }
        | Value::BindWith { .. }
        | Value::Void { action: None, .. }
        | Value::Building { .. }
        | Value::Saved { .. }
        | Value::Method { .. }
        | Value::Getter { .. }
        | Value::Reflect { .. }
        | Value::Primitive { .. } => {
            unreachable!("invariant violated: unquoted value reached emission")
        }
    };

    Ok(context.builder.expression(kind))
}
