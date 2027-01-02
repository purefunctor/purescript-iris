use std::sync::Arc;

use checking::evidence::Evidence;
use checking::tree as checking_tree;
use functional::tree::{
    BinaryOperator, Binding, CaseAlternative, Declaration, DeclarationKind, Expression,
    ExpressionId, ExpressionKind, ForeignType, Global, GlobalId, Guard, GuardedAlternative,
    InstanceIdentity, Origin, PatternId, PatternKind, RecordField, Representation,
    UnboxedPrimitive,
};
use indexing::{DeriveItemId, EquationSourceId, IndexedTermItemKind, InstanceItemId, TermItemId};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use smol_str::{SmolStr, format_smolstr};

use crate::evidence::evidence_variable;
use crate::expression::{convert_expression, convert_pattern, patterns};
use crate::known::KnownTerm;
use crate::{Context, ConversionResult, UnsupportedState};

pub(super) fn term_declaration(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    term_id: TermItemId,
    exported: bool,
) -> ConversionResult<Option<Declaration>> {
    let indexed_module = Arc::clone(&context.indexed);
    let checked = context.checked;
    let indexed = &indexed_module.items[term_id];
    if matches!(indexed.kind, IndexedTermItemKind::Operator { .. }) {
        return Ok(None);
    }
    let item_name = match &indexed.name {
        Some(name) => SmolStr::clone(name),
        None => context.term_fallback(term_id),
    };
    let global = Global { id: GlobalId::Term(context.file_id, term_id), item_name };
    let recursive_group = context.recursive_groups.get(&term_id).copied();
    let origin = term_origin(&indexed.kind);
    if matches!(indexed.kind, IndexedTermItemKind::ClassMember { .. }) {
        let selector =
            context.with_origin(origin, |context| class_member_selector(context, term_id))?;
        let kind = DeclarationKind::Value(selector);
        return Ok(Some(Declaration { global, exported, recursive_group, kind, origin }));
    }
    let declaration_id = checked
        .tree
        .lookup_term(term_id)
        .ok_or_else(|| context.unsupported(UnsupportedState::MissingTermDeclaration(term_id)))?;
    let declaration = &checked.tree[declaration_id];
    let kind = match &declaration.kind {
        checking_tree::TermDeclarationKind::Value(value) => {
            let value = context.with_origin(origin, |context| value_declaration(context, value))?;
            DeclarationKind::Value(value)
        }
        checking_tree::TermDeclarationKind::Foreign => {
            context.with_origin(origin, |context| foreign_declaration(context, term_id))?
        }
        checking_tree::TermDeclarationKind::Constructor(constructor) => {
            if context.constructor_is_newtype(context.file_id, term_id)? {
                return Ok(None);
            }
            let tag = constructor_tag(checked, &indexed.kind, declaration_id);
            DeclarationKind::Constructor { arity: constructor.arguments.len(), tag }
        }
        checking_tree::TermDeclarationKind::Instance(_) => {
            unreachable!("invariant violated: instance stored as a term declaration")
        }
    };
    Ok(Some(Declaration { global, exported, recursive_group, kind, origin }))
}

fn foreign_declaration(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    term_id: TermItemId,
) -> ConversionResult<DeclarationKind> {
    let type_id = context
        .checked
        .lookup_term_item_type(term_id)
        .ok_or_else(|| context.unsupported(UnsupportedState::MissingTermDeclaration(term_id)))?;
    let signature = context.foreign_signature(type_id)?;
    let int = ForeignType::Unboxed(UnboxedPrimitive::Int);
    if signature.effect || signature.parameters.as_ref() != [int, int] || signature.result != int {
        return Ok(DeclarationKind::Foreign { signature });
    }

    let known = context.functional_core.known_terms.get(&(context.file_id, term_id));
    let operator = match known {
        Some(KnownTerm::DataSemiringIntMul) => BinaryOperator::IntegerMultiply,
        Some(KnownTerm::DataEuclideanRingIntDiv) => BinaryOperator::IntegerDivide,
        Some(KnownTerm::DataIntBitsZshr) => BinaryOperator::IntegerZeroFillShiftRight,
        _ => return Ok(DeclarationKind::Foreign { signature }),
    };

    let x = context.builder.fresh_parameter("x".into(), int.representation())?;
    let y = context.builder.fresh_parameter("y".into(), int.representation())?;
    let left = context.builder.expression(ExpressionKind::Local { parameter: x.clone() });
    let right = context.builder.expression(ExpressionKind::Local { parameter: y.clone() });
    let body = context.builder.expression(ExpressionKind::Binary { operator, left, right });
    Ok(DeclarationKind::Value(context.builder.parameter_abstraction([x, y], body)))
}

