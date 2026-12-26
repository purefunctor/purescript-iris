//! Implements syntax-driven checking rules for binders.

use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use indexing::TermItemId;
use itertools::{EitherOrBoth, Itertools};
use smol_str::SmolStr;

use crate::context::CheckContext;
use crate::core::{RowField, RowType, Type, TypeId, normalise, toolkit, unification};
use crate::error::{ErrorCrumb, TermErrorKind, UnificationErrorKind};
use crate::source::terms::application;
use crate::source::{operator, types};
use crate::state::CheckState;
use crate::{ExternalQueries, tree};

#[derive(Copy, Clone, Debug)]
pub struct ElaboratedBinder {
    pub type_id: TypeId,
    pub binder: tree::BinderId,
}

#[derive(Copy, Clone, Debug)]
enum BinderMode {
    Infer,
    Check { expected_type: TypeId, elaborating: bool },
}

pub fn infer_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
) -> QueryResult<ElaboratedBinder>
where
    Q: ExternalQueries,
{
    state.with_error_crumb(ErrorCrumb::InferringBinder(binder_id), |state| {
        binder_core(state, context, binder_id, BinderMode::Infer)
    })
}

pub fn check_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
    expected_type: TypeId,
) -> QueryResult<ElaboratedBinder>
where
    Q: ExternalQueries,
{
    state.with_error_crumb(ErrorCrumb::CheckingBinder(binder_id), |state| {
        binder_core(
            state,
            context,
            binder_id,
            BinderMode::Check { expected_type, elaborating: true },
        )
    })
}

pub fn check_argument_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
    expected_type: TypeId,
) -> QueryResult<ElaboratedBinder>
where
    Q: ExternalQueries,
{
    state.with_error_crumb(ErrorCrumb::CheckingBinder(binder_id), |state| {
        binder_core(
            state,
            context,
            binder_id,
            BinderMode::Check { expected_type, elaborating: false },
        )
    })
}

pub fn requires_instantiation<Q>(context: &CheckContext<Q>, binder_id: lowering::BinderId) -> bool
where
    Q: ExternalQueries,
{
    let Some(kind) = context.lowered.tree.get_binder_kind(binder_id) else {
        return false;
    };
    match kind {
        lowering::BinderKind::Variable { .. } | lowering::BinderKind::Wildcard => false,
        lowering::BinderKind::Named { binder, .. } => {
            binder.is_some_and(|id| requires_instantiation(context, id))
        }
        lowering::BinderKind::Parenthesized { parenthesized } => {
            parenthesized.is_some_and(|id| requires_instantiation(context, id))
        }
        lowering::BinderKind::Typed { binder, type_ } => {
            type_.is_some_and(|id| type_annotation_requires_instantiation(context, id))
                || binder.is_some_and(|id| requires_instantiation(context, id))
        }
        _ => true,
    }
}

fn type_annotation_requires_instantiation<Q>(
    context: &CheckContext<Q>,
    type_id: lowering::TypeId,
) -> bool
where
    Q: ExternalQueries,
{
    let Some(kind) = context.lowered.tree.get_type_kind(type_id) else {
        return false;
    };
    match kind {
        lowering::TypeKind::Forall { .. } => false,
        lowering::TypeKind::Kinded { type_, .. } => {
            type_.is_some_and(|id| type_annotation_requires_instantiation(context, id))
        }
        lowering::TypeKind::Parenthesized { parenthesized } => {
            parenthesized.is_some_and(|id| type_annotation_requires_instantiation(context, id))
        }
        _ => true,
    }
}

