//! Implements surface-generic operator chain inference.

use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use indexing::TermItemId;
use lowering::IsElement;
use smallvec::SmallVec;
use sugar::OperatorTree;
use sugar::bracketing::BracketingResult;

use crate::context::CheckContext;
use crate::core::{Type, TypeId, normalise, toolkit, unification};
use crate::error::{ErrorCrumb, TypeErrorKind};
use crate::evidence::EvidenceBinderId;
use crate::implication::{ImplicationEntries, ImplicationId, ImplicationPosition};
use crate::source::synonym::{self, OperatorSaturation};
use crate::source::terms::application::{UnanchoredApplication, check_unanchored_application};
use crate::source::{binder, terms, types};
use crate::state::CheckState;
use crate::{ExternalQueries, OperatorBranchTypes, tree};

#[derive(Copy, Clone, Debug)]
enum OperatorKindMode {
    Infer,
    Check { expected_type: TypeId },
}

pub struct OperatorApplication<Implicit, Elaborated> {
    implicit: Vec<Implicit>,
    argument: (Elaborated, TypeId),
    result_type: TypeId,
}

pub struct OperatorBranch<OperatorId, Item, Implicit, Elaborated> {
    operator_id: OperatorId,
    operator: ((FileId, Item), TypeId),
    left: OperatorApplication<Implicit, Elaborated>,
    right: OperatorApplication<Implicit, Elaborated>,
    entries: ImplicationEntries,
    deferred_start: usize,
}

pub enum KindApplication {
    Argument(TypeId),
    Invalid { function_kind: TypeId },
}

pub fn infer_operator_chain<Q, E>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: E,
) -> QueryResult<(E::Elaborated, TypeId)>
where
    Q: ExternalQueries,
    E: IsOperator<Q>,
{
    let unknown = || (E::unknown_elaborated(context), context.unknown("invalid operator chain"));

    let Some(operator_tree) = E::lookup_tree(context, id) else {
        return Ok(unknown());
    };

    let Ok(operator_tree) = operator_tree else {
        return Ok(unknown());
    };

    traverse_operator_tree(state, context, operator_tree, OperatorKindMode::Infer)
}

pub fn check_operator_chain<Q, E>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: E,
    expected_type: TypeId,
) -> QueryResult<(E::Elaborated, TypeId)>
where
    Q: ExternalQueries,
    E: IsOperator<Q>,
{
    let unknown = || (E::unknown_elaborated(context), expected_type);

    let Some(operator_tree) = E::lookup_tree(context, id) else {
        return Ok(unknown());
    };

    let Ok(operator_tree) = operator_tree else {
        return Ok(unknown());
    };

    traverse_operator_tree(state, context, operator_tree, OperatorKindMode::Check { expected_type })
}

fn traverse_operator_tree<Q, E>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    operator_tree: &OperatorTree<E>,
    mode: OperatorKindMode,
) -> QueryResult<(E::Elaborated, TypeId)>
where
    Q: ExternalQueries,
    E: IsOperator<Q>,
{
    let enclosing = state.implications.current();
    let defer_expansion = state.defer_expansion;
    let result = traverse_operator_tree_core(state, context, operator_tree, mode);
    state.defer_expansion = defer_expansion;
    while state.implications.current() != enclosing {
        state.implications.pop(state.implications.current());
    }
    result
}

