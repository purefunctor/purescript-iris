use checking::tree as checking_tree;
use functional::tree::{
    CaseAlternative, ExpressionId, ExpressionKind, Literal, Origin, PatternId, PatternKind,
    RecordField, RecordPatternField, RecordUpdate, Representation,
};
use smol_str::format_smolstr;

use crate::declaration::{function_patterns, guarded_expression, let_bindings};
use crate::evidence::{EvidenceScope, evidence_variable};
use crate::{BindingSource, Context, ConversionResult, UnsupportedState};

pub(super) enum Step<'a> {
    Argument(checking_tree::ExpressionId, checking::TypeId),
    Apply(ExpressionId, checking::TypeId),
    Lambda(Vec<PatternId>),
    Let(&'a checking_tree::LetBindings),
}

pub(super) fn convert_expression(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    expression_id: checking_tree::ExpressionId,
) -> ConversionResult<ExpressionId> {
    let origin = context.builder.origin;
    let scopes = context.evidence_scopes.len();
    let start = context.expression_steps.len();
    let result = convert_expression_chain(context, expression_id, start);
    context.builder.origin = origin;
    if result.is_err() {
        context.evidence_scopes.truncate(scopes);
        context.expression_steps.truncate(start);
    }
    result
}

fn convert_expression_chain(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    mut current: checking_tree::ExpressionId,
    start: usize,
) -> ConversionResult<ExpressionId> {
    let checked = context.checked;
    loop {
        let expression = &checked.tree[current];
        context.builder.origin =
            expression.source.map(expression_origin).or(context.builder.origin);
        match &expression.kind {
            checking_tree::ExpressionKind::TermApplication { function, argument } => {
                if let checking_tree::ExpressionKind::Constructor { resolution: (file_id, term_id) } =
                    &checked.tree[*function].kind
                    && context.constructor_is_newtype(*file_id, *term_id)?
                {
                    current = *argument;
                } else {
                    context.expression_steps.push((
                        context.builder.origin,
                        Step::Argument(*argument, expression.type_id),
                    ));
                    current = *function;
                }
                continue;
            }
            checking_tree::ExpressionKind::Lambda { binders, expression } => {
                let parameters = function_patterns(context, binders)?;
                context.evidence_scopes.push(EvidenceScope::default());
                context.expression_steps.push((context.builder.origin, Step::Lambda(parameters)));
                current = *expression;
                continue;
            }
            checking_tree::ExpressionKind::Let { bindings, expression } => {
                context.expression_steps.push((context.builder.origin, Step::Let(bindings)));
                current = *expression;
                continue;
            }
            _ => {}
        }

        let mut value = convert_expression_kind(context, current, expression)?;
        loop {
            if context.expression_steps.len() == start {
                return Ok(value);
            }
            let (origin, step) = context
                .expression_steps
                .pop()
                .expect("invariant violated: missing expression step");
            context.builder.origin = origin;
            value = match step {
                Step::Argument(argument, result_type) => {
                    context.expression_steps.push((origin, Step::Apply(value, result_type)));
                    current = argument;
                    break;
                }
                Step::Apply(function, result_type) => {
                    context.typed_application(function, [value], result_type)?
                }
                Step::Lambda(parameters) => {
                    let body = context.finish_evidence_scope(Ok(value))?;
                    context.builder.abstraction(parameters, body)
                }
                Step::Let(bindings) => let_bindings(context, bindings, value)?,
            };
        }
    }
}

fn expression_origin(source: checking_tree::ExpressionSource) -> Origin {
    match source {
        checking_tree::ExpressionSource::Expression(id) => Origin::Expression(id),
        checking_tree::ExpressionSource::DoStatement(id) => Origin::DoStatement(id),
    }
}