/// Instantiates pattern types for binders that require instantiation.
///
/// For equations, the `types` are usually the types of the arguments while
/// the `binders` are the syntactic arguments themselves. For example:
///
/// ```purescript
/// unbox :: (forall a. Box a) -> forall a. a
/// unbox (Box a) = a
/// ```
///
/// The argument `forall a. Box a` will be instantiated if at least one of its
/// syntactic arguments demands it. For case expressions, the `types` are the
/// types of the scrutinees. For example:
///
/// ```purescript
/// box :: forall a. Box a
/// box = ...
///
/// case box of
///   Box a -> a
/// ```
pub fn instantiate_pattern_column_types<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    types: &mut [TypeId],
    binders: impl IntoIterator<Item = (usize, lowering::BinderId)>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let columns = binders.into_iter().filter_map(|(position, binder_id)| {
        requires_instantiation(context, binder_id).then_some(position)
    });

    for column in columns {
        if let Some(column_type) = types.get_mut(column) {
            *column_type = toolkit::instantiate_unifications(state, context, *column_type)?;
        }
    }

    Ok(())
}

fn binder_core<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
    mode: BinderMode,
) -> QueryResult<ElaboratedBinder>
where
    Q: ExternalQueries,
{
    if state.binder_recoveries.is_some() {
        return elaborate_binder(state, context, binder_id, mode);
    }

    state.binder_recoveries = Some(Vec::new());
    let result = elaborate_binder(state, context, binder_id, mode);
    let recoveries = state.binder_recoveries.take().unwrap_or_default();
    let binder = result?;
    for (expected, inferred) in recoveries.into_iter().rev() {
        let head = normalise::normalise(state, context, expected);
        if matches!(context.lookup_type(head), Type::Unification(_)) {
            unification::unify(state, context, head, inferred)?;
        }
    }
    Ok(binder)
}

pub(super) fn defer_constructor_recovery(
    state: &mut CheckState,
    expected: TypeId,
    inferred: TypeId,
) {
    state
        .binder_recoveries
        .as_mut()
        .expect("invariant violated: constructor recovery outside a binder")
        .push((expected, inferred));
}