fn traverse_operator_tree_core<Q, E>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    operator_tree: &OperatorTree<E>,
    mode: OperatorKindMode,
) -> QueryResult<(E::Elaborated, TypeId)>
where
    Q: ExternalQueries,
    E: IsOperator<Q>,
{
    enum Step<'a, E, Item, Implicit>
    where
        E: IsElement,
    {
        Visit(&'a OperatorTree<E>, OperatorKindMode),
        VisitRight {
            operator_id: E::OperatorId,
            operator: ((FileId, Item), TypeId),
            left: UnanchoredApplication<Implicit>,
            right_tree: &'a OperatorTree<E>,
            mode: OperatorKindMode,
            position: ImplicationPosition,
            defer_expansion: bool,
            deferred_start: usize,
        },
        Apply {
            operator_id: E::OperatorId,
            operator: ((FileId, Item), TypeId),
            left: UnanchoredApplication<Implicit>,
            right: UnanchoredApplication<Implicit>,
            mode: OperatorKindMode,
            position: ImplicationPosition,
            defer_expansion: bool,
            deferred_start: usize,
        },
        Discard {
            mode: OperatorKindMode,
            defer_expansion: bool,
        },
        Abstract(ImplicationId, EvidenceBinderId, TypeId),
    }

    let unknown = |mode, reason| {
        let type_id = match mode {
            OperatorKindMode::Infer => context.unknown(reason),
            OperatorKindMode::Check { expected_type } => expected_type,
        };
        (E::unknown_elaborated(context), type_id)
    };

    let mut pending = SmallVec::<[_; 5]>::new();
    let mut results = SmallVec::<[_; 4]>::new();
    pending.push(Step::Visit(operator_tree, mode));
    while let Some(step) = pending.pop() {
        let (tree, mode) = match step {
            Step::Visit(tree, mode) => (tree, mode),
            Step::Abstract(implication, binder, expected) => {
                let (body, _) = results
                    .pop()
                    .expect("invariant violated: missing constrained operator subtree");
                let value = E::abstract_given(state, binder, expected, body);
                state.implications.pop(implication);
                results.push((value, expected));
                continue;
            }
            Step::VisitRight {
                operator_id,
                operator,
                left,
                right_tree,
                mode,
                position,
                defer_expansion,
                deferred_start,
            } => {
                let (operator_item, _) = operator;
                state.defer_expansion =
                    E::should_defer_expansion(state, context, operator_item, left.result)?;

                let Some(right) = E::check_application(state, context, left.result)? else {
                    let expected_type = context.unknown("invalid operator kind");
                    let right_mode = OperatorKindMode::Check { expected_type };

                    pending.push(Step::Discard { mode, defer_expansion });
                    pending.push(Step::Visit(right_tree, right_mode));
                    continue;
                };

                E::record_branch_types(
                    state,
                    operator_id,
                    left.argument,
                    right.argument,
                    right.result,
                );

                let right_mode = OperatorKindMode::Check { expected_type: right.argument };
                pending.push(Step::Apply {
                    operator_id,
                    operator,
                    left,
                    right,
                    mode,
                    position,
                    defer_expansion,
                    deferred_start,
                });
                pending.push(Step::Visit(right_tree, right_mode));
                continue;
            }
            Step::Discard { mode, defer_expansion } => {
                state.defer_expansion = defer_expansion;

                results.pop().expect("invariant violated: missing right operator argument");
                results.pop().expect("invariant violated: missing left operator argument");

                results.push(unknown(mode, "invalid operator kind"));
                continue;
            }
            Step::Apply {
                operator_id,
                operator,
                left,
                right,
                mode,
                position,
                defer_expansion,
                deferred_start,
            } => {
                state.defer_expansion = defer_expansion;
                let (right_value, _) =
                    results.pop().expect("invariant violated: missing right operator argument");
                let (left_value, _) =
                    results.pop().expect("invariant violated: missing left operator argument");
                let branch = OperatorBranch {
                    operator_id,
                    operator,
                    left: OperatorApplication {
                        implicit: left.implicit,
                        argument: (left_value, left.argument),
                        result_type: left.result,
                    },
                    right: OperatorApplication {
                        implicit: right.implicit,
                        argument: (right_value, right.argument),
                        result_type: right.result,
                    },
                    entries: state.implications.entries_since(position),
                    deferred_start,
                };
                let result = match mode {
                    OperatorKindMode::Infer => E::build(state, context, branch)?,
                    OperatorKindMode::Check { expected_type } => {
                        E::check_result(state, context, branch, expected_type)?
                    }
                };
                results.push(result);
                continue;
            }
        };
        let mode = match mode {
            OperatorKindMode::Infer => OperatorKindMode::Infer,
            OperatorKindMode::Check { expected_type } => {
                let expected_type =
                    E::enter_expected(state, context, expected_type, |id, binder, expected| {
                        pending.push(Step::Abstract(id, binder, expected));
                    })?;
                OperatorKindMode::Check { expected_type }
            }
        };
        match tree {
            OperatorTree::Leaf(None) => results.push(unknown(mode, "missing operator leaf")),
            OperatorTree::Leaf(Some(id)) => {
                let result = match mode {
                    OperatorKindMode::Infer => E::infer_surface(state, context, *id)?,
                    OperatorKindMode::Check { expected_type } => {
                        E::check_surface(state, context, *id, expected_type)?
                    }
                };
                results.push(result);
            }
            OperatorTree::Branch(operator_id, children) => {
                let Some(operator) = E::lookup_operator(context, *operator_id) else {
                    results.push(unknown(mode, "missing operator resolution"));
                    continue;
                };
                let operator_type = E::lookup_item(state, context, operator.0, operator.1)?;
                let left_defers =
                    E::should_defer_expansion(state, context, operator, operator_type)?;

                let position = state.implications.position();
                let Some(left) = E::check_application(state, context, operator_type)? else {
                    results.push(unknown(mode, "invalid operator kind"));
                    continue;
                };

                if let OperatorKindMode::Check { expected_type } = mode {
                    E::enter_result(state, context, left.result, expected_type)?;
                }

                let left_mode = OperatorKindMode::Check { expected_type: left.argument };
                pending.push(Step::VisitRight {
                    operator_id: *operator_id,
                    operator: (operator, operator_type),
                    left,
                    right_tree: &children[1],
                    mode,
                    position,
                    defer_expansion: state.defer_expansion,
                    deferred_start: state.deferred_synonyms.len(),
                });
                state.defer_expansion = left_defers;
                pending.push(Step::Visit(&children[0], left_mode));
            }
        }
    }
    Ok(results.pop().expect("invariant violated: missing operator chain result"))
}

pub trait IsOperator<Q: ExternalQueries>: IsElement {
    type ItemId: Copy;
    type Implicit;
    type Elaborated: Copy;

    fn unknown_elaborated(context: &CheckContext<Q>) -> Self::Elaborated;

    fn lookup_tree<'q>(
        context: &'q CheckContext<Q>,
        id: Self,
    ) -> Option<&'q BracketingResult<Self>>;

    fn lookup_operator(
        context: &CheckContext<Q>,
        id: Self::OperatorId,
    ) -> Option<(FileId, Self::ItemId)>;

    fn lookup_item(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        file_id: FileId,
        item_id: Self::ItemId,
    ) -> QueryResult<TypeId>;

    fn check_application(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        function: TypeId,
    ) -> QueryResult<Option<UnanchoredApplication<Self::Implicit>>>;

    fn infer_surface(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: Self,
    ) -> QueryResult<(Self::Elaborated, TypeId)>;

    fn check_surface(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: Self,
        expected: TypeId,
    ) -> QueryResult<(Self::Elaborated, TypeId)>;

    fn enter_result(
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _partial: TypeId,
        _expected: TypeId,
    ) -> QueryResult<()> {
        Ok(())
    }

    fn check_result(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Implicit, Self::Elaborated>,
        expected: TypeId,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let expected = toolkit::collect_givens(state, context, expected)?;
        unification::subtype(state, context, branch.right.result_type, expected)?;
        Self::build(state, context, branch)
    }

    fn enter_expected(
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        expected: TypeId,
        _enter: impl FnMut(ImplicationId, EvidenceBinderId, TypeId),
    ) -> QueryResult<TypeId> {
        Ok(expected)
    }

    fn abstract_given(
        _state: &mut CheckState,
        _binder: EvidenceBinderId,
        _expected: TypeId,
        _body: Self::Elaborated,
    ) -> Self::Elaborated {
        unreachable!("invariant violated: only expressions introduce evidence abstractions")
    }

    fn should_defer_expansion(
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _operator: (FileId, Self::ItemId),
        _function_type: TypeId,
    ) -> QueryResult<bool> {
        Ok(false)
    }

    fn build(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Implicit, Self::Elaborated>,
    ) -> QueryResult<(Self::Elaborated, TypeId)>;

    fn record_branch_types(
        state: &mut CheckState,
        operator_id: Self::OperatorId,
        left: TypeId,
        right: TypeId,
        result: TypeId,
    );
}