fn constructor_tag(
    checked: &checking::CheckedModule,
    kind: &IndexedTermItemKind,
    declaration_id: checking_tree::TermDeclarationId,
) -> u32 {
    let IndexedTermItemKind::Constructor { type_id: Some(type_id), .. } = kind else {
        return 0;
    };
    let tree = &checked.tree;
    let Some(type_declaration) = tree.lookup_type_declaration(*type_id) else {
        return 0;
    };
    let checking_tree::TypeDeclarationKind::Data(data) = &tree[type_declaration].declaration else {
        return 0;
    };
    let position = data.constructors.iter().position(|&constructor| constructor == declaration_id);
    position.map_or(0, |position| position as u32)
}

fn term_origin(kind: &IndexedTermItemKind) -> Option<Origin> {
    match kind {
        IndexedTermItemKind::ClassMember { id, .. } => Some(Origin::ClassMember(*id)),
        IndexedTermItemKind::Constructor { id, .. } => Some(Origin::Constructor(*id)),
        IndexedTermItemKind::Foreign { id } => Some(Origin::Foreign(*id)),
        IndexedTermItemKind::Operator { .. } => None,
        IndexedTermItemKind::Value { equations, .. } => {
            let equation = equations.first()?;
            Some(Origin::Equation(EquationSourceId::Value(*equation)))
        }
    }
}

fn class_member_selector(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    term_id: TermItemId,
) -> ConversionResult<ExpressionId> {
    let dictionary = context.builder.fresh_parameter("dictionary".into(), Representation::Heap)?;
    let record =
        context.builder.expression(ExpressionKind::Local { parameter: dictionary.clone() });
    let field = context.member_field((context.file_id, term_id))?;
    let body = context.builder.expression(ExpressionKind::Project { record, field });
    Ok(context.builder.evidence_abstraction([dictionary], body))
}

pub(super) fn instance_declaration(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    item_id: InstanceItemId,
) -> ConversionResult<Declaration> {
    let indexed = &context.indexed.items[item_id];
    let identity = InstanceIdentity::Declared(context.file_id, indexed.id);
    let origin = Origin::Instance(indexed.id);
    let declaration_id = context
        .checked
        .tree
        .lookup_instance(item_id)
        .ok_or_else(|| context.unsupported(UnsupportedState::MissingInstanceDeclaration))?;
    convert_instance_declaration(context, identity, origin, declaration_id)
}

pub(super) fn derive_declaration(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    item_id: DeriveItemId,
) -> ConversionResult<Declaration> {
    let indexed = &context.indexed.items[item_id];
    let identity = InstanceIdentity::Derived(context.file_id, indexed.id);
    let origin = Origin::Derive(indexed.id);
    let declaration_id = context
        .checked
        .tree
        .lookup_derive(item_id)
        .ok_or_else(|| context.unsupported(UnsupportedState::MissingInstanceDeclaration))?;
    convert_instance_declaration(context, identity, origin, declaration_id)
}

fn convert_instance_declaration(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    identity: InstanceIdentity,
    origin: Origin,
    declaration_id: checking_tree::TermDeclarationId,
) -> ConversionResult<Declaration> {
    let value = context
        .with_origin(Some(origin), |context| instance_dictionary(context, declaration_id))?;
    let item_name = context.instance_name(identity)?;
    let global = Global { id: GlobalId::Instance(identity), item_name };
    let kind = DeclarationKind::Value(value);
    let origin = Some(origin);
    Ok(Declaration { global, exported: true, recursive_group: None, kind, origin })
}