fn convert_expression_kind(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    expression_id: checking_tree::ExpressionId,
    expression: &checking_tree::Expression,
) -> ConversionResult<ExpressionId> {
    let kind = match &expression.kind {
        checking_tree::ExpressionKind::String { value, .. } => {
            ExpressionKind::Literal { literal: Literal::String(value.clone()) }
        }
        checking_tree::ExpressionKind::Char { value } => {
            ExpressionKind::Literal { literal: Literal::Char(*value) }
        }
        checking_tree::ExpressionKind::Boolean { value } => {
            ExpressionKind::Literal { literal: Literal::Boolean(*value) }
        }
        checking_tree::ExpressionKind::Integer { value } => {
            ExpressionKind::Literal { literal: Literal::Integer(*value) }
        }
        checking_tree::ExpressionKind::Number { value } => {
            ExpressionKind::Literal { literal: Literal::Number(value.clone()) }
        }
        checking_tree::ExpressionKind::Array { elements } => {
            let elements = expressions(context, elements)?;
            ExpressionKind::Array { elements: elements.into() }
        }
        checking_tree::ExpressionKind::Record { fields } => {
            let mut converted = Vec::new();
            for field in fields.iter() {
                let (label, expression) = match field {
                    checking_tree::RecordExpressionField::Field { label, expression }
                    | checking_tree::RecordExpressionField::Pun { label, expression, .. } => {
                        (label, expression)
                    }
                };
                let field = context.builder.label_field(label.clone());
                let expression = convert_expression(context, *expression)?;
                converted.push(RecordField { field, expression });
            }
            ExpressionKind::Record { fields: converted.into() }
        }
        checking_tree::ExpressionKind::RecordAccess { record, labels } => {
            let mut record = convert_expression(context, *record)?;
            for label in labels.iter() {
                let field = context.builder.label_field(label.clone());
                record = context.builder.expression(ExpressionKind::Project { record, field });
            }
            return Ok(record);
        }
        checking_tree::ExpressionKind::RecordUpdate { record, updates } => {
            let record = convert_expression(context, *record)?;
            let updates = record_updates(context, updates)?;
            ExpressionKind::RecordUpdate { record, updates: updates.into() }
        }
        checking_tree::ExpressionKind::Constructor { resolution } => {
            let &(file_id, term_id) = resolution;
            if context.constructor_is_newtype(file_id, term_id)? {
                let representation = match *context.queries.lookup_type(expression.type_id) {
                    checking::Type::Function(argument, _) => context.representation(argument)?,
                    _ => Representation::Uniform,
                };
                let parameter = context.builder.fresh_parameter("value".into(), representation)?;
                let body = context
                    .builder
                    .expression(ExpressionKind::Local { parameter: parameter.clone() });
                return Ok(context.builder.parameter_abstraction([parameter], body));
            }
            let global = context.term_global(file_id, term_id)?;
            if context.constructor_arity(file_id, term_id)? == 0 {
                let constructor =
                    context.builder.expression(ExpressionKind::Constructor { global });
                ExpressionKind::Construct { constructor, arguments: std::sync::Arc::from([]) }
            } else {
                ExpressionKind::Constructor { global }
            }
        }
        checking_tree::ExpressionKind::Variable { resolution }
        | checking_tree::ExpressionKind::RecordPun { resolution, .. } => {
            return variable(context, *resolution);
        }
        checking_tree::ExpressionKind::Section { binder } => {
            let parameter = context.checked_binder_parameter(*binder)?;
            ExpressionKind::Local { parameter }
        }
        checking_tree::ExpressionKind::EvidenceApplication { function, evidence, constraint } => {
            let evidence_expression = evidence_variable(context, *evidence, *constraint)?;
            let function = convert_expression(context, *function)?;
            let selection = context.synthetic_application(function, [evidence_expression])?;
            return context.record_closed_member_selection(
                function,
                *evidence,
                *constraint,
                selection,
            );
        }
        checking_tree::ExpressionKind::EvidenceAbstraction { binder, expression } => {
            let parameter = context.evidence_parameter(*binder)?;
            let body =
                context.evidence_scope(|context| convert_expression(context, *expression))?;
            return Ok(context.builder.evidence_abstraction([parameter], body));
        }
        checking_tree::ExpressionKind::IfThenElse { condition, then, else_ } => {
            ExpressionKind::IfThenElse {
                condition: convert_expression(context, *condition)?,
                then: convert_expression(context, *then)?,
                else_: convert_expression(context, *else_)?,
            }
        }
        checking_tree::ExpressionKind::Case { scrutinees, alternatives } => {
            let scrutinees = expressions(context, scrutinees)?;
            let alternatives =
                alternatives.iter().map(|alternative| case_alternative(context, alternative));
            let alternatives = alternatives.collect::<ConversionResult<Vec<_>>>()?;
            if let Some(expression) = context.known_case(&scrutinees, &alternatives)? {
                return Ok(expression);
            }
            ExpressionKind::Case {
                scrutinees: scrutinees.into(),
                alternatives: alternatives.into(),
            }
        }
        checking_tree::ExpressionKind::TermApplication { .. }
        | checking_tree::ExpressionKind::Lambda { .. }
        | checking_tree::ExpressionKind::Let { .. } => {
            unreachable!("invariant violated: expression chain was not unwound")
        }
        checking_tree::ExpressionKind::Error => {
            return Err(context.unsupported(UnsupportedState::ExpressionError(expression_id)));
        }
    };
    Ok(context.builder.expression(kind))
}