fn elaborate_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
    mode: BinderMode,
) -> QueryResult<ElaboratedBinder>
where
    Q: ExternalQueries,
{
    let unknown = |message| context.unknown(message);

    let Some(kind) = context.lowered.tree.get_binder_kind(binder_id) else {
        return Ok(allocate_checked_binder(
            state,
            binder_id,
            unknown("missing binder"),
            tree::BinderKind::Error,
        ));
    };

    let (binder_type, binder_kind) = match kind {
        lowering::BinderKind::Typed { binder, type_ } => {
            let Some(nested_binder) = binder else {
                return Ok(allocate_checked_binder(
                    state,
                    binder_id,
                    unknown("missing typed binder"),
                    tree::BinderKind::Error,
                ));
            };
            let Some(type_id) = type_ else {
                return Ok(allocate_checked_binder(
                    state,
                    binder_id,
                    unknown("missing binder type annotation"),
                    tree::BinderKind::Error,
                ));
            };

            let (type_id, _) = types::infer_kind(state, context, *type_id)?;
            let binder = match mode {
                BinderMode::Check { elaborating: false, .. } => {
                    check_argument_binder(state, context, *nested_binder, type_id)?
                }
                _ => check_binder(state, context, *nested_binder, type_id)?,
            };

            if let BinderMode::Check { expected_type, elaborating } = mode {
                subtype_for_mode(state, context, type_id, expected_type, elaborating)?;
            }

            let binder_kind =
                tree::BinderKind::Typed { binder: binder.binder, annotation: type_id };
            (type_id, binder_kind)
        }

        lowering::BinderKind::OperatorChain { .. } => {
            let (elaborated, binder_type) = match mode {
                BinderMode::Infer => operator::infer_operator_chain(state, context, binder_id)?,
                BinderMode::Check { expected_type, elaborating } => {
                    operator::check_binder_operator_chain(
                        state,
                        context,
                        binder_id,
                        expected_type,
                        elaborating,
                    )?
                }
            };

            let Some(elaborated) = elaborated else {
                return Ok(allocate_checked_binder(
                    state,
                    binder_id,
                    binder_type,
                    tree::BinderKind::Error,
                ));
            };
            state.checked.node_types.binders.insert(binder_id, binder_type);
            return Ok(elaborated);
        }

        lowering::BinderKind::Integer { value } => {
            let inferred_type = context.prim.int;

            if let BinderMode::Check { expected_type, .. } = mode {
                unification::unify(state, context, inferred_type, expected_type)?;
            }

            let binder_kind =
                value.map_or(tree::BinderKind::Error, |value| tree::BinderKind::Integer { value });
            (inferred_type, binder_kind)
        }

        lowering::BinderKind::Number { negative, value } => {
            let inferred_type = context.prim.number;

            if let BinderMode::Check { expected_type, .. } = mode {
                unification::unify(state, context, inferred_type, expected_type)?;
            }

            let binder_kind = value.as_ref().map_or(tree::BinderKind::Error, |value| {
                tree::BinderKind::Number { negative: *negative, value: SmolStr::clone(value) }
            });
            (inferred_type, binder_kind)
        }

        lowering::BinderKind::Constructor { resolution, arguments } => {
            let Some((file_id, term_id)) = resolution else {
                return Ok(allocate_checked_binder(
                    state,
                    binder_id,
                    unknown("missing constructor resolution"),
                    tree::BinderKind::Error,
                ));
            };
            check_constructor_binder(state, context, *file_id, *term_id, arguments, mode)?
        }

        lowering::BinderKind::Variable { variable } => {
            let binder_type = match mode {
                BinderMode::Infer => state.fresh_unification(context.queries, context.prim.t),
                BinderMode::Check { expected_type, .. } => expected_type,
            };
            let binder_kind = if variable.is_some() {
                tree::BinderKind::Variable
            } else {
                tree::BinderKind::Error
            };
            (binder_type, binder_kind)
        }

        lowering::BinderKind::Named { named, binder } => {
            let Some(name) = named else {
                return Ok(allocate_checked_binder(
                    state,
                    binder_id,
                    unknown("missing named binder name"),
                    tree::BinderKind::Error,
                ));
            };
            let Some(binder) = binder else {
                return Ok(allocate_checked_binder(
                    state,
                    binder_id,
                    unknown("missing named binder"),
                    tree::BinderKind::Error,
                ));
            };

            let binder = match mode {
                BinderMode::Infer => infer_binder(state, context, *binder)?,
                BinderMode::Check { expected_type, elaborating } => {
                    if elaborating {
                        check_binder(state, context, *binder, expected_type)?
                    } else {
                        check_argument_binder(state, context, *binder, expected_type)?
                    }
                }
            };

            let binder_kind =
                tree::BinderKind::Named { name: SmolStr::clone(name), binder: binder.binder };
            (binder.type_id, binder_kind)
        }

        lowering::BinderKind::Wildcard => {
            let binder_type = match mode {
                BinderMode::Infer => state.fresh_unification(context.queries, context.prim.t),
                BinderMode::Check { expected_type, .. } => expected_type,
            };
            (binder_type, tree::BinderKind::Wildcard)
        }

        lowering::BinderKind::String { value, .. } => {
            let inferred_type = context.prim.string;

            if let BinderMode::Check { expected_type, .. } = mode {
                unification::unify(state, context, inferred_type, expected_type)?;
            }

            let binder_kind = value.as_ref().map_or(tree::BinderKind::Error, |value| {
                tree::BinderKind::String { value: value.clone() }
            });
            (inferred_type, binder_kind)
        }

        lowering::BinderKind::Char { value } => {
            let inferred_type = context.prim.char;

            if let BinderMode::Check { expected_type, .. } = mode {
                unification::unify(state, context, inferred_type, expected_type)?;
            }

            let binder_kind =
                value.map_or(tree::BinderKind::Error, |value| tree::BinderKind::Char { value });
            (inferred_type, binder_kind)
        }

        lowering::BinderKind::Boolean { boolean } => {
            let inferred_type = context.prim.boolean;

            if let BinderMode::Check { expected_type, .. } = mode {
                unification::unify(state, context, inferred_type, expected_type)?;
            }

            (inferred_type, tree::BinderKind::Boolean { value: *boolean })
        }

        lowering::BinderKind::Array { array } => {
            let element_type = state.fresh_unification(context.queries, context.prim.t);
            let mut elements = Vec::new();

            for binder in array.iter() {
                let binder = infer_binder(state, context, *binder)?;
                unification::subtype_with::<unification::NonElaborating, Q>(
                    state,
                    context,
                    binder.type_id,
                    element_type,
                )?;
                elements.push(binder.binder);
            }

            let array_type = context.intern_application(context.prim.array, element_type);

            if let BinderMode::Check { expected_type, elaborating } = mode {
                subtype_for_mode(state, context, array_type, expected_type, elaborating)?;
            }

            (array_type, tree::BinderKind::Array { elements: elements.into() })
        }

        lowering::BinderKind::Record { record } => {
            let (binder_type, fields) = if let BinderMode::Check { expected_type, elaborating } =
                mode
            {
                check_record_binder(state, context, binder_id, record, expected_type, elaborating)?
            } else {
                infer_record_binder(state, context, binder_id, record)?
            };
            let complete = record.iter().all(|item| match item {
                lowering::BinderRecordItem::RecordField { name, value, .. } => {
                    name.is_some() && value.is_some()
                }
                lowering::BinderRecordItem::RecordPun { name, .. } => name.is_some(),
            });
            let binder_kind = if complete {
                tree::BinderKind::Record { fields }
            } else {
                tree::BinderKind::Error
            };
            (binder_type, binder_kind)
        }

        lowering::BinderKind::Parenthesized { parenthesized } => {
            let Some(parenthesized) = parenthesized else {
                return Ok(allocate_checked_binder(
                    state,
                    binder_id,
                    unknown("missing parenthesized binder"),
                    tree::BinderKind::Error,
                ));
            };
            let elaborated = binder_core(state, context, *parenthesized, mode)?;
            state.checked.node_types.binders.insert(binder_id, elaborated.type_id);
            return Ok(elaborated);
        }
    };

    Ok(allocate_checked_binder(state, binder_id, binder_type, binder_kind))
}