impl<Q: ExternalQueries> IsOperator<Q> for lowering::ExpressionId {
    type ItemId = TermItemId;
    type Implicit = terms::application::ImplicitApplication;
    type Elaborated = Option<terms::ElaboratedExpression>;

    fn unknown_elaborated(_context: &CheckContext<Q>) -> Self::Elaborated {
        None
    }

    fn lookup_tree<'q>(
        context: &'q CheckContext<Q>,
        id: Self,
    ) -> Option<&'q BracketingResult<Self>> {
        context.bracketed.expressions.get(&id)
    }

    fn lookup_operator(
        context: &CheckContext<Q>,
        id: Self::OperatorId,
    ) -> Option<(FileId, Self::ItemId)> {
        context.lowered.tree.get_term_operator(id)
    }

    fn lookup_item(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        file_id: FileId,
        item_id: Self::ItemId,
    ) -> QueryResult<TypeId> {
        toolkit::lookup_file_term_operator(state, context, file_id, item_id)
    }

    fn check_application(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        function: TypeId,
    ) -> QueryResult<Option<UnanchoredApplication<Self::Implicit>>> {
        check_unanchored_application(state, context, function)
    }

    fn infer_surface(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: Self,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let inferred = terms::infer_expression(state, context, id)?;
        Ok((Some(inferred), inferred.type_id))
    }

    fn check_surface(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: Self,
        expected: TypeId,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let checked = terms::check_expression(state, context, id, expected)?;
        Ok((Some(checked), checked.type_id))
    }

    fn check_result(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Implicit, Self::Elaborated>,
        expected: TypeId,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let expected = toolkit::collect_givens(state, context, expected)?;
        let entries = branch.entries;
        let (elaborated, inferred) = Self::build(state, context, branch)?;
        let Some(expression) = elaborated else {
            unification::subtype(state, context, inferred, expected)?;
            return Ok((None, inferred));
        };
        let (checked, _) = terms::application::subtype_inferred_expression(
            state, context, expression, entries, expected,
        )?;
        Ok((Some(checked), checked.type_id))
    }

    fn enter_expected(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        mut expected: TypeId,
        mut enter: impl FnMut(ImplicationId, EvidenceBinderId, TypeId),
    ) -> QueryResult<TypeId> {
        loop {
            expected = normalise::expand(state, context, expected)?;
            let Type::Constrained(constraint, constrained) = *context.lookup_type(expected) else {
                return Ok(expected);
            };
            let implication = state.implications.push();
            let binder = state.push_given(constraint);
            enter(implication, binder, expected);
            expected = constrained;
        }
    }

    fn abstract_given(
        state: &mut CheckState,
        binder: EvidenceBinderId,
        expected: TypeId,
        body: Self::Elaborated,
    ) -> Self::Elaborated {
        body.map(|checked| {
            let kind = tree::ExpressionKind::EvidenceAbstraction {
                binder,
                expression: checked.expression,
            };
            terms::allocate_expression(state, expected, kind)
        })
    }

    fn build(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        OperatorBranch { operator: (operator, operator_type), left, right, .. }: OperatorBranch<
            Self::OperatorId,
            Self::ItemId,
            Self::Implicit,
            Self::Elaborated,
        >,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let (file_id, item_id) = operator;
        let (Some(left_argument), _) = left.argument else {
            return Ok((None, right.result_type));
        };
        let (Some(right_argument), _) = right.argument else {
            return Ok((None, right.result_type));
        };
        let Some((target_file_id, target_item_id)) =
            toolkit::resolve_term_operator_target(context, file_id, item_id)?
        else {
            return Ok((None, right.result_type));
        };

        let operator = terms::allocate_term_reference(
            state,
            context,
            target_file_id,
            target_item_id,
            operator_type,
        )?;
        let left = terms::application::materialize_application(
            state,
            operator,
            left.implicit,
            left.result_type,
            left_argument,
        );
        let expression = terms::application::materialize_application(
            state,
            left,
            right.implicit,
            right.result_type,
            right_argument,
        );
        Ok((Some(expression), right.result_type))
    }

    fn record_branch_types(
        state: &mut CheckState,
        operator_id: Self::OperatorId,
        left: TypeId,
        right: TypeId,
        result: TypeId,
    ) {
        state
            .checked
            .node_types
            .term_operators
            .insert(operator_id, OperatorBranchTypes { left, right, result });
    }
}

