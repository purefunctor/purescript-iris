use building_types::QueryResult;

use crate::context::CheckContext;
use crate::core::substitute::{NameToType, SubstituteName};
use crate::core::{ForallBinderId, Type, TypeId, normalise, unification};
use crate::error::TypeErrorKind;
use crate::evidence::EvidenceVarId;
use crate::implication::{ImplicationEntries, ImplicationId};
use crate::source::types;
use crate::state::{CheckState, SkolemOwner};
use crate::{ExternalQueries, tree};

use super::ElaboratedExpression;

pub struct UnanchoredApplication<Implicit = ImplicitApplication> {
    pub implicit: Vec<Implicit>,
    pub argument: TypeId,
    pub result: TypeId,
}

#[derive(Clone, Copy)]
pub enum ImplicitApplication {
    Type { result: TypeId },
    Evidence { evidence: EvidenceVarId, constraint: TypeId, result: TypeId },
}

pub(crate) enum PendingImplicitApplication {
    Type { result: TypeId },
    Constraint { constraint: TypeId, result: TypeId },
}

enum ApplicationStep {
    Applied(ElaboratedExpression),
    Error(TypeId),
}

pub enum CallableAnalysis {
    Forall { binder_id: ForallBinderId, body: TypeId },
    Constraint { constraint: TypeId, result: TypeId },
    Function { argument: TypeId, result: TypeId },
    NotCallable,
}

pub fn analyse_callable_head<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    function: TypeId,
) -> QueryResult<CallableAnalysis>
where
    Q: ExternalQueries,
{
    let function = normalise::expand(state, context, function)?;

    match *context.lookup_type(function) {
        Type::Function(argument, result) => Ok(CallableAnalysis::Function { argument, result }),

        Type::Unification(unification_id) => {
            let argument = state.fresh_unification(context.queries, context.prim.t);
            let result = state.fresh_unification(context.queries, context.prim.t);
            let solution = context.intern_function(argument, result);

            unification::solve(state, context, function, unification_id, solution)?;

            Ok(CallableAnalysis::Function { argument, result })
        }

        Type::Forall(binder_id, inner) => Ok(CallableAnalysis::Forall { binder_id, body: inner }),

        Type::Constrained(constraint, result) => {
            Ok(CallableAnalysis::Constraint { constraint, result })
        }

        Type::Application(function_argument, result) => {
            let function_argument = normalise::expand(state, context, function_argument)?;

            if let Type::Unification(unification_id) = *context.lookup_type(function_argument) {
                let argument = state.fresh_unification(context.queries, context.prim.t);
                let partial = context.intern_application(context.prim.function, argument);
                unification::solve(state, context, function_argument, unification_id, partial)?;

                return Ok(CallableAnalysis::Function { argument, result });
            }

            let Type::Application(constructor, argument) = *context.lookup_type(function_argument)
            else {
                return not_callable(state, context, function);
            };

            let constructor = normalise::expand(state, context, constructor)?;
            if constructor == context.prim.function {
                return Ok(CallableAnalysis::Function { argument, result });
            }

            if let Type::Unification(unification_id) = *context.lookup_type(constructor) {
                unification::solve(
                    state,
                    context,
                    constructor,
                    unification_id,
                    context.prim.function,
                )?;

                return Ok(CallableAnalysis::Function { argument, result });
            }

            not_callable(state, context, function)
        }

        _ => not_callable(state, context, function),
    }
}

/// Reports a type that cannot be applied as a function.
///
/// Unification with a fresh function type reports the mismatch, except for
/// unknown types whose errors are reported elsewhere.
fn not_callable<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    function: TypeId,
) -> QueryResult<CallableAnalysis>
where
    Q: ExternalQueries,
{
    let argument = state.fresh_unification(context.queries, context.prim.t);
    let result = state.fresh_unification(context.queries, context.prim.t);
    let expected = context.intern_function(argument, result);
    unification::unify(state, context, function, expected)?;
    Ok(CallableAnalysis::NotCallable)
}

/// Instantiates `binder` and the invisible binders that immediately follow it
/// with fresh unification variables in a single substitution.
///
/// Instantiation stops at a visible binder so that a following type
/// application, such as `f @Int`, can still supply its argument.
pub fn instantiate_callable_foralls<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: ForallBinderId,
    mut body: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let binder = context.lookup_forall_binder(binder_id);
    let binder_kind = normalise::expand(state, context, binder.kind)?;
    let argument = state.fresh_unification_from_binder(context.queries, binder_kind, binder_id);

    let mut bindings = NameToType::default();
    bindings.insert(binder.name, argument);

    while let Type::Forall(binder_id, inner) =
        *context.lookup_type(normalise::expand(state, context, body)?)
    {
        let binder = context.lookup_forall_binder(binder_id);
        if binder.visible {
            break;
        }
        let binder_kind = SubstituteName::many(state, context, &bindings, binder.kind)?;
        let binder_kind = normalise::expand(state, context, binder_kind)?;
        let argument = state.fresh_unification_from_binder(context.queries, binder_kind, binder_id);
        bindings.insert(binder.name, argument);
        body = inner;
    }

    SubstituteName::many(state, context, &bindings, body)
}