fn allocate_checked_binder(
    state: &mut CheckState,
    source: lowering::BinderId,
    type_id: TypeId,
    kind: tree::BinderKind,
) -> ElaboratedBinder {
    state.checked.node_types.binders.insert(source, type_id);
    let binder = state.allocate_binder(source, type_id, kind);
    ElaboratedBinder { type_id, binder }
}

pub(super) fn subtype_for_mode<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
    elaborating: bool,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    if elaborating {
        unification::subtype(state, context, t1, t2)
    } else {
        unification::subtype_with::<unification::NonElaborating, Q>(state, context, t1, t2)
    }
}

fn check_constructor_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    term_id: TermItemId,
    arguments: &[lowering::BinderId],
    mode: BinderMode,
) -> QueryResult<(TypeId, tree::BinderKind)>
where
    Q: ExternalQueries,
{
    let actual_arity = arguments.len();
    let expected_arity = check_constructor_arity(state, context, file_id, term_id, actual_arity)?;
    let arity_matches = expected_arity.is_none_or(|expected| expected == actual_arity);

    let mut constructor_t = toolkit::lookup_file_term(state, context, file_id, term_id)?;
    let mut checked_arguments = Vec::new();
    let checked_count = expected_arity.map_or(actual_arity, |expected| actual_arity.min(expected));

    let mut inferred_type = if checked_count == 0 {
        constructor_t = toolkit::instantiate_unifications(state, context, constructor_t)?;
        toolkit::without_constraints(state, context, constructor_t)?
    } else {
        for &argument in &arguments[..checked_count] {
            let (result, checked_argument) =
                check_constructor_binder_application(state, context, constructor_t, argument)?;
            constructor_t = result;
            checked_arguments.push(checked_argument.binder);
        }
        constructor_t
    };

    if let Some(expected) = expected_arity
        && actual_arity < expected
    {
        inferred_type = peel_remaining_constructor_arguments(
            state,
            context,
            inferred_type,
            actual_arity,
            expected,
        )?;
    }

    for &argument in &arguments[checked_count..] {
        let checked_argument = infer_binder(state, context, argument)?;
        checked_arguments.push(checked_argument.binder);
    }

    let binder_type = if let BinderMode::Check { expected_type, elaborating } = mode {
        if arity_matches {
            subtype_for_mode(state, context, inferred_type, expected_type, elaborating)?;
        } else {
            defer_constructor_recovery(state, expected_type, inferred_type);
        }
        expected_type
    } else {
        inferred_type
    };
    let binder_kind = tree::BinderKind::Constructor {
        resolution: (file_id, term_id),
        arguments: Arc::from(checked_arguments),
    };
    Ok((binder_type, binder_kind))
}