impl<Q: ExternalQueries> IsOperator<Q> for lowering::TypeId {
    type ItemId = indexing::TypeItemId;
    type Implicit = KindApplication;
    type Elaborated = TypeId;

    fn unknown_elaborated(context: &CheckContext<Q>) -> Self::Elaborated {
        context.unknown("invalid operator chain")
    }

    fn lookup_tree<'q>(
        context: &'q CheckContext<Q>,
        id: Self,
    ) -> Option<&'q BracketingResult<Self>> {
        context.bracketed.types.get(&id)
    }

    fn lookup_operator(
        context: &CheckContext<Q>,
        id: Self::OperatorId,
    ) -> Option<(FileId, Self::ItemId)> {
        context.lowered.tree.get_type_operator(id)
    }

    fn lookup_item(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        file_id: FileId,
        item_id: Self::ItemId,
    ) -> QueryResult<TypeId> {
        toolkit::lookup_file_type_operator(state, context, file_id, item_id)
    }

    fn check_application(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        function: TypeId,
    ) -> QueryResult<Option<UnanchoredApplication<Self::Implicit>>> {
        let mut implicit = Vec::new();
        let function = types::instantiate_kind_foralls(state, context, function, |argument| {
            implicit.push(KindApplication::Argument(argument));
        })?;

        let function_parts = match *context.lookup_type(function) {
            Type::Unification(_) => toolkit::decompose_function(state, context, function)?,
            _ => toolkit::function_parts(state, context, function)?,
        };

        let (argument, result) = if let Some(function_parts) = function_parts {
            function_parts
        } else {
            implicit.push(KindApplication::Invalid { function_kind: function });

            let argument = state.fresh_unification(context.queries, context.prim.t);
            let result = state.fresh_unification(context.queries, context.prim.t);

            (argument, result)
        };

        Ok(Some(UnanchoredApplication { implicit, argument, result }))
    }

    fn infer_surface(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: Self,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        types::infer_kind(state, context, id)
    }

    fn check_surface(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: Self,
        expected: TypeId,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        types::check_kind(state, context, id, expected)
    }

    fn check_result(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Implicit, Self::Elaborated>,
        expected: TypeId,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let (elaborated_type, result_kind) = Self::build(state, context, branch)?;
        let (elaborated_type, result_kind) = types::instantiate_kind_applications(
            state,
            context,
            elaborated_type,
            result_kind,
            expected,
        )?;

        unification::subkind(state, context, result_kind, expected)?;

        Ok((elaborated_type, result_kind))
    }

    fn should_defer_expansion(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        (file_id, item_id): (FileId, Self::ItemId),
        function_type: TypeId,
    ) -> QueryResult<bool> {
        let Some((target_file_id, target_item_id)) =
            toolkit::resolve_type_operator_target(context, file_id, item_id)?
        else {
            return Ok(false);
        };

        if synonym::is_unsolved_kind(state, context, function_type)?
            || synonym::has_unsolved_kind(state, context, target_file_id, target_item_id)
        {
            return Ok(true);
        }

        Ok(toolkit::lookup_file_synonym(state, context, target_file_id, target_item_id)?.is_some())
    }

    fn build(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        OperatorBranch {
            operator_id, operator: (operator, _), left, right, deferred_start, ..
        }: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Implicit, Self::Elaborated>,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let (file_id, item_id) = operator;
        let Some((target_file_id, target_item_id)) =
            toolkit::resolve_type_operator_target(context, file_id, item_id)?
        else {
            let unknown = context.unknown("missing operator resolution");
            return Ok((unknown, unknown));
        };

        let target = (target_file_id, target_item_id);
        let saturation = synonym::check_synonym_operator(state, context, operator_id, target)?;

        if let OperatorSaturation::Partial = saturation {
            let unknown = context.unknown("partial synonym application");
            return Ok((unknown, unknown));
        }

        let mut elaborated_type =
            toolkit::intern_type_reference(context, target_file_id, target_item_id)?;

        for application in [&left, &right] {
            let OperatorApplication { implicit, argument: (argument_type, _), .. } = application;
            let argument_type = *argument_type;

            for kind_application in implicit {
                match *kind_application {
                    KindApplication::Argument(kind_argument) => {
                        elaborated_type =
                            context.intern_kind_application(elaborated_type, kind_argument);
                    }
                    KindApplication::Invalid { function_kind } => {
                        if !matches!(context.lookup_type(function_kind), Type::Unknown(_)) {
                            state.insert_error(TypeErrorKind::InvalidTypeApplication {
                                function_type: elaborated_type,
                                function_kind,
                                argument_type,
                            });
                        }

                        let unknown = context.unknown("cannot apply operator type");
                        return Ok((unknown, unknown));
                    }
                }
            }

            elaborated_type = context.intern_application(elaborated_type, argument_type);
        }

        if let OperatorSaturation::Deferred = saturation {
            let error = TypeErrorKind::PartialSynonymApplication {
                file_id: target_file_id,
                type_id: target_item_id,
            };
            state.with_error_crumb(ErrorCrumb::TypeOperator(operator_id), |state| {
                state.defer_partial_synonym(elaborated_type, error);
            });
        }

        let result_kind = normalise::normalise(state, context, right.result_type);
        synonym::check_saturation(state, context, deferred_start, (elaborated_type, result_kind))
    }

    fn record_branch_types(
        state: &mut CheckState,
        operator_id: Self::OperatorId,
        left: TypeId,
        right: TypeId,
        result: TypeId,
    ) {
        state
            .checked
            .node_types
            .type_operators
            .insert(operator_id, OperatorBranchTypes { left, right, result });
    }
}