pub fn instantiate_expression<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut expression: ElaboratedExpression,
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
{
    expression = collect_expression_wanteds(state, context, expression)?;
    while let Type::Forall(binder_id, body) =
        *context.lookup_type(normalise::expand(state, context, expression.type_id)?)
    {
        expression.type_id = instantiate_callable_foralls(state, context, binder_id, body)?;
        expression = collect_expression_wanteds(state, context, expression)?;
    }
    Ok(expression)
}

pub fn collect_expression_wanteds<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut expression: ElaboratedExpression,
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
{
    while let Type::Constrained(constraint, result) =
        *context.lookup_type(normalise::expand(state, context, expression.type_id)?)
    {
        let evidence = state.push_wanted(constraint);
        let kind = tree::ExpressionKind::EvidenceApplication {
            function: expression.expression,
            evidence,
            constraint,
        };
        expression = super::allocate_expression(state, result, kind);
    }
    Ok(expression)
}

pub(crate) fn resolve_callable<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut function: TypeId,
    mut visit: impl FnMut(&mut CheckState, PendingImplicitApplication),
) -> QueryResult<Option<(TypeId, TypeId)>>
where
    Q: ExternalQueries,
{
    loop {
        let application = match analyse_callable_head(state, context, function)? {
            CallableAnalysis::Forall { binder_id, body } => {
                let result = instantiate_callable_foralls(state, context, binder_id, body)?;
                PendingImplicitApplication::Type { result }
            }
            CallableAnalysis::Constraint { constraint, result } => {
                PendingImplicitApplication::Constraint { constraint, result }
            }
            CallableAnalysis::Function { argument, result } => return Ok(Some((argument, result))),
            CallableAnalysis::NotCallable => return Ok(None),
        };
        function = match application {
            PendingImplicitApplication::Type { result }
            | PendingImplicitApplication::Constraint { result, .. } => result,
        };
        visit(state, application);
    }
}

pub fn check_unanchored_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    function: TypeId,
) -> QueryResult<Option<UnanchoredApplication>>
where
    Q: ExternalQueries,
{
    let mut implicit = Vec::new();
    let Some((argument, result)) =
        resolve_callable(state, context, function, |_, application| implicit.push(application))?
    else {
        return Ok(None);
    };
    let implicit = implicit.into_iter().map(|application| match application {
        PendingImplicitApplication::Type { result } => ImplicitApplication::Type { result },
        PendingImplicitApplication::Constraint { constraint, result } => {
            let evidence = state.push_wanted(constraint);
            ImplicitApplication::Evidence { evidence, constraint, result }
        }
    });
    let implicit = implicit.collect();
    Ok(Some(UnanchoredApplication { implicit, argument, result }))
}

/// Checks an expression against an expected type while retaining implicit
/// applications introduced on the inferred side.
pub fn subtype_expression<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    expression: ElaboratedExpression,
    expected: TypeId,
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
{
    let position = state.implications.position();
    let entries = state.implications.entries_since(position);
    let (checked, _) = subtype_inferred_expression(state, context, expression, entries, expected)?;
    Ok(checked)
}

pub fn subtype_inferred_expression<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    expression: ElaboratedExpression,
    entries: ImplicationEntries,
    expected: TypeId,
) -> QueryResult<(ElaboratedExpression, Option<ImplicationId>)>
where
    Q: ExternalQueries,
{
    let inferred = SkolemOwner::Expression(expression.expression);
    subtype_owned_expression(state, context, expression, entries, expected, |checked| {
        [inferred, SkolemOwner::Expression(checked.expression)]
    })
}

pub fn subtype_matched_expression<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    expression: ElaboratedExpression,
    entries: ImplicationEntries,
    expected: TypeId,
    binder: tree::BinderId,
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
{
    let (expression, _) =
        subtype_owned_expression(state, context, expression, entries, expected, |_| {
            [SkolemOwner::Binder(binder)]
        })?;

    own_matched_results(state, expression.expression);

    Ok(expression)
}