fn case_alternative(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    alternative: &checking_tree::CaseAlternative,
) -> ConversionResult<CaseAlternative> {
    let origin = alternative.source.map(Origin::CaseBranch);
    let origin = origin.or(context.builder.origin);
    context.with_origin(origin, |context| {
        let patterns = patterns(context, &alternative.binders)?;
        let expression = guarded_expression(context, &alternative.guarded_expression)?;
        Ok(CaseAlternative { patterns: patterns.into(), expression, origin })
    })
}

fn expressions(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    expressions: &[checking_tree::ExpressionId],
) -> ConversionResult<Vec<ExpressionId>> {
    let expressions = expressions.iter().map(|&expression| convert_expression(context, expression));
    expressions.collect::<ConversionResult<Vec<_>>>()
}

fn record_updates(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    updates: &[checking_tree::RecordExpressionUpdate],
) -> ConversionResult<Vec<RecordUpdate>> {
    let mut converted = Vec::new();
    for update in updates {
        let update = match update {
            checking_tree::RecordExpressionUpdate::Leaf { label, expression } => {
                RecordUpdate::Leaf {
                    field: context.builder.label_field(label.clone()),
                    expression: convert_expression(context, *expression)?,
                }
            }
            checking_tree::RecordExpressionUpdate::Branch { label, updates } => {
                let updates = record_updates(context, updates)?;
                RecordUpdate::Branch {
                    field: context.builder.label_field(label.clone()),
                    updates: updates.into(),
                }
            }
            checking_tree::RecordExpressionUpdate::Error => {
                return Err(context.unsupported(UnsupportedState::RecordUpdateError));
            }
        };
        converted.push(update);
    }
    Ok(converted)
}

pub(super) fn patterns(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    binders: &[checking_tree::BinderId],
) -> ConversionResult<Vec<PatternId>> {
    let patterns = binders.iter().map(|&binder| convert_pattern(context, binder));
    patterns.collect::<ConversionResult<Vec<_>>>()
}

