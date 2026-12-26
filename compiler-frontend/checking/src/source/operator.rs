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
use crate::evidence::EvidenceBinderId;
use crate::implication::ImplicationId;
use crate::source::terms::application::{UnanchoredApplication, check_unanchored_application};
use crate::source::types::application;
use crate::source::{binder, synonym, terms, types};
use crate::state::CheckState;
use crate::{ExternalQueries, OperatorBranchTypes, tree};

#[derive(Copy, Clone, Debug)]
enum OperatorKindMode {
    Infer,
    Check { expected_type: TypeId, elaborating: bool },
}

pub struct OperatorApplication<Elaborated> {
    implicit: Vec<terms::application::ImplicitApplication>,
    argument: (Elaborated, TypeId),
    result_type: TypeId,
}

pub struct OperatorBranch<OperatorId, Item, Elaborated> {
    operator_id: OperatorId,
    operator: ((FileId, Item), TypeId),
    left: OperatorApplication<Elaborated>,
    right: OperatorApplication<Elaborated>,
    result_type: TypeId,
}

pub struct OperatorBranchPlan {
    left: UnanchoredApplication,
    right: UnanchoredApplication,
    result_type: TypeId,
    arity_matches: bool,
}

fn binary_branch_plan<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    operator_type: TypeId,
) -> QueryResult<Option<OperatorBranchPlan>>
where
    Q: ExternalQueries,
{
    let Some(left) = check_unanchored_application(state, context, operator_type)? else {
        return Ok(None);
    };
    let Some(right) = check_unanchored_application(state, context, left.result)? else {
        return Ok(None);
    };
    let result_type = right.result;
    Ok(Some(OperatorBranchPlan { left, right, result_type, arity_matches: true }))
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

pub(super) fn check_binder_operator_chain<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: lowering::BinderId,
    expected_type: TypeId,
    elaborating: bool,
) -> QueryResult<(Option<binder::ElaboratedBinder>, TypeId)>
where
    Q: ExternalQueries,
{
    let unknown = || (None, expected_type);

    let Some(operator_tree) = lowering::BinderId::lookup_tree(context, id) else {
        return Ok(unknown());
    };

    let Ok(operator_tree) = operator_tree else {
        return Ok(unknown());
    };

    traverse_operator_tree(
        state,
        context,
        operator_tree,
        OperatorKindMode::Check { expected_type, elaborating },
    )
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

    traverse_operator_tree(
        state,
        context,
        operator_tree,
        OperatorKindMode::Check { expected_type, elaborating: true },
    )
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
    enum Step<'a, E: IsElement, Item> {
        Visit(&'a OperatorTree<E>, OperatorKindMode),
        Apply {
            operator_id: E::OperatorId,
            operator: ((FileId, Item), TypeId),
            left: UnanchoredApplication,
            right: UnanchoredApplication,
            result_type: TypeId,
            arity_matches: bool,
            mode: OperatorKindMode,
            defer_expansion: bool,
        },
        Abstract(ImplicationId, EvidenceBinderId, TypeId),
    }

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
            Step::Apply {
                operator_id,
                operator,
                left,
                right,
                result_type,
                arity_matches,
                mode,
                defer_expansion,
            } => {
                state.defer_expansion = defer_expansion;
                let (right_value, _) =
                    results.pop().expect("invariant violated: missing right operator argument");
                let (left_value, _) =
                    results.pop().expect("invariant violated: missing left operator argument");
                let mut branch = OperatorBranch {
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
                    result_type,
                };
                let result = match mode {
                    OperatorKindMode::Infer => E::build(state, context, branch)?,
                    OperatorKindMode::Check { expected_type, elaborating } => {
                        if arity_matches {
                            E::check_result(state, context, branch, expected_type, elaborating)?
                        } else {
                            binder::defer_constructor_recovery(state, expected_type, result_type);
                            branch.result_type = expected_type;
                            E::build(state, context, branch)?
                        }
                    }
                };
                results.push(result);
                continue;
            }
        };
        let mode = match mode {
            OperatorKindMode::Infer => OperatorKindMode::Infer,
            OperatorKindMode::Check { expected_type, elaborating } => {
                let expected_type =
                    E::enter_expected(state, context, expected_type, |id, binder, expected| {
                        pending.push(Step::Abstract(id, binder, expected));
                    })?;
                OperatorKindMode::Check { expected_type, elaborating }
            }
        };
        let unknown = |reason| {
            let type_id = match mode {
                OperatorKindMode::Infer => context.unknown(reason),
                OperatorKindMode::Check { expected_type, .. } => expected_type,
            };
            (E::unknown_elaborated(context), type_id)
        };
        match tree {
            OperatorTree::Leaf(None) => results.push(unknown("missing operator leaf")),
            OperatorTree::Leaf(Some(id)) => {
                let result = match mode {
                    OperatorKindMode::Infer => E::infer_surface(state, context, *id)?,
                    OperatorKindMode::Check { expected_type, .. } => {
                        E::check_surface(state, context, *id, expected_type)?
                    }
                };
                results.push(result);
            }
            OperatorTree::Branch(operator_id, children) => {
                let Some(operator) = E::lookup_operator(context, *operator_id) else {
                    results.push(unknown("missing operator resolution"));
                    continue;
                };
                let operator_type = E::lookup_item(state, context, operator.0, operator.1)?;
                let Some(OperatorBranchPlan { left, right, result_type, arity_matches }) =
                    E::plan_branch(state, context, operator, operator_type)?
                else {
                    results.push(unknown("invalid operator kind"));
                    continue;
                };
                E::record_branch_types(
                    state,
                    *operator_id,
                    left.argument,
                    right.argument,
                    result_type,
                );
                let left_mode =
                    OperatorKindMode::Check { expected_type: left.argument, elaborating: true };
                let right_mode =
                    OperatorKindMode::Check { expected_type: right.argument, elaborating: true };
                pending.push(Step::Apply {
                    operator_id: *operator_id,
                    operator: (operator, operator_type),
                    left,
                    right,
                    result_type,
                    arity_matches,
                    mode,
                    defer_expansion: state.defer_expansion,
                });
                state.defer_expansion |= E::should_defer_expansion(state, context, operator)?;
                pending.push(Step::Visit(&children[1], right_mode));
                pending.push(Step::Visit(&children[0], left_mode));
            }
        }
    }
    Ok(results.pop().expect("invariant violated: missing operator chain result"))
}