pub(super) fn check_constructor_arity<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    term_id: TermItemId,
    actual: usize,
) -> QueryResult<Option<usize>>
where
    Q: ExternalQueries,
{
    let expected_arity = toolkit::constructor_arity(context, file_id, term_id)?;
    if let Some(expected) = expected_arity
        && expected != actual
    {
        state.insert_error(TermErrorKind::IncorrectConstructorArity {
            constructor_file: file_id,
            constructor_item: term_id,
            expected,
            actual,
        });
    }
    Ok(expected_arity)
}

pub(super) fn peel_remaining_constructor_arguments<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut constructor_t: TypeId,
    actual: usize,
    expected: usize,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    for _ in actual..expected {
        let Some((_, result)) =
            application::resolve_callable(state, context, constructor_t, |_, _| {})?
        else {
            break;
        };
        constructor_t = result;
    }
    Ok(constructor_t)
}

fn check_constructor_binder_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constructor: TypeId,
    binder_id: lowering::BinderId,
) -> QueryResult<(TypeId, ElaboratedBinder)>
where
    Q: ExternalQueries,
{
    if let Some((argument, result)) =
        application::resolve_callable(state, context, constructor, |_, _| {})?
    {
        let binder = check_binder(state, context, binder_id, argument)?;
        Ok((result, binder))
    } else {
        let unknown = context.unknown("invalid function application");
        let binder = allocate_checked_binder(state, binder_id, unknown, tree::BinderKind::Error);
        Ok((unknown, binder))
    }
}

enum PatternItem {
    Field(lowering::RecordFieldId, lowering::BinderId),
    Pun(lowering::RecordPunId),
}

fn collect_pattern_items(record: &[lowering::BinderRecordItem]) -> Vec<(SmolStr, PatternItem)> {
    let mut items = Vec::new();
    for field in record {
        match field {
            lowering::BinderRecordItem::RecordField { id, name, value } => {
                let Some(name) = name else { continue };
                let Some(value) = value else { continue };
                let name = SmolStr::clone(name);
                items.push((name, PatternItem::Field(*id, *value)));
            }
            lowering::BinderRecordItem::RecordPun { id, name } => {
                let Some(name) = name else { continue };
                let name = SmolStr::clone(name);
                items.push((name, PatternItem::Pun(*id)));
            }
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    items
}

fn check_pattern_item<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    label: &SmolStr,
    item: &PatternItem,
    expected_type: TypeId,
    elaborating: bool,
) -> QueryResult<tree::RecordBinderField>
where
    Q: ExternalQueries,
{
    match *item {
        PatternItem::Field(field_id, binder_id) => {
            state.checked.node_types.record_fields.insert(field_id, expected_type);
            let binder = if elaborating {
                check_binder(state, context, binder_id, expected_type)?
            } else {
                check_argument_binder(state, context, binder_id, expected_type)?
            };
            Ok(tree::RecordBinderField::Field {
                label: SmolStr::clone(label),
                binder: binder.binder,
            })
        }
        PatternItem::Pun(pun_id) => {
            state.checked.node_types.puns.insert(pun_id, expected_type);
            Ok(tree::RecordBinderField::Pun { label: SmolStr::clone(label) })
        }
    }
}

fn infer_record_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
    record: &[lowering::BinderRecordItem],
) -> QueryResult<(TypeId, Arc<[tree::RecordBinderField]>)>
where
    Q: ExternalQueries,
{
    let mut fields = Vec::new();
    let mut checked_fields = Vec::new();

    for field in record {
        match field {
            lowering::BinderRecordItem::RecordField { id, name, value } => {
                let Some(label) = name else { continue };
                let Some(binder_id) = value else { continue };
                let binder = infer_binder(state, context, *binder_id)?;
                state.checked.node_types.record_fields.insert(*id, binder.type_id);
                fields.push(RowField { label: SmolStr::clone(label), id: binder.type_id });
                checked_fields.push(tree::RecordBinderField::Field {
                    label: SmolStr::clone(label),
                    binder: binder.binder,
                });
            }
            lowering::BinderRecordItem::RecordPun { id, name } => {
                let Some(label) = name else { continue };
                let field_type = state.fresh_unification(context.queries, context.prim.t);
                state.checked.node_types.puns.insert(*id, field_type);
                fields.push(RowField { label: SmolStr::clone(label), id: field_type });
                checked_fields.push(tree::RecordBinderField::Pun { label: SmolStr::clone(label) });
            }
        }
    }

    let row_tail = state.fresh_unification(context.queries, context.prim.row_type);
    let row_type = context.intern_row(fields, Some(row_tail));
    let record_type = context.intern_application(context.prim.record, row_type);

    state.checked.node_types.binders.insert(binder_id, record_type);
    Ok((record_type, checked_fields.into()))
}