fn instance_dictionary(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    declaration_id: checking_tree::TermDeclarationId,
) -> ConversionResult<ExpressionId> {
    let declaration = &context.checked.tree[declaration_id];
    let checking_tree::TermDeclarationKind::Instance(instance) = &declaration.kind else {
        unreachable!("invariant violated: instance identity has non-instance declaration")
    };

    let parameters = instance.evidences.iter().map(|evidence| match evidence.evidence {
        Evidence::Given(binder) => context.evidence_parameter(binder),
        _ => Err(context.unsupported(UnsupportedState::InvalidInstancePrerequisite)),
    });
    let parameters = parameters.collect::<ConversionResult<Vec<_>>>()?;

    let body = context.evidence_scope(|context| match &instance.implementation {
        checking_tree::InstanceImplementation::Delegate { constraint, evidence } => {
            evidence_variable(context, *evidence, *constraint)
        }
        checking_tree::InstanceImplementation::Members(members) => {
            let mut fields = Vec::new();
            for superclass in instance.superclasses.iter() {
                let expression =
                    evidence_variable(context, superclass.evidence, superclass.constraint)?;
                let expression = context.builder.expression(ExpressionKind::Abstraction {
                    parameters: Arc::from([]),
                    body: expression,
                    implicit: false,
                });
                let field = context.superclass_field(superclass.id)?;
                fields.push(RecordField { field, expression });
            }
            for member in members.iter() {
                let expression = member_declaration(context, member)?;
                let field = context.member_field(member.resolution)?;
                fields.push(RecordField { field, expression });
            }
            Ok(context.builder.expression(ExpressionKind::Record { fields: fields.into() }))
        }
    })?;
    Ok(context.builder.evidence_abstraction(parameters, body))
}

fn member_declaration(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    member: &checking_tree::InstanceMember,
) -> ConversionResult<ExpressionId> {
    let value = checking_tree::ValueDeclaration {
        abstractions: Arc::clone(&member.abstractions),
        equations: Arc::clone(&member.equations),
    };
    value_declaration(context, &value)
}

fn value_declaration(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    value: &checking_tree::ValueDeclaration,
) -> ConversionResult<ExpressionId> {
    let body = equations(context, &value.equations)?;
    declaration_abstraction(context, &value.abstractions, body)
}

fn equations(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    equations: &[checking_tree::Equation],
) -> ConversionResult<ExpressionId> {
    let Some(first) = equations.first() else {
        return Err(context.unsupported(UnsupportedState::MissingEquation));
    };
    let origin = equation_origin(first.source);
    context.with_origin(Some(origin), |context| {
        if let [equation] = equations {
            single_equation(context, equation)
        } else {
            multiple_equations(context, equations)
        }
    })
}

fn equation_origin(source: checking_tree::EquationSource) -> Origin {
    match source {
        checking_tree::EquationSource::Item(source) => Origin::Equation(source),
        checking_tree::EquationSource::Local(source) => Origin::LocalEquation(source),
        checking_tree::EquationSource::Generated { derive, .. } => Origin::Derive(derive),
    }
}

fn single_equation(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    equation: &checking_tree::Equation,
) -> ConversionResult<ExpressionId> {
    let body = context
        .evidence_scope(|context| guarded_expression(context, &equation.guarded_expression))?;
    let patterns = function_patterns(context, &equation.binders)?;
    Ok(context.builder.abstraction(patterns, body))
}

fn multiple_equations(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    equations: &[checking_tree::Equation],
) -> ConversionResult<ExpressionId> {
    let arity = equations.iter().map(|equation| equation.binders.len()).max().unwrap_or(0);
    let mut parameter_patterns = Vec::with_capacity(arity);
    let mut scrutinees = Vec::with_capacity(arity);
    for position in 0..arity {
        let fallback = format_smolstr!("argument{position}");
        let type_id = equations
            .iter()
            .find_map(|equation| equation.binders.get(position))
            .map(|&binder| context.checked.tree[binder].type_id);
        let name = match type_id {
            Some(type_id) => context.type_parameter_name(type_id, fallback)?,
            None => fallback,
        };
        let representation = context.optional_representation(type_id)?;
        let parameter = context.builder.fresh_parameter(name, representation)?;
        let pattern = context.builder.pattern(PatternKind::Variable(parameter.clone()));
        let kind = ExpressionKind::Local { parameter: parameter.clone() };
        let scrutinee =
            context.builder.storage.allocate_expression(Expression { kind, origin: None });
        parameter_patterns.push(pattern);
        scrutinees.push(scrutinee);
    }

    let body = context.evidence_scope(|context| {
        let mut alternatives = Vec::with_capacity(equations.len());
        for equation in equations {
            alternatives.push(equation_alternative(context, equation, arity, &scrutinees)?);
        }
        Ok(context.builder.expression(ExpressionKind::Case {
            scrutinees: scrutinees.into(),
            alternatives: alternatives.into(),
        }))
    })?;
    Ok(context.builder.abstraction(parameter_patterns, body))
}

