use std::iter;

use building_types::QueryResult;
use itertools::Itertools;

use crate::context::CheckContext;
use crate::core::{Type, TypeId, normalise, toolkit, unification};
use crate::error::{ErrorCrumb, TermErrorKind};
use crate::implication::{ImplicationId, ImplicationPosition};
use crate::source::binder;
use crate::source::terms::{ElaboratedExpression, application, form_let};
use crate::state::{CheckState, SkolemOwner};
use crate::{ExternalQueries, tree};

pub struct DesugaredFunction {
    resolution: Option<lowering::TermVariableResolution>,
    type_id: TypeId,
}

impl DesugaredFunction {
    pub fn type_id(&self) -> TypeId {
        self.type_id
    }

    pub fn allocate_expression(&self, state: &mut CheckState) -> ElaboratedExpression {
        if let Some(resolution) = self.resolution {
            let resolution = tree::VariableResolution::Source(resolution);
            let kind = tree::ExpressionKind::Variable { resolution };
            super::allocate_expression(state, self.type_id, kind)
        } else {
            super::allocate_error_expression(state, self.type_id)
        }
    }
}

enum DoStep<'a> {
    Bind {
        statement: lowering::DoStatementId,
        binder_type: TypeId,
        binder: tree::BinderId,
        expression: Option<lowering::ExpressionId>,
    },
    Discard {
        statement: lowering::DoStatementId,
        expression: Option<lowering::ExpressionId>,
    },
    Let {
        statement: lowering::DoStatementId,
        statements: &'a [lowering::LetBindingChunk],
    },
}

impl DoStep<'_> {
    fn is_action(&self) -> bool {
        matches!(self, Self::Bind { .. } | Self::Discard { .. })
    }
}

struct CheckedDoApplication {
    lambda: ElaboratedExpression,
    expression: ElaboratedExpression,
    body: Option<ImplicationId>,
}

enum CheckedDoStep {
    Application {
        statement: lowering::DoStatementId,
        application: CheckedDoApplication,
        binder: tree::BinderId,
    },
    MissingApplication {
        statement: lowering::DoStatementId,
        binder: tree::BinderId,
        lambda_type: TypeId,
        result: TypeId,
    },
    Let {
        statement: lowering::DoStatementId,
        bindings: tree::LetBindings,
    },
}

enum DoBlockFinalStep {
    Empty,
    InvalidBind { statement: lowering::DoStatementId, expression: Option<lowering::ExpressionId> },
    Discard { expression: Option<lowering::ExpressionId> },
    InvalidLet { statement: lowering::DoStatementId },
}

impl DoBlockFinalStep {
    fn is_invalid_let(&self) -> bool {
        matches!(self, Self::InvalidLet { .. })
    }
}

/// Lookup `bind` from resolution, or synthesize `?m ?a -> (?a -> ?m ?b) -> ?m ?b`.
pub fn lookup_or_synthesise_bind<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    resolution: Option<lowering::TermVariableResolution>,
) -> QueryResult<DesugaredFunction>
where
    Q: ExternalQueries,
{
    let type_id = if let Some(resolution) = resolution {
        toolkit::lookup_term_variable(state, context, resolution)
    } else {
        let m = state.fresh_unification(context.queries, context.prim.type_to_type);
        let a = state.fresh_unification(context.queries, context.prim.t);
        let b = state.fresh_unification(context.queries, context.prim.t);
        let m_a = context.intern_application(m, a);
        let m_b = context.intern_application(m, b);
        let a_to_m_b = context.intern_function(a, m_b);
        Ok(context.intern_function_list(&[m_a, a_to_m_b], m_b))
    }?;
    Ok(DesugaredFunction { resolution, type_id })
}

/// Lookup `discard` from resolution, or synthesize `?m ?a -> (?a -> ?m ?b) -> ?m ?b`.
pub fn lookup_or_synthesise_discard<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    resolution: Option<lowering::TermVariableResolution>,
) -> QueryResult<DesugaredFunction>
where
    Q: ExternalQueries,
{
    // Same shape as bind
    lookup_or_synthesise_bind(state, context, resolution)
}