pub trait IsOperator<Q: ExternalQueries>: IsElement {
    type ItemId: Copy;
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

    fn check_result(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Elaborated>,
        expected: TypeId,
        _elaborating: bool,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        unification::subtype(state, context, branch.result_type, expected)?;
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
        _state: &CheckState,
        _context: &CheckContext<Q>,
        _operator: (FileId, Self::ItemId),
    ) -> QueryResult<bool> {
        Ok(false)
    }

    fn plan_branch(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        _operator: (FileId, Self::ItemId),
        operator_type: TypeId,
    ) -> QueryResult<Option<OperatorBranchPlan>> {
        binary_branch_plan(state, context, operator_type)
    }

    fn build(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Elaborated>,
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
        let expected = toolkit::collect_givens(state, context, expected)?;
        let checked = terms::check_expression(state, context, id, expected)?;
        Ok((Some(checked), checked.type_id))
    }

    fn check_result(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Elaborated>,
        expected: TypeId,
        _elaborating: bool,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let expected = toolkit::collect_givens(state, context, expected)?;
        let (elaborated, inferred) = Self::build(state, context, branch)?;
        let Some(expression) = elaborated else {
            unification::subtype(state, context, inferred, expected)?;
            return Ok((None, inferred));
        };
        let checked = terms::application::subtype_expression(state, context, expression, expected)?;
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

    fn should_defer_expansion(
        state: &CheckState,
        context: &CheckContext<Q>,
        (file_id, item_id): (FileId, Self::ItemId),
    ) -> QueryResult<bool> {
        let Some((target_file_id, target_item_id)) =
            toolkit::resolve_type_operator_target(context, file_id, item_id)?
        else {
            return Ok(false);
        };
        Ok(toolkit::lookup_file_synonym(state, context, target_file_id, target_item_id)?.is_some())
    }

    fn build(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        OperatorBranch { operator: (operator, _), left, right, result_type, .. }: OperatorBranch<
            Self::OperatorId,
            Self::ItemId,
            Self::Elaborated,
        >,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let (file_id, item_id) = operator;
        let (left_argument, left_kind) = left.argument;
        let (right_argument, right_kind) = right.argument;
        let Some((target_file_id, target_item_id)) =
            toolkit::resolve_type_operator_target(context, file_id, item_id)?
        else {
            let unknown = context.unknown("missing operator resolution");
            return Ok((unknown, unknown));
        };

        let operator_kind = toolkit::lookup_file_type(state, context, file_id, item_id)?;

        if let Some((elaborated_type, result_kind)) = synonym::try_check_synonym_application(
            state,
            context,
            (target_file_id, target_item_id),
            operator_kind,
            &[(left_argument, left_kind), (right_argument, right_kind)],
        )? {
            let result_kind = normalise::normalise(state, context, result_kind);
            return Ok((elaborated_type, result_kind));
        }

        let function_type =
            toolkit::intern_type_reference(context, target_file_id, target_item_id)?;

        let function: application::FnTypeKind = (function_type, operator_kind);
        let arguments = [
            application::Argument::Core(left_argument, left_kind),
            application::Argument::Core(right_argument, right_kind),
        ];

        let (elaborated_type, _) = application::infer_application_arguments(
            state,
            context,
            function,
            &arguments,
            application::Options::OPERATOR,
        )?;

        let result_kind = normalise::normalise(state, context, result_type);
        Ok((elaborated_type, result_kind))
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

    fn check_result(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        branch: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Elaborated>,
        expected: TypeId,
        elaborating: bool,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        binder::subtype_for_mode(state, context, branch.result_type, expected, elaborating)?;
        Self::build(state, context, branch)
    }

    fn plan_branch(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        operator: (FileId, Self::ItemId),
        operator_type: TypeId,
    ) -> QueryResult<Option<OperatorBranchPlan>> {
        let Some(resolution) =
            toolkit::resolve_term_operator_target(context, operator.0, operator.1)?
        else {
            return Ok(None);
        };
        let Some(expected) =
            binder::check_constructor_arity(state, context, resolution.0, resolution.1, 2)?
        else {
            return binary_branch_plan(state, context, operator_type);
        };

        match expected {
            2 => binary_branch_plan(state, context, operator_type),
            0 => {
                let instantiated =
                    toolkit::instantiate_unifications(state, context, operator_type)?;
                let result = toolkit::without_constraints(state, context, instantiated)?;
                let left = UnanchoredApplication {
                    implicit: Vec::new(),
                    argument: state.fresh_unification(context.queries, context.prim.t),
                    result,
                };
                let right = UnanchoredApplication {
                    implicit: Vec::new(),
                    argument: state.fresh_unification(context.queries, context.prim.t),
                    result,
                };
                Ok(Some(OperatorBranchPlan {
                    left,
                    right,
                    result_type: result,
                    arity_matches: false,
                }))
            }
            1 => {
                let Some(left) = check_unanchored_application(state, context, operator_type)?
                else {
                    return Ok(None);
                };
                let right = UnanchoredApplication {
                    implicit: Vec::new(),
                    argument: state.fresh_unification(context.queries, context.prim.t),
                    result: left.result,
                };
                let result_type = left.result;
                Ok(Some(OperatorBranchPlan { left, right, result_type, arity_matches: false }))
            }
            expected => {
                let Some(left) = check_unanchored_application(state, context, operator_type)?
                else {
                    return Ok(None);
                };
                let Some(right) = check_unanchored_application(state, context, left.result)? else {
                    return Ok(None);
                };
                let result_type = binder::peel_remaining_constructor_arguments(
                    state,
                    context,
                    right.result,
                    2,
                    expected,
                )?;
                Ok(Some(OperatorBranchPlan { left, right, result_type, arity_matches: false }))
            }
        }
    }

    fn build(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        OperatorBranch {
            operator_id,
            operator: (operator, _),
            left,
            right,
            result_type,
        }: OperatorBranch<Self::OperatorId, Self::ItemId, Self::Elaborated>,
    ) -> QueryResult<(Self::Elaborated, TypeId)> {
        let (file_id, item_id) = operator;
        let (Some(left), _) = left.argument else {
            return Ok((None, result_type));
        };
        let (Some(right_argument), _) = right.argument else {
            return Ok((None, result_type));
        };
        let Some(resolution) = toolkit::resolve_term_operator_target(context, file_id, item_id)?
        else {
            return Ok((None, result_type));
        };

        let arguments = [left.binder, right_argument.binder];
        let kind = tree::BinderKind::Constructor { resolution, arguments: Arc::from(arguments) };
        let binder = state.allocate_operator_binder(operator_id, result_type, kind);
        let elaborated = binder::ElaboratedBinder { type_id: result_type, binder };
        Ok((Some(elaborated), result_type))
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