fn equation_alternative(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    equation: &checking_tree::Equation,
    arity: usize,
    scrutinees: &[ExpressionId],
) -> ConversionResult<CaseAlternative> {
    let origin = Some(equation_origin(equation.source));
    context.with_origin(origin, |context| {
        let mut patterns = patterns(context, &equation.binders)?;
        let supplied = patterns.len();
        while patterns.len() < arity {
            patterns.push(context.builder.pattern(PatternKind::Wildcard));
        }
        let expression = guarded_expression(context, &equation.guarded_expression)?;
        let remaining_arguments = scrutinees.iter().skip(supplied).copied();
        let expression = context.application(expression, remaining_arguments)?;
        Ok(CaseAlternative { patterns: patterns.into(), expression, origin })
    })
}

fn declaration_abstraction(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    abstractions: &[checking_tree::DeclarationAbstraction],
    mut body: ExpressionId,
) -> ConversionResult<ExpressionId> {
    // Equations and generated member bodies already supply the explicit lambdas.
    // Open only the prefix containing evidence so `A -> C => B` becomes
    // `\argument -> \dictionary -> body`, preserving the remaining lambdas.
    let Some(last_evidence) = abstractions.iter().rposition(|abstraction| {
        matches!(abstraction, checking_tree::DeclarationAbstraction::Evidence { .. })
    }) else {
        return Ok(body);
    };
    let runtime_abstractions = abstractions[..=last_evidence].iter().filter(|abstraction| {
        !matches!(abstraction, checking_tree::DeclarationAbstraction::Type { .. })
    });
    let groups = runtime_abstractions.chunk_by(|abstraction| {
        matches!(abstraction, checking_tree::DeclarationAbstraction::Evidence { .. })
    });
    let mut parameter_groups = Vec::new();
    for (evidence, group) in &groups {
        let mut parameters = Vec::new();
        for abstraction in group {
            match abstraction {
                checking_tree::DeclarationAbstraction::Evidence { binder, .. } => {
                    let parameter = context.evidence_parameter(*binder)?;
                    parameters.push(context.builder.pattern(PatternKind::Variable(parameter)));
                }
                checking_tree::DeclarationAbstraction::Argument => {
                    let ExpressionKind::Abstraction { parameters: arguments, body: inner, .. } =
                        &context.builder.storage[body].kind
                    else {
                        unreachable!("invariant violated: declaration argument has no lambda")
                    };
                    let (argument, remaining) = arguments
                        .split_first()
                        .expect("invariant violated: declaration argument has an empty lambda");
                    parameters.push(*argument);
                    body = context.builder.abstraction(remaining.to_vec(), *inner);
                }
                checking_tree::DeclarationAbstraction::Type { .. } => unreachable!(),
            }
        }
        parameter_groups.push((parameters, evidence));
    }
    for (parameters, evidence) in parameter_groups.into_iter().rev() {
        body = context.builder.abstraction_with_implicit(parameters, body, evidence);
    }
    Ok(body)
}

pub(super) fn function_patterns(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    binders: &[checking_tree::BinderId],
) -> ConversionResult<Vec<PatternId>> {
    let mut converted = Vec::with_capacity(binders.len());
    for (position, &binder) in binders.iter().enumerate() {
        let mut pattern = convert_pattern(context, binder)?;
        let named = matches!(
            context.builder.storage[pattern].kind,
            PatternKind::Variable(_) | PatternKind::Named { .. }
        );
        if !named {
            let fallback = format_smolstr!("argument{position}");
            let type_id = context.checked.tree[binder].type_id;
            let name = context.type_parameter_name(type_id, fallback)?;
            let representation = context.representation(type_id)?;
            let parameter = context.builder.fresh_parameter(name, representation)?;
            pattern = context.builder.pattern(PatternKind::Named { parameter, pattern });
        }
        if let Some(statement) = context.checked.tree.lookup_binder_statement(binder) {
            context.builder.storage.set_pattern_origin(pattern, Origin::DoStatement(statement));
        }
        converted.push(pattern);
    }
    Ok(converted)
}