/// Lookup `map` from resolution, or synthesize `(?a -> ?b) -> ?f ?a -> ?f ?b`.
pub fn lookup_or_synthesise_map<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    resolution: Option<lowering::TermVariableResolution>,
) -> QueryResult<DesugaredFunction>
where
    Q: ExternalQueries,
{
    let type_id = if let Some(resolution) = resolution {
        toolkit::lookup_term_variable(state, context, resolution)
    } else {
        let f = state.fresh_unification(context.queries, context.prim.type_to_type);
        let a = state.fresh_unification(context.queries, context.prim.t);
        let b = state.fresh_unification(context.queries, context.prim.t);
        let f_a = context.intern_application(f, a);
        let f_b = context.intern_application(f, b);
        let a_to_b = context.intern_function(a, b);
        Ok(context.intern_function_list(&[a_to_b, f_a], f_b))
    }?;
    Ok(DesugaredFunction { resolution, type_id })
}

/// Lookup `apply` from resolution, or synthesize `?f (?a -> ?b) -> ?f ?a -> ?f ?b`.
pub fn lookup_or_synthesise_apply<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    resolution: Option<lowering::TermVariableResolution>,
) -> QueryResult<DesugaredFunction>
where
    Q: ExternalQueries,
{
    let type_id = if let Some(resolution) = resolution {
        toolkit::lookup_term_variable(state, context, resolution)
    } else {
        let f = state.fresh_unification(context.queries, context.prim.type_to_type);
        let a = state.fresh_unification(context.queries, context.prim.t);
        let b = state.fresh_unification(context.queries, context.prim.t);
        let a_to_b = context.intern_function(a, b);
        let f_a_to_b = context.intern_application(f, a_to_b);
        let f_a = context.intern_application(f, a);
        let f_b = context.intern_application(f, b);
        Ok(context.intern_function_list(&[f_a_to_b, f_a], f_b))
    }?;
    Ok(DesugaredFunction { resolution, type_id })
}

/// Lookup `pure` from resolution, or synthesize `?a -> ?f ?a`.
pub fn lookup_or_synthesise_pure<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    resolution: Option<lowering::TermVariableResolution>,
) -> QueryResult<DesugaredFunction>
where
    Q: ExternalQueries,
{
    let type_id = if let Some(resolution) = resolution {
        toolkit::lookup_term_variable(state, context, resolution)
    } else {
        let f = state.fresh_unification(context.queries, context.prim.type_to_type);
        let a = state.fresh_unification(context.queries, context.prim.t);
        let f_a = context.intern_application(f, a);
        Ok(context.intern_function(a, f_a))
    }?;
    Ok(DesugaredFunction { resolution, type_id })
}

