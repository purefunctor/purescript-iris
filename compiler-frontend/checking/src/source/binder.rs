//! Implements syntax-driven checking rules for binders.

use std::sync::Arc;

use building_types::QueryResult;
use itertools::{EitherOrBoth, Itertools};
use smallvec::SmallVec;
use smol_str::SmolStr;

use crate::context::CheckContext;
use crate::core::substitute::SubstituteName;
use crate::core::{RowField, RowType, Type, TypeId, normalise, toolkit, unification};
use crate::error::{ErrorCrumb, UnificationErrorKind};
use crate::source::terms::{ElaboratedExpression, application};
use crate::source::{operator, types};
use crate::state::{CheckState, SkolemOwner};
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

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum PatternRequirement {
    Unrestricted,
    SpecificType,
    NamedSpecificType,
    PolymorphicType { constrained: bool },
}

fn pattern_requirement<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
) -> QueryResult<PatternRequirement>
where
    Q: ExternalQueries,
{
    let Some(kind) = context.lowered.tree.get_binder_kind(binder_id) else {
        return Ok(PatternRequirement::Unrestricted);
    };

    match kind {
        lowering::BinderKind::Variable { .. } | lowering::BinderKind::Wildcard => {
            Ok(PatternRequirement::Unrestricted)
        }
        lowering::BinderKind::Named { binder, .. } => {
            let Some(binder_id) = *binder else {
                return Ok(PatternRequirement::Unrestricted);
            };

            match pattern_requirement(state, context, binder_id)? {
                PatternRequirement::SpecificType => Ok(PatternRequirement::NamedSpecificType),
                requirement => Ok(requirement),
            }
        }
        lowering::BinderKind::Parenthesized { parenthesized: binder } => {
            let Some(binder_id) = *binder else {
                return Ok(PatternRequirement::Unrestricted);
            };

            pattern_requirement(state, context, binder_id)
        }
        lowering::BinderKind::Typed { binder: Some(_), type_: Some(type_id) } => {
            let annotation = state
                .with_error_crumb(ErrorCrumb::CheckingBinder(binder_id), |state| {
                    infer_annotation(state, context, *type_id)
                })?;
            let annotation = normalise::expand(state, context, annotation)?;

            if let Type::Forall(_, _) = context.lookup_type(annotation) {
                let constrained = has_leading_constraint(state, context, annotation)?;

                Ok(PatternRequirement::PolymorphicType { constrained })
            } else {
                Ok(PatternRequirement::SpecificType)
            }
        }
        lowering::BinderKind::Typed { .. } => Ok(PatternRequirement::Unrestricted),
        _ => Ok(PatternRequirement::SpecificType),
    }
}

pub fn requires_instantiation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    binder_id: lowering::BinderId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let requirement = pattern_requirement(state, context, binder_id)?;

    Ok(matches!(
        requirement,
        PatternRequirement::SpecificType | PatternRequirement::NamedSpecificType
    ))
}

fn infer_annotation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    type_id: lowering::TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    if let Some(&annotation) = state.checked.node_types.types.get(type_id) {
        return Ok(annotation);
    }

    let (annotation, _) = types::infer_kind(state, context, type_id)?;

    Ok(annotation)
}

fn has_leading_constraint<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    type_id: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let mut current = normalise::expand(state, context, type_id)?;

    while let Type::Forall(_, inner) = *context.lookup_type(current) {
        current = normalise::expand(state, context, inner)?;
    }

    Ok(matches!(context.lookup_type(current), Type::Constrained(_, _)))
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
/// syntactic arguments demands it.
pub fn instantiate_pattern_column_types<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    types: &mut [TypeId],
    binders: impl IntoIterator<Item = (usize, lowering::BinderId)>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    for (position, binder_id) in binders {
        if let Some(column_type) = types.get_mut(position)
            && requires_instantiation(state, context, binder_id)?
        {
            *column_type = toolkit::instantiate_unifications(state, context, *column_type)?;
        }
    }

    Ok(())
}

/// For example:
///
/// ```purescript
/// box :: forall a. Box a
/// box = ...
///
/// case box of
///   Box a -> a
/// ```
pub fn instantiate_scrutinee<Q, I>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scrutinee: ElaboratedExpression,
    binders: I,
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
    I: IntoIterator<Item = lowering::BinderId>,
{
    let scrutinee = application::collect_expression_wanteds(state, context, scrutinee)?;
    let mut omits_constraints = false;

    for binder_id in binders {
        match pattern_requirement(state, context, binder_id)? {
            PatternRequirement::Unrestricted => {}
            PatternRequirement::SpecificType | PatternRequirement::NamedSpecificType => {
                return application::instantiate_expression(state, context, scrutinee);
            }
            PatternRequirement::PolymorphicType { constrained } => {
                omits_constraints |= !constrained;
            }
        }
    }

    if omits_constraints && has_leading_constraint(state, context, scrutinee.type_id)? {
        application::instantiate_expression(state, context, scrutinee)
    } else {
        Ok(scrutinee)
    }
}