pub(super) fn guarded_expression(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    guarded: &checking_tree::GuardedExpression,
) -> ConversionResult<ExpressionId> {
    if let [alternative] = guarded.alternatives.as_ref()
        && alternative.pattern_guards.is_empty()
    {
        return where_expression(context, &alternative.where_expression);
    }

    let alternatives =
        guarded.alternatives.iter().map(|alternative| guarded_alternative(context, alternative));
    let alternatives = alternatives.collect::<ConversionResult<Vec<_>>>()?;
    Ok(context.builder.expression(ExpressionKind::Guarded { alternatives: alternatives.into() }))
}

fn guarded_alternative(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    alternative: &checking_tree::GuardedAlternative,
) -> ConversionResult<GuardedAlternative> {
    let mut guards = Vec::new();
    for guard in alternative.pattern_guards.iter() {
        let guard = match guard {
            checking_tree::PatternGuard::Boolean { expression } => {
                Guard::Boolean(convert_expression(context, *expression)?)
            }
            checking_tree::PatternGuard::Pattern { source, binder, expression } => {
                let expression = convert_expression(context, *expression)?;
                let pattern = convert_pattern(context, *binder)?;
                context.builder.storage.set_pattern_origin(pattern, Origin::PatternGuard(*source));
                Guard::Pattern { expression, pattern }
            }
        };
        guards.push(guard);
    }
    let expression = where_expression(context, &alternative.where_expression)?;
    Ok(GuardedAlternative { guards: guards.into(), expression })
}

fn where_expression(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    where_expression: &checking_tree::WhereExpression,
) -> ConversionResult<ExpressionId> {
    let expression = convert_expression(context, where_expression.expression)?;
    let_bindings(context, &where_expression.bindings, expression)
}

pub(super) fn let_bindings(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    bindings: &checking_tree::LetBindings,
    mut body: ExpressionId,
) -> ConversionResult<ExpressionId> {
    let checked = context.checked;
    for chunk in bindings.chunks.iter().rev() {
        match chunk {
            checking_tree::LetBindingChunk::Pattern { source, binder, where_expression: value } => {
                let value = where_expression(context, value)?;
                let pattern = convert_pattern(context, *binder)?;
                let origin = Some(Origin::LetPattern(*source));
                body = context.with_origin(origin, |context| {
                    context.builder.expression(ExpressionKind::LetPattern { pattern, value, body })
                });
            }
            checking_tree::LetBindingChunk::PatternError { source, .. } => {
                return Err(context.unsupported(UnsupportedState::PatternBindingError(*source)));
            }
            checking_tree::LetBindingChunk::Names { declarations, groups } => {
                let source_order = declarations
                    .iter()
                    .enumerate()
                    .map(|(position, &declaration)| (declaration, position));
                let source_order = source_order.collect::<FxHashMap<_, _>>();
                for group in groups.iter().rev() {
                    let mut converted = Vec::new();
                    for &source in group.as_slice() {
                        let Some(declaration_id) = checked.tree.lookup_let(source) else {
                            return Err(context
                                .unsupported(UnsupportedState::MissingLocalDeclaration(source)));
                        };
                        let declaration = &checked.tree[declaration_id];
                        let parameter = context.local_parameter(source)?;
                        let expression = value_declaration(context, &declaration.value)?;
                        let source_order = source_order[&declaration_id];
                        let origin = declaration.value.equations.first();
                        let origin = origin.map(|equation| equation_origin(equation.source));
                        converted.push(Binding { parameter, expression, source_order, origin });
                    }
                    body = context.builder.expression(ExpressionKind::Let {
                        recursive: group.is_recursive(),
                        bindings: converted.into(),
                        body,
                    });
                }
            }
        }
    }
    Ok(body)
}