pub fn infer_do<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    bind: Option<lowering::TermVariableResolution>,
    discard: Option<lowering::TermVariableResolution>,
    statement_id: &[lowering::DoStatementId],
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
{
    // First, perform a forward pass where variable bindings are bound
    // to unification variables. Let bindings are not checked here to
    // avoid premature solving of unification variables. Instead, they
    // are checked inline during the statement checking loop.
    let mut steps = Vec::new();
    for &statement_id in statement_id.iter() {
        let Some(statement) = context.lowered.tree.get_do_statement(statement_id) else {
            continue;
        };
        match statement {
            lowering::DoStatement::Bind { binder, expression } => {
                let (binder_type, binder) = if let Some(binder) = binder {
                    let binder = binder::infer_binder(state, context, *binder)?;
                    (binder.type_id, binder.binder)
                } else {
                    let binder_type = state.fresh_unification(context.queries, context.prim.t);
                    let binder = state.allocate_generated_binder(
                        statement_id,
                        binder_type,
                        tree::BinderKind::Error,
                    );
                    (binder_type, binder)
                };
                steps.push(DoStep::Bind {
                    statement: statement_id,
                    binder_type,
                    binder,
                    expression: *expression,
                });
            }
            lowering::DoStatement::Let { statements } => {
                steps.push(DoStep::Let { statement: statement_id, statements });
            }
            lowering::DoStatement::Discard { expression } => {
                steps.push(DoStep::Discard { statement: statement_id, expression: *expression });
            }
        }
    }

    let final_step = match steps.last() {
        Some(DoStep::Bind { statement, expression, .. }) => {
            DoBlockFinalStep::InvalidBind { statement: *statement, expression: *expression }
        }
        Some(DoStep::Discard { expression, .. }) => {
            DoBlockFinalStep::Discard { expression: *expression }
        }
        Some(DoStep::Let { statement, .. }) => {
            DoBlockFinalStep::InvalidLet { statement: *statement }
        }
        None => DoBlockFinalStep::Empty,
    };

    let (has_bind_step, has_discard_step) = {
        let mut has_bind = false;
        let mut has_discard = false;
        for (position, statement) in steps.iter().with_position() {
            let is_final = position.is_last();
            match statement {
                DoStep::Bind { .. } => has_bind = true,
                DoStep::Discard { .. } if !is_final => has_discard = true,
                _ => (),
            }
        }
        (has_bind, has_discard)
    };

    let bind_function =
        if has_bind_step { Some(lookup_or_synthesise_bind(state, context, bind)?) } else { None };

    let discard_function = if has_discard_step {
        Some(lookup_or_synthesise_discard(state, context, discard)?)
    } else {
        None
    };

    let final_expression = match final_step {
        DoBlockFinalStep::Empty => {
            state.insert_error(TermErrorKind::EmptyDoBlock);
            let type_id = context.unknown("empty do block");
            return Ok(super::allocate_error_expression(state, type_id));
        }
        // Technically valid, syntactically disallowed. This allows
        // partially-written do expressions to infer, with a friendly
        // warning to nudge the user that `bind` is prohibited.
        DoBlockFinalStep::InvalidBind { statement, expression } => {
            state.with_error_crumb(ErrorCrumb::InferringDoBind(statement), |state| {
                state.insert_error(TermErrorKind::InvalidFinalBind);
            });
            let Some(expression) = expression else {
                state.insert_error(TermErrorKind::EmptyDoBlock);
                let type_id = context.unknown("empty do block");
                return Ok(super::allocate_error_expression(state, type_id));
            };
            Some(expression)
        }
        DoBlockFinalStep::Discard { expression } => {
            let Some(expression) = expression else {
                state.insert_error(TermErrorKind::EmptyDoBlock);
                let type_id = context.unknown("empty do block");
                return Ok(super::allocate_error_expression(state, type_id));
            };
            Some(expression)
        }
        DoBlockFinalStep::InvalidLet { statement } => {
            state.with_error_crumb(ErrorCrumb::CheckingDoLet(statement), |state| {
                state.insert_error(TermErrorKind::InvalidFinalLet);
            });
            None
        }
    };

    // Create unification variables that each statement in the do expression
    // will unify against. The next section will get into more detail how
    // these are used. These unification variables are used to enable GHC-like
    // left-to-right checking of do expressions while maintaining the same
    // semantics as rebindable `do` in PureScript. When there is an invalid
    // final let, we synthesise a placeholder continuation for the missing
    // final expression, such that checking and inference proceeds as normal.
    let mut continuation_count = steps.iter().filter(|step| step.is_action()).count();
    continuation_count += usize::from(final_step.is_invalid_let());

    let continuation_types =
        iter::repeat_with(|| state.fresh_unification(context.queries, context.prim.t))
            .take(continuation_count)
            .collect_vec();

    // Let's trace over the following example:
    //
    //   main = do
    //     a <- effect
    //     b <- aff
    //     pure { a, b }
    //
    // For the first statement, we know the following information. We
    // instantiate the `bind` function to prepare it for application.
    // The first argument is easy, it's just the expression_type; the
    // second argument involves synthesising a function type using the
    // `binder_type` and the `next` continuation. The application of
    // these arguments creates important unifications, listed below.
    // Additionally, we also create a unification to unify the `now`
    // type with the result of the `bind` application.
    //
    //   expression_type := Effect Int
    //   binder_type     := ?a
    //   now             := ?0
    //   next            := ?1
    //   lambda_type     := ?a -> ?1
    //
    //   bind_type       := m a -> (a -> m b) -> m b
    //                   |
    //                   := apply(expression_type)
    //                   := (Int -> Effect ?r1) -> Effect ?r1
    //                   |
    //                   := apply(lambda_type)
    //                   := Effect ?r1
    //                   |
    //                   >> ?a := Int
    //                   >> ?1 := Effect ?r1
    //                   >> ?0 := Effect ?r1
    //
    // For the second statement, we know the following information.
    // The `now` type was already solved by the previous statement,
    // and an error should surface once we check the inferred type
    // of the statement against it.
    //
    //   expression_type := Aff Int
    //   binder_type     := ?b
    //   now             := ?1 := Effect ?r1
    //   next            := ?2
    //   lambda_type     := ?b -> ?2
    //
    //   bind_type       := m a -> (a -> m b) -> m b
    //                   |
    //                   := apply(expression_type)
    //                   := (Int -> Aff ?r2) -> Aff ?r2
    //                   |
    //                   := apply(lambda_type)
    //                   := Aff ?r2
    //                   |
    //                   >> ?b := Int
    //                   >> ?2 := Aff ?r2
    //                   |
    //                   >> ?1         ~ Aff ?r2
    //                   >> Effect ?r1 ~ Aff ?r2
    //                   |
    //                   >> Oh no!
    //
    // This unification error is expected, but this left-to-right checking
    // approach significantly improves the reported error positions compared
    // to the previous approach that emulated desugared checking.

    let mut continuations = continuation_types.iter().tuple_windows::<(_, _)>();
    let mut checked_steps = Vec::new();
    let enclosing = state.implications.current();

    for step in &steps {
        match step {
            DoStep::Let { statement, statements } => {
                let bindings = state
                    .with_error_crumb(ErrorCrumb::CheckingDoLet(*statement), |state| {
                        form_let::check_let_chunks(state, context, statements)
                    })?;
                checked_steps.push(CheckedDoStep::Let { statement: *statement, bindings });
            }
            DoStep::Bind { statement, binder_type, binder, expression } => {
                let Some((&now_type, &next_type)) = continuations.next() else {
                    continue;
                };
                let Some(expression) = *expression else {
                    let lambda_type = context.intern_function(*binder_type, next_type);
                    checked_steps.push(CheckedDoStep::MissingApplication {
                        statement: *statement,
                        binder: *binder,
                        lambda_type,
                        result: now_type,
                    });
                    continue;
                };
                let function = bind_function
                    .as_ref()
                    .expect("invariant violated: desugared bind function was not initialised");
                let application =
                    state.with_error_crumb(ErrorCrumb::InferringDoBind(*statement), |state| {
                        let position = state.implications.position();
                        let application = infer_do_bind_core(
                            state,
                            context,
                            function,
                            next_type,
                            expression,
                            (*binder, *binder_type),
                        )?;
                        let application =
                            check_do_application(state, context, application, position, now_type)?;
                        Ok(application)
                    })?;
                if let Some(body) = application.body {
                    state.implications.enter(body);
                }

                checked_steps.push(CheckedDoStep::Application {
                    statement: *statement,
                    application,
                    binder: *binder,
                });
            }
            DoStep::Discard { statement, expression } => {
                let Some((&now_type, &next_type)) = continuations.next() else {
                    continue;
                };
                let Some(expression) = *expression else {
                    let binder_type = context.unknown("missing do discard binder");
                    let binder = state.allocate_generated_binder(
                        *statement,
                        binder_type,
                        tree::BinderKind::Wildcard,
                    );
                    let lambda_type = context.intern_function(binder_type, next_type);
                    checked_steps.push(CheckedDoStep::MissingApplication {
                        statement: *statement,
                        binder,
                        lambda_type,
                        result: now_type,
                    });
                    continue;
                };
                let function = discard_function
                    .as_ref()
                    .expect("invariant violated: desugared discard function was not initialised");
                let (binder, application) = state.with_error_crumb(
                    ErrorCrumb::InferringDoDiscard(*statement),
                    |state| {
                        let position = state.implications.position();
                        let (binder, application) = infer_do_discard_core(
                            state, context, function, next_type, expression, *statement,
                        )?;
                        let application =
                            check_do_application(state, context, application, position, now_type)?;
                        Ok((binder, application))
                    },
                )?;
                if let Some(body) = application.body {
                    state.implications.enter(body);
                }

                checked_steps.push(CheckedDoStep::Application {
                    statement: *statement,
                    application,
                    binder,
                });
            }
        }
    }

    // The `first_continuation` is the overall type of the do expression,
    // built iteratively and through solving unification variables. On
    // the other hand, the `final_continuation` is the expected type for
    // the final statement in the do expression. If there is only a single
    // statement in the do expression, then these two bindings are equivalent.
    let first_continuation =
        *continuation_types.first().expect("invariant violated: empty continuation_types");
    let final_continuation =
        *continuation_types.last().expect("invariant violated: empty continuation_types");

    let is_inferred = !has_bind_step
        && !has_discard_step
        && form_let::is_unsolved(state, context, final_continuation)?;

    let final_expression = if let Some(final_expression) = final_expression {
        super::check_expression(state, context, final_expression, final_continuation)?
    } else {
        super::allocate_error_expression(state, final_continuation)
    };
    state.implications.enter(enclosing);

    if is_inferred {
        state.inferred_bodies.push(final_expression.expression);
    }

    let mut continuation = ElaboratedExpression { type_id: final_continuation, ..final_expression };

    for step in checked_steps.into_iter().rev() {
        let statement = match step {
            CheckedDoStep::Application { statement, application, binder } => {
                state.checked.tree.insert_binder_statement(binder, statement);
                let CheckedDoApplication { lambda, expression, .. } = application;
                let kind = tree::ExpressionKind::Lambda {
                    binders: vec![binder].into(),
                    expression: continuation.expression,
                };
                state.checked.tree.set_expression_kind(lambda.expression, kind);
                attribute_do_statement(state, lambda.expression, statement);
                continuation = expression;
                statement
            }
            CheckedDoStep::MissingApplication { statement, binder, lambda_type, result } => {
                state.checked.tree.insert_binder_statement(binder, statement);
                let kind = tree::ExpressionKind::Lambda {
                    binders: vec![binder].into(),
                    expression: continuation.expression,
                };
                let lambda = super::allocate_expression(state, lambda_type, kind);
                attribute_do_statement(state, lambda.expression, statement);
                let function_type = context.intern_function(lambda_type, result);
                let function = super::allocate_error_expression(state, function_type);
                continuation = application::materialize_application(
                    state,
                    function,
                    Vec::new(),
                    result,
                    lambda,
                );
                statement
            }
            CheckedDoStep::Let { statement, bindings } => {
                let kind =
                    tree::ExpressionKind::Let { bindings, expression: continuation.expression };
                continuation = super::allocate_expression(state, continuation.type_id, kind);
                statement
            }
        };
        attribute_do_statement(state, continuation.expression, statement);
    }

    Ok(ElaboratedExpression { type_id: first_continuation, ..continuation })
}