pub fn instantiate_guard<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    guard: ElaboratedExpression,
    binder_id: lowering::BinderId,
) -> QueryResult<ElaboratedExpression>
where
    Q: ExternalQueries,
{
    let requirement = pattern_requirement(state, context, binder_id)?;

    if requirement != PatternRequirement::NamedSpecificType {
        return instantiate_scrutinee(state, context, guard, [binder_id]);
    }

    let guard = application::collect_expression_wanteds(state, context, guard)?;

    if has_leading_constraint(state, context, guard.type_id)? {
        application::instantiate_expression(state, context, guard)
    } else {
        Ok(guard)
    }
}

pub fn own_instantiated_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    value_type: TypeId,
    pattern_type: TypeId,
    binder: tree::BinderId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    if value_type == pattern_type {
        return Ok(());
    }

    let value_type = normalise::expand(state, context, value_type)?;
    if let Type::Forall(_, _) = context.lookup_type(value_type) {
        state.own_matched_binder(binder);
    }

    Ok(())
}

pub fn share_column_skolems<I>(state: &mut CheckState, binders: I)
where
    I: IntoIterator<Item = tree::BinderId>,
{
    if state.owned_skolems.is_empty() {
        return;
    }

    let owners = binders.into_iter().collect_vec();
    let mut pending = owners.clone();
    let mut skolems = Vec::new();

    while let Some(binder_id) = pending.pop() {
        if let Some(owned) = state.owned_skolems.get(&SkolemOwner::Binder(binder_id)) {
            skolems.extend_from_slice(&owned.introduced);
        }

        match &state.checked.tree[binder_id].kind {
            tree::BinderKind::Typed { binder, .. } | tree::BinderKind::Named { binder, .. } => {
                pending.push(*binder);
            }
            tree::BinderKind::Array { elements: children }
            | tree::BinderKind::Constructor { arguments: children, .. } => {
                pending.extend_from_slice(children);
            }
            tree::BinderKind::Record { fields } => {
                let binders = fields.iter().filter_map(|field| match field {
                    tree::RecordBinderField::Field { binder, .. } => Some(*binder),
                    tree::RecordBinderField::Pun { .. } => None,
                });
                pending.extend(binders);
            }
            _ => {}
        }
    }

    if skolems.is_empty() {
        return;
    }

    for binder_id in owners {
        let owner = SkolemOwner::Binder(binder_id);
        state.owned_skolems.entry(owner).or_default().introduced.extend(&skolems);
    }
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
    state.with_introduced_skolems(
        |state| elaborate_binder(state, context, binder_id, mode),
        |elaborated| [SkolemOwner::Binder(elaborated.binder)],
    )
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

            let type_id = infer_annotation(state, context, *type_id)?;
            let binder = match mode {
                BinderMode::Check { elaborating: false, .. } => {
                    check_argument_binder(state, context, *nested_binder, type_id)?
                }
                _ => check_binder(state, context, *nested_binder, type_id)?,
            };

            if let BinderMode::Check { expected_type, .. } = mode {
                check_annotation(state, context, expected_type, type_id)?;
            }

            let binder_kind =
                tree::BinderKind::Typed { binder: binder.binder, annotation: type_id };
            (type_id, binder_kind)
        }

        lowering::BinderKind::OperatorChain { .. } => {
            let (elaborated, inferred_type) = match mode {
                BinderMode::Infer => operator::infer_operator_chain(state, context, binder_id)?,
                BinderMode::Check { expected_type, .. } => {
                    operator::check_operator_chain(state, context, binder_id, expected_type)?
                }
            };

            let Some(elaborated) = elaborated else {
                return Ok(allocate_checked_binder(
                    state,
                    binder_id,
                    inferred_type,
                    tree::BinderKind::Error,
                ));
            };
            state.checked.node_types.binders.insert(binder_id, inferred_type);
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

            let mut constructor_t = toolkit::lookup_file_term(state, context, *file_id, *term_id)?;
            let mut argument_types = SmallVec::<[_; 4]>::new();

            let inferred_type = if arguments.is_empty() {
                constructor_t = toolkit::instantiate_unifications(state, context, constructor_t)?;
                toolkit::without_constraints(state, context, constructor_t)?
            } else {
                for _ in arguments.iter() {
                    let callable =
                        application::resolve_callable(state, context, constructor_t, |_, _| {})?;
                    let (argument_type, result) = if let Some((argument, result)) = callable {
                        (Some(argument), result)
                    } else {
                        (None, unknown("invalid function application"))
                    };
                    constructor_t = result;
                    argument_types.push(argument_type);
                }
                constructor_t
            };

            let binder_type = if let BinderMode::Check { expected_type, elaborating } = mode {
                subtype_for_mode(state, context, inferred_type, expected_type, elaborating)?;
                expected_type
            } else {
                inferred_type
            };

            let mut checked_arguments = SmallVec::<[_; 4]>::new();
            for (&argument, &argument_type) in arguments.iter().zip(&argument_types) {
                let checked_argument = if let Some(argument_type) = argument_type {
                    check_binder(state, context, argument, argument_type)?
                } else {
                    let unknown = unknown("invalid function application");
                    allocate_checked_binder(state, argument, unknown, tree::BinderKind::Error)
                };
                checked_arguments.push(checked_argument.binder);
            }

            let binder_kind = tree::BinderKind::Constructor {
                resolution: (*file_id, *term_id),
                arguments: Arc::from(checked_arguments.as_slice()),
            };
            (binder_type, binder_kind)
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

            let (binder_type, binder) = match mode {
                BinderMode::Infer => {
                    let ElaboratedBinder { type_id, binder } =
                        infer_binder(state, context, *binder)?;

                    (type_id, binder)
                }
                BinderMode::Check { expected_type, elaborating } => {
                    let requirement = pattern_requirement(state, context, *binder)?;
                    let pattern_type = if requirement == PatternRequirement::SpecificType {
                        toolkit::instantiate_unifications(state, context, expected_type)?
                    } else {
                        expected_type
                    };

                    let ElaboratedBinder { type_id, binder } = if elaborating {
                        check_binder(state, context, *binder, pattern_type)?
                    } else {
                        check_argument_binder(state, context, *binder, pattern_type)?
                    };

                    own_instantiated_binder(state, context, expected_type, pattern_type, binder)?;

                    if pattern_type == expected_type {
                        (type_id, binder)
                    } else {
                        (expected_type, binder)
                    }
                }
            };

            let binder_kind = tree::BinderKind::Named { name: SmolStr::clone(name), binder };
            (binder_type, binder_kind)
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
                let binder = check_argument_binder(state, context, *binder, element_type)?;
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
    let binder = match kind {
        tree::BinderKind::Error => state.allocate_error_binder(source, type_id),
        kind => state.allocate_binder(source, type_id, kind),
    };
    ElaboratedBinder { type_id, binder }
}