impl<Q: ExternalQueries> IsOperator<Q> for lowering::BinderId {
    type ItemId = TermItemId;
    type Implicit = terms::application::ImplicitApplication;
    type Elaborated = Option<binder::ElaboratedBinder>;

    fn unknown_elaborated(_context: &CheckContext<Q>) -> Self::Elaborated {
        None
    }

    fn lookup_tree<'q>(
        context: &'q CheckContext<Q>,
        id: Self,
    ) -> Option<&'q BracketingResult<Self>> {
        context.bracketed.binders.get(&id)
    }

    fn lookup_operator(
        context: &CheckContext<Q>,
        id: Self::OperatorId,
    ) -> Option<(FileId, Self::ItemId)> {
        context.lowered.tree.get_term_operator(id)
    }

    fn lookup_item(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        file_id: FileId,
        item_id: Self::ItemId,
    ) -> QueryResult<TypeId> {
        toolkit::lookup_file_term_operator(state, context, file_id, item_id)
    }

    fn check_application(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        function: TypeId,
    ) -> QueryResult<Option<UnanchoredApplication<Self::Implicit>>> {
        check_unanchored_application(state, context, function)
    }

    fn infer_surface(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: Self,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let inferred = binder::infer_binder(state, context, id)?;
        Ok((Some(inferred), inferred.type_id))
    }

    fn check_surface(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: Self,
        expected: TypeId,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let checked = binder::check_binder(state, context, id, expected)?;
        Ok((Some(checked), checked.type_id))
    }

    fn enter_result(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        partial: TypeId,
        expected: TypeId,
    ) -> QueryResult<()> {
        let partial = normalise::expand(state, context, partial)?;
        if let Some((_, result)) = toolkit::function_parts(state, context, partial)? {
            unification::subtype(state, context, result, expected)?;
        }

        Ok(())
    }

    fn check_result(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Implicit, Self::Elaborated>,
        expected: TypeId,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let partial = normalise::expand(state, context, branch.left.result_type)?;
        if toolkit::function_parts(state, context, partial)?.is_none() {
            unification::subtype(state, context, branch.right.result_type, expected)?;
        }

        Self::build(state, context, branch)
    }

    fn build(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        OperatorBranch { operator_id, operator: (operator, _), left, right, .. }: OperatorBranch<
            Self::OperatorId,
            Self::ItemId,
            Self::Implicit,
            Self::Elaborated,
        >,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let (file_id, item_id) = operator;
        let (Some(left), _) = left.argument else {
            return Ok((None, right.result_type));
        };
        let (Some(right_argument), _) = right.argument else {
            return Ok((None, right.result_type));
        };
        let Some(resolution) = toolkit::resolve_term_operator_target(context, file_id, item_id)?
        else {
            return Ok((None, right.result_type));
        };

        let arguments = [left.binder, right_argument.binder];
        let kind = tree::BinderKind::Constructor { resolution, arguments: Arc::from(arguments) };
        let binder = state.allocate_operator_binder(operator_id, right.result_type, kind);
        let elaborated = binder::ElaboratedBinder { type_id: right.result_type, binder };
        Ok((Some(elaborated), right.result_type))
    }

    fn record_branch_types(
        state: &mut CheckState,
        operator_id: Self::OperatorId,
        left: TypeId,
        right: TypeId,
        result: TypeId,
    ) {
        state
            .checked
            .node_types
            .term_operators
            .insert(operator_id, OperatorBranchTypes { left, right, result });
    }
}