fn own_matched_results(state: &mut CheckState, expression: tree::ExpressionId) {
    let mut pending = vec![expression];

    while let Some(expression) = pending.pop() {
        match &state.checked.tree[expression].kind {
            tree::ExpressionKind::Variable { .. } => continue,
            tree::ExpressionKind::IfThenElse { then, else_, .. } => {
                pending.extend([*then, *else_]);
            }
            tree::ExpressionKind::Let { expression, .. }
            | tree::ExpressionKind::EvidenceAbstraction { expression, .. } => {
                pending.push(*expression);
            }
            tree::ExpressionKind::Case { alternatives, .. } => {
                let guarded = alternatives
                    .iter()
                    .flat_map(|alternative| alternative.guarded_expression.alternatives.iter());
                let results = guarded.map(|guarded| guarded.where_expression.expression);
                pending.extend(results);
            }
            _ => {}
        }

        state.own_matched_expression(expression);
    }
}

pub(crate) fn subtype_owned_expression<Q, O, I>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    expression: ElaboratedExpression,
    entries: ImplicationEntries,
    expected: TypeId,
    owners: O,
) -> QueryResult<(ElaboratedExpression, Option<ImplicationId>)>
where
    Q: ExternalQueries,
    O: FnOnce(&ElaboratedExpression) -> I,
    I: IntoIterator<Item = SkolemOwner>,
{
    let mut implication = None;

    let checked = state.with_introduced_skolems(
        |state| {
            if requires_abstraction(state, context, expression.type_id, expected)? {
                let enter = |state: &mut CheckState| {
                    implication = state.implications.adopt(entries);
                };
                return super::check_elaborated_expression(
                    state, context, expression, expected, enter,
                );
            }

            let implicit = subtype_implicit(state, context, expression.type_id, expected)?;
            Ok(materialize_implicit_applications(state, expression, implicit))
        },
        owners,
    )?;

    Ok((checked, implication))
}

pub fn requires_abstraction<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    inferred: TypeId,
    expected: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let expected = normalise::expand(state, context, expected)?;
    let (Type::Forall(_, _) | Type::Constrained(_, _)) = context.lookup_type(expected) else {
        return Ok(false);
    };

    let inferred = normalise::expand(state, context, inferred)?;
    if inferred == expected || matches!(context.lookup_type(inferred), Type::Unification(_)) {
        return Ok(false);
    }

    Ok(has_leading_constraint(state, context, inferred)?
        || has_leading_constraint(state, context, expected)?)
}

fn has_leading_constraint<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut type_id: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    while let Type::Forall(_, inner) = *context.lookup_type(type_id) {
        type_id = normalise::expand(state, context, inner)?;
    }

    Ok(matches!(context.lookup_type(type_id), Type::Constrained(_, _)))
}

pub fn subtype_implicit<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    inferred: TypeId,
    expected: TypeId,
) -> QueryResult<Vec<ImplicitApplication>>
where
    Q: ExternalQueries,
{
    let applications = unification::subtype_with_applications(state, context, inferred, expected)?;

    let implicit = applications.into_iter().map(|application| match application {
        unification::SubtypeApplication::Type { result } => ImplicitApplication::Type { result },
        unification::SubtypeApplication::Evidence { evidence, constraint, result } => {
            ImplicitApplication::Evidence { evidence, constraint, result }
        }
    });

    Ok(implicit.collect())
}

pub fn materialize_implicit_applications(
    state: &mut CheckState,
    mut expression: ElaboratedExpression,
    implicit: impl IntoIterator<Item = ImplicitApplication>,
) -> ElaboratedExpression {
    for application in implicit {
        match application {
            ImplicitApplication::Type { result } => {
                expression.type_id = result;
            }
            ImplicitApplication::Evidence { evidence, constraint, result } => {
                let kind = tree::ExpressionKind::EvidenceApplication {
                    function: expression.expression,
                    evidence,
                    constraint,
                };
                expression = super::allocate_expression(state, result, kind);
            }
        }
    }
    expression
}

pub fn materialize_application(
    state: &mut CheckState,
    function: ElaboratedExpression,
    implicit: Vec<ImplicitApplication>,
    result: TypeId,
    argument: ElaboratedExpression,
) -> ElaboratedExpression {
    let function = materialize_implicit_applications(state, function, implicit);
    let kind = tree::ExpressionKind::TermApplication {
        function: function.expression,
        argument: argument.expression,
    };
    super::allocate_expression(state, result, kind)
}

pub fn check_expression_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut function: ElaboratedExpression,
    arguments: &[lowering::ExpressionArgument],
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
{
    for argument in arguments {
        let step = match argument {
            lowering::ExpressionArgument::Type(Some(argument)) => {
                check_expression_type_application(state, context, function, *argument)?
            }
            lowering::ExpressionArgument::Type(None) => {
                ApplicationStep::Error(context.unknown("missing type argument"))
            }
            lowering::ExpressionArgument::Term(Some(argument)) => {
                check_expression_term_application(state, context, function, *argument)?
            }
            lowering::ExpressionArgument::Term(None) => {
                ApplicationStep::Error(context.unknown("missing term argument"))
            }
        };

        match step {
            ApplicationStep::Applied(expression) => {
                function = expression;
            }
            ApplicationStep::Error(type_id) => {
                return Ok(super::allocate_error_expression(state, type_id));
            }
        }
    }

    Ok(function)
}