fn subtype_for_mode<Q>(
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

fn check_annotation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    value_type: TypeId,
    annotation: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let value_expanded = normalise::expand(state, context, value_type)?;
    let mut annotation_expanded = normalise::expand(state, context, annotation)?;

    let quantified = matches!(
        (context.lookup_type(value_expanded), context.lookup_type(annotation_expanded)),
        (Type::Forall(_, _), Type::Forall(_, _))
    );

    if !quantified {
        return unification::unify(state, context, value_type, annotation);
    }

    while let Type::Forall(forall_binder_id, inner) = *context.lookup_type(annotation_expanded) {
        let forall_binder = context.lookup_forall_binder(forall_binder_id);
        let text = toolkit::lookup_name(state, context, forall_binder.name)?;
        let skolem = state.fresh_introduced_rigid(context.queries, &forall_binder, inner, text);

        let inner = SubstituteName::one(state, context, forall_binder.name, skolem, inner)?;
        annotation_expanded = normalise::expand(state, context, inner)?;
    }

    let value_instantiated = toolkit::instantiate_unifications(state, context, value_expanded)?;

    state.with_depth(|state| {
        unification::unify(state, context, value_instantiated, annotation_expanded)
    })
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

pub fn extract_expected_row<'q, Q>(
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
                let field_type = normalise::expand(state, context, expected.id)?;
                let field_type = if let Type::Forall(_, _) = context.lookup_type(field_type) {
                    let unification = state.fresh_unification(context.queries, context.prim.t);
                    unification::unify(state, context, unification, expected.id)?;

                    unification
                } else {
                    expected.id
                };

                let field =
                    check_pattern_item(state, context, label, item, field_type, elaborating)?;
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