fn extract_expected_row<'q, Q>(
    state: &mut CheckState,
    context: &CheckContext<'q, Q>,
    expected_type: TypeId,
) -> QueryResult<Option<&'q RowType>>
where
    Q: ExternalQueries,
{
    let expected_type = normalise::expand(state, context, expected_type)?;
    let Type::Application(function, argument) = *context.lookup_type(expected_type) else {
        return Ok(None);
    };
    let function = normalise::expand(state, context, function)?;
    if function != context.prim.record {
        return Ok(None);
    }
    let row = normalise::expand(state, context, argument)?;
    let Type::Row(row_id) = *context.lookup_type(row) else {
        return Ok(None);
    };
    Ok(Some(context.lookup_row_type(row_id)))
}

fn check_record_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
    record: &[lowering::BinderRecordItem],
    expected_type: TypeId,
    elaborating: bool,
) -> QueryResult<(TypeId, Arc<[tree::RecordBinderField]>)>
where
    Q: ExternalQueries,
{
    let expected_type = normalise::expand(state, context, expected_type)?;

    let Some(expected_row) = extract_expected_row(state, context, expected_type)? else {
        let (result, fields) = infer_record_binder(state, context, binder_id, record)?;
        unification::unify(state, context, result, expected_type)?;
        return Ok((expected_type, fields));
    };

    let pattern_items = collect_pattern_items(record);

    let mut extra_fields = Vec::new();
    let mut checked_fields = Vec::new();

    let patterns = pattern_items.iter();
    let expected = expected_row.fields.iter();

    for pair in patterns.merge_join_by(expected, |pattern, expected| pattern.0.cmp(&expected.label))
    {
        match pair {
            EitherOrBoth::Both((label, item), expected) => {
                let field =
                    check_pattern_item(state, context, label, item, expected.id, elaborating)?;
                checked_fields.push(field);
            }
            EitherOrBoth::Left((label, item)) => {
                let id = state.fresh_unification(context.queries, context.prim.t);
                let field = check_pattern_item(state, context, label, item, id, elaborating)?;
                checked_fields.push(field);

                let label = SmolStr::clone(label);
                extra_fields.push(RowField { label, id });
            }
            EitherOrBoth::Right(_) => (),
        }
    }

    if !extra_fields.is_empty() {
        if let Some(tail) = expected_row.tail {
            let row_tail = state.fresh_unification(context.queries, context.prim.row_type);

            let row_type = context.intern_row(extra_fields, Some(row_tail));

            unification::unify(state, context, tail, row_type)?;
        } else {
            let labels = extra_fields.into_iter().map(|field| field.label);
            state.insert_error(UnificationErrorKind::AdditionalProperty {
                labels: Arc::from_iter(labels),
            });
        }
    }

    state.checked.node_types.binders.insert(binder_id, expected_type);
    Ok((expected_type, checked_fields.into()))
}