fn check_expression_term_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut function: ElaboratedExpression,
    expression_id: lowering::ExpressionId,
) -> QueryResult<ApplicationStep>
where
    Q: ExternalQueries,
{
    let callable =
        resolve_callable(
            state,
            context,
            function.type_id,
            |state, application| match application {
                PendingImplicitApplication::Type { result } => function.type_id = result,
                PendingImplicitApplication::Constraint { constraint, result } => {
                    let evidence = state.push_wanted(constraint);
                    let kind = tree::ExpressionKind::EvidenceApplication {
                        function: function.expression,
                        evidence,
                        constraint,
                    };
                    function = super::allocate_expression(state, result, kind);
                }
            },
        )?;
    let Some((argument, result)) = callable else {
        let type_id = context.unknown("invalid function application");
        return Ok(ApplicationStep::Error(type_id));
    };
    let argument = super::check_expression(state, context, expression_id, argument)?;
    let kind = tree::ExpressionKind::TermApplication {
        function: function.expression,
        argument: argument.expression,
    };
    let application = super::allocate_expression(state, result, kind);
    Ok(ApplicationStep::Applied(application))
}

fn check_expression_type_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut function: ElaboratedExpression,
    argument: lowering::TypeId,
) -> QueryResult<ApplicationStep>
where
    Q: ExternalQueries,
{
    let function_type = function.type_id;

    function = collect_expression_wanteds(state, context, function)?;
    while let Type::Forall(binder_id, body) =
        *context.lookup_type(normalise::expand(state, context, function.type_id)?)
    {
        let binder = context.lookup_forall_binder(binder_id);
        if binder.visible {
            let binder_kind = normalise::expand(state, context, binder.kind)?;
            let (argument, _) = types::check_kind(state, context, argument, binder_kind)?;
            let result = SubstituteName::one(state, context, binder.name, argument, body)?;
            let application =
                ElaboratedExpression { type_id: result, expression: function.expression };
            return Ok(ApplicationStep::Applied(application));
        }

        function.type_id = instantiate_callable_foralls(state, context, binder_id, body)?;
        function = collect_expression_wanteds(state, context, function)?;
    }
    state.insert_error(TypeErrorKind::NoVisibleTypeVariable { function_type });
    let type_id = context.unknown("invalid visible type application");
    Ok(ApplicationStep::Error(type_id))
}

pub fn check_function_term_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    function: TypeId,
    expression_id: lowering::ExpressionId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let Some(UnanchoredApplication { argument, result, .. }) =
        check_unanchored_application(state, context, function)?
    else {
        return Ok(context.unknown("invalid function application"));
    };
    super::check_expression(state, context, expression_id, argument)?;
    Ok(result)
}

pub fn infer_infix_chain<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    head: lowering::ExpressionId,
    tail: &[lowering::InfixPair<lowering::ExpressionId>],
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
{
    let position = state.implications.position();
    let mut infix = super::infer_expression(state, context, head)?;

    for lowering::InfixPair { tick, element } in tail.iter() {
        let Some(tick) = tick else {
            let unknown = context.unknown("missing infix tick");
            return Ok(super::allocate_error_expression(state, unknown));
        };
        let Some(element) = element else {
            let unknown = context.unknown("missing infix element");
            return Ok(super::allocate_error_expression(state, unknown));
        };

        let entries = state.implications.entries_since(position);
        let tick = super::infer_expression(state, context, *tick)?;
        let Some(UnanchoredApplication { implicit, argument, result }) =
            check_unanchored_application(state, context, tick.type_id)?
        else {
            let unknown = context.unknown("invalid function application");
            return Ok(super::allocate_error_expression(state, unknown));
        };
        let (operand, _) = subtype_inferred_expression(state, context, infix, entries, argument)?;
        let applied_tick = materialize_application(state, tick, implicit, result, operand);

        let Some(UnanchoredApplication { implicit, argument, result }) =
            check_unanchored_application(state, context, applied_tick.type_id)?
        else {
            let unknown = context.unknown("invalid function application");
            return Ok(super::allocate_error_expression(state, unknown));
        };
        let element = super::check_expression(state, context, *element, argument)?;
        infix = materialize_application(state, applied_tick, implicit, result, element);
        state.retain_expression_judgment(infix.expression);
    }

    Ok(infix)
}