pub(super) fn convert_pattern(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    binder_id: checking_tree::BinderId,
) -> ConversionResult<PatternId> {
    let binder = &context.checked.tree[binder_id];
    let kind = match &binder.kind {
        checking_tree::BinderKind::Typed { binder, .. } => {
            return convert_pattern(context, *binder);
        }
        checking_tree::BinderKind::Integer { value } => {
            PatternKind::Literal(Literal::Integer(i64::from(*value)))
        }
        checking_tree::BinderKind::Number { negative, value } => {
            let value = if *negative { format_smolstr!("-{value}") } else { value.clone() };
            PatternKind::Literal(Literal::Number(value))
        }
        checking_tree::BinderKind::Variable => {
            PatternKind::Variable(context.checked_binder_parameter(binder_id)?)
        }
        checking_tree::BinderKind::Named { binder, .. } => PatternKind::Named {
            parameter: context.checked_binder_parameter(binder_id)?,
            pattern: convert_pattern(context, *binder)?,
        },
        checking_tree::BinderKind::Wildcard => PatternKind::Wildcard,
        checking_tree::BinderKind::String { value } => {
            PatternKind::Literal(Literal::String(value.clone()))
        }
        checking_tree::BinderKind::Char { value } => PatternKind::Literal(Literal::Char(*value)),
        checking_tree::BinderKind::Boolean { value } => {
            PatternKind::Literal(Literal::Boolean(*value))
        }
        checking_tree::BinderKind::Array { elements } => {
            PatternKind::Array(patterns(context, elements)?.into())
        }
        checking_tree::BinderKind::Record { fields } => {
            let converted =
                fields.iter().map(|field| record_pattern_field(context, binder_id, field));
            let converted = converted.collect::<ConversionResult<Vec<_>>>()?;
            PatternKind::Record(converted.into())
        }
        checking_tree::BinderKind::Constructor { resolution, arguments } => {
            let &(file_id, term_id) = resolution;
            if context.constructor_is_newtype(file_id, term_id)? {
                let [argument] = arguments.as_ref() else {
                    return Err(context.unsupported(UnsupportedState::BinderError(binder_id)));
                };
                return convert_pattern(context, *argument);
            }
            PatternKind::Constructor {
                global: context.term_global(file_id, term_id)?,
                arguments: patterns(context, arguments)?.into(),
            }
        }
        checking_tree::BinderKind::Error => {
            return Err(context.unsupported(UnsupportedState::BinderError(binder_id)));
        }
    };
    Ok(context.builder.pattern(kind))
}

fn record_pattern_field(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    binder_id: checking_tree::BinderId,
    field: &checking_tree::RecordBinderField,
) -> ConversionResult<RecordPatternField> {
    let (label, pattern) = match field {
        checking_tree::RecordBinderField::Field { label, binder } => {
            (label.clone(), convert_pattern(context, *binder)?)
        }
        checking_tree::RecordBinderField::Pun { label } => {
            let Some(source) = context.record_pun_source(binder_id, label) else {
                return Err(context.unsupported(UnsupportedState::BinderError(binder_id)));
            };
            let parameter = context.record_pun_parameter(source)?;
            (label.clone(), context.builder.pattern(PatternKind::Variable(parameter)))
        }
    };
    Ok(RecordPatternField { field: context.builder.label_field(label), pattern })
}

fn variable(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    resolution: checking_tree::VariableResolution,
) -> ConversionResult<ExpressionId> {
    match resolution {
        checking_tree::VariableResolution::Generated(binder) => {
            let parameter = context.checked_binder_parameter(binder)?;
            Ok(context.builder.expression(ExpressionKind::Local { parameter }))
        }
        checking_tree::VariableResolution::Source(resolution) => match resolution {
            lowering::TermVariableResolution::Binder(binder) => {
                let parameter =
                    context.parameter(BindingSource::SourceBinder(binder), |context| {
                        let name = context.source_binder_name(binder);
                        let type_id = context.checked.node_types.lookup_binder(binder);
                        Ok((name, context.optional_representation(type_id)?))
                    })?;
                Ok(context.builder.expression(ExpressionKind::Local { parameter }))
            }
            lowering::TermVariableResolution::Let(source) => {
                let parameter = context.local_parameter(source)?;
                Ok(context.builder.expression(ExpressionKind::Local { parameter }))
            }
            lowering::TermVariableResolution::RecordPun(source) => {
                let parameter = context.record_pun_parameter(source)?;
                Ok(context.builder.expression(ExpressionKind::Local { parameter }))
            }
            lowering::TermVariableResolution::Reference(file_id, term_id) => {
                if let Some(expression) = context.stylex_value_intrinsic(file_id, term_id)? {
                    return Ok(expression);
                }
                let global = context.term_global(file_id, term_id)?;
                Ok(context.builder.expression(ExpressionKind::Global { global }))
            }
        },
    }
}