pub fn attribute_do_statement(
    state: &mut CheckState,
    expression: tree::ExpressionId,
    statement: lowering::DoStatementId,
) {
    let source = tree::ExpressionSource::DoStatement(statement);
    state.checked.tree.attribute_expression(expression, source);
}

fn check_do_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    application: CheckedDoApplication,
    position: ImplicationPosition,
    expected: TypeId,
) -> QueryResult<CheckedDoApplication>
where
    Q: ExternalQueries,
{
    let CheckedDoApplication { lambda, expression, body } = application;

    let entries = state.implications.entries_since(position);
    let (expression, implication) =
        application::subtype_inferred_expression(state, context, expression, entries, expected)?;

    Ok(CheckedDoApplication { lambda, expression, body: body.or(implication) })
}

fn infer_do_bind_core<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    function: &DesugaredFunction,
    continuation_type: TypeId,
    expression: lowering::ExpressionId,
    (binder, binder_type): (tree::BinderId, TypeId),
) -> QueryResult<CheckedDoApplication>
where
    Q: ExternalQueries,
{
    let function_type = normalise::expand(state, context, function.type_id())?;
    let is_unsolved = matches!(context.lookup_type(function_type), Type::Unification(_));

    let (application, expression, entries) = if is_unsolved {
        let position = state.implications.position();
        let expression = super::infer_expression(state, context, expression)?;
        let entries = state.implications.entries_since(position);
        let application =
            application::check_unanchored_application(state, context, function.type_id())?;
        (application, expression, entries)
    } else {
        let application =
            application::check_unanchored_application(state, context, function.type_id())?;
        let position = state.implications.position();
        let expression = super::infer_expression(state, context, expression)?;
        let entries = state.implications.entries_since(position);
        (application, expression, entries)
    };

    let lambda_type = context.intern_function(binder_type, continuation_type);

    let Some(application::UnanchoredApplication { implicit, argument, result }) = application
    else {
        return Ok(invalid_do_application(state, context, lambda_type));
    };
    let (expression, _) =
        application::subtype_inferred_expression(state, context, expression, entries, argument)?;
    let function = function.allocate_expression(state);
    let function =
        application::materialize_application(state, function, implicit, result, expression);

    let Some(application::UnanchoredApplication { implicit, argument, result }) =
        application::check_unanchored_application(state, context, function.type_id)?
    else {
        return Ok(invalid_do_application(state, context, lambda_type));
    };

    let expanded_argument = normalise::expand(state, context, argument)?;
    if let Some((parameter_type, _)) = toolkit::function_parts(state, context, expanded_argument)? {
        preserve_polymorphic_fields(state, context, binder_type, parameter_type)?;
    }

    let introduced_scope = state.next_skolem_scope();
    let lambda = super::allocate_error_expression(state, lambda_type);
    let position = state.implications.position();
    let entries = state.implications.entries_since(position);
    let (checked_lambda, body) =
        application::subtype_owned_expression(state, context, lambda, entries, argument, |_| {
            [SkolemOwner::Binder(binder)]
        })?;

    if state.next_skolem_scope() != introduced_scope {
        state.retain_expression_judgment(function.expression);
    }

    let expression =
        application::materialize_application(state, function, implicit, result, checked_lambda);
    Ok(CheckedDoApplication { lambda, expression, body })
}

fn preserve_polymorphic_fields<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_type: TypeId,
    parameter_type: TypeId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let Some(binder_row) = binder::extract_expected_row(state, context, binder_type)? else {
        return Ok(());
    };

    let Some(parameter_row) = binder::extract_expected_row(state, context, parameter_type)? else {
        return Ok(());
    };

    for binder_field in binder_row.fields.iter() {
        let parameter_field =
            parameter_row.fields.iter().find(|field| field.label == binder_field.label);
        let Some(parameter_field) = parameter_field else { continue };

        let binder_field_type = normalise::expand(state, context, binder_field.id)?;
        let parameter_field_type = normalise::expand(state, context, parameter_field.id)?;

        if let Type::Unification(_) = context.lookup_type(binder_field_type)
            && let Type::Forall(_, _) = context.lookup_type(parameter_field_type)
        {
            unification::unify(state, context, binder_field_type, parameter_field.id)?;
        } else {
            preserve_polymorphic_fields(state, context, binder_field_type, parameter_field_type)?;
        }
    }

    Ok(())
}

fn infer_do_discard_core<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    function: &DesugaredFunction,
    continuation_type: TypeId,
    expression: lowering::ExpressionId,
    statement: lowering::DoStatementId,
) -> QueryResult<(tree::BinderId, CheckedDoApplication)>
where
    Q: ExternalQueries,
{
    let binder_type = state.fresh_unification(context.queries, context.prim.t);
    let binder =
        state.allocate_generated_binder(statement, binder_type, tree::BinderKind::Wildcard);
    let binding = (binder, binder_type);
    let application =
        infer_do_bind_core(state, context, function, continuation_type, expression, binding)?;
    Ok((binder, application))
}

fn invalid_do_application(
    state: &mut CheckState,
    context: &CheckContext<impl ExternalQueries>,
    lambda_type: TypeId,
) -> CheckedDoApplication {
    let result = context.unknown("invalid function application");
    let function_type = context.intern_function(lambda_type, result);
    let function = super::allocate_error_expression(state, function_type);
    let lambda = super::allocate_error_expression(state, lambda_type);
    let expression =
        application::materialize_application(state, function, Vec::new(), result, lambda);
    CheckedDoApplication { lambda, expression, body: None }
}
