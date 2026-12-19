use building_types::QueryResult;
use itertools::Itertools;
use sugar::OperatorTree;

use crate::context::CheckContext;
use crate::core::constraint::bundles;
use crate::core::constraint::compiler::iris_effect;
use crate::core::{RowField, Type, TypeId, normalise, toolkit, unification};
use crate::error::ServiceErrorKind;
use crate::state::CheckState;
use crate::{ExternalQueries, OperatorBranchTypes};

use super::{check_kind, infer_kind, instantiate_kind_applications};

pub fn check_services<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    source_type: lowering::TypeId,
) -> QueryResult<(TypeId, TypeId)>
where
    Q: ExternalQueries,
{
    let services_kind = context.iris_effect.services;

    match context.lowered.tree.get_type_kind(source_type) {
        Some(lowering::TypeKind::Parenthesized { parenthesized: Some(parenthesized) }) => {
            return check_kind(state, context, *parenthesized, services_kind);
        }
        Some(lowering::TypeKind::OperatorChain { .. }) => {
            if let Some(Ok(tree)) = context.bracketed.types.get(&source_type)
                && is_union_tree(context, tree)?
            {
                let services = check_union_tree(state, context, tree)?;
                return Ok((services, services_kind));
            }
        }
        _ => (),
    }

    let (t, k) = infer_kind(state, context, source_type)?;
    let (t, k) = instantiate_kind_applications(state, context, t, k, services_kind)?;

    if k == context.prim.t {
        let services = intern_singleton(state, context, t)?;
        return Ok((services, services_kind));
    }

    if unification::subtype(state, context, k, services_kind)? {
        Ok((t, services_kind))
    } else {
        Ok((context.unknown("invalid service"), services_kind))
    }
}

fn is_union_tree<Q>(
    context: &CheckContext<Q>,
    tree: &OperatorTree<lowering::TypeId>,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let OperatorTree::Branch(operator_id, children) = tree else {
        return Ok(true);
    };

    let Some((file_id, item_id)) = context.lowered.tree.get_type_operator(*operator_id) else {
        return Ok(false);
    };

    let Some((file_id, item_id)) =
        toolkit::resolve_type_operator_target(context, file_id, item_id)?
    else {
        return Ok(false);
    };

    if toolkit::intern_type_reference(context, file_id, item_id)? != context.iris_effect.bundle {
        return Ok(false);
    }

    let [left, right] = &**children;
    Ok(is_union_tree(context, left)? && is_union_tree(context, right)?)
}

fn check_union_tree<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    tree: &OperatorTree<lowering::TypeId>,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let services_kind = context.iris_effect.services;

    match tree {
        OperatorTree::Leaf(Some(source_type)) => {
            let (services, _) = check_kind(state, context, *source_type, services_kind)?;
            Ok(services)
        }
        OperatorTree::Leaf(None) => Ok(context.unknown("missing operator leaf")),
        OperatorTree::Branch(operator_id, children) => {
            let [left, right] = &**children;
            let left = check_union_tree(state, context, left)?;
            let right = check_union_tree(state, context, right)?;

            let branch_types = OperatorBranchTypes {
                left: services_kind,
                right: services_kind,
                result: services_kind,
            };
            state.checked.node_types.type_operators.insert(*operator_id, branch_types);

            union_services(state, context, left, right)
        }
    }
}

fn intern_singleton<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    service: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let expanded = normalise::expand(state, context, service)?;
    if let Some([left, right]) = bundles::bundle_members(context, expanded) {
        let left = intern_singleton(state, context, left)?;
        let right = intern_singleton(state, context, right)?;
        return union_services(state, context, left, right);
    }
    let mut head = expanded;
    loop {
        match *context.lookup_type(head) {
            Type::Application(function, _)
            | Type::KindApplication(function, _)
            | Type::Kinded(function, _) => head = function,
            Type::Unknown(_) => return Ok(head),
            Type::Constructor(file_id, type_id) if head != context.prim.record => {
                let label = iris_effect::constructor_key(context, file_id, type_id)?;
                let field = RowField { label: label.into(), id: service };
                return Ok(context.intern_services([field], None));
            }
            _ => {
                state.insert_error(ServiceErrorKind::UnnamedService { service });
                return Ok(context.unknown("unnamed service"));
            }
        }
    }
}

enum ServicesParts {
    Known(Vec<RowField>, Option<TypeId>),
    Unknown(TypeId),
}

fn services_parts<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    services: TypeId,
) -> QueryResult<ServicesParts>
where
    Q: ExternalQueries,
{
    let expanded = normalise::expand(state, context, services)?;
    Ok(match *context.lookup_type(expanded) {
        Type::Services(row_id) => {
            let row = context.lookup_row_type(row_id);
            ServicesParts::Known(row.fields.to_vec(), row.tail)
        }
        Type::Unknown(_) => ServicesParts::Unknown(expanded),
        _ => ServicesParts::Known(Vec::new(), Some(services)),
    })
}

fn union_services<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    left: TypeId,
    right: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let left_parts = services_parts(state, context, left)?;
    let right_parts = services_parts(state, context, right)?;

    let (left_fields, left_tail, right_fields, right_tail) = match (left_parts, right_parts) {
        (ServicesParts::Unknown(unknown), _) | (_, ServicesParts::Unknown(unknown)) => {
            return Ok(unknown);
        }
        (
            ServicesParts::Known(left_fields, left_tail),
            ServicesParts::Known(right_fields, right_tail),
        ) => (left_fields, left_tail, right_fields, right_tail),
    };

    let tail = match (left_tail, right_tail) {
        (Some(left_tail), Some(right_tail)) if left_tail != right_tail => {
            state.insert_error(ServiceErrorKind::OpenServicesUnion { left, right });
            return Ok(context.unknown("open services union"));
        }
        (left_tail, right_tail) => left_tail.or(right_tail),
    };

    let fields = left_fields.into_iter().chain(right_fields);
    let fields = fields.sorted_by(|left, right| left.label.cmp(&right.label));

    let mut merged: Vec<RowField> = Vec::new();
    for field in fields {
        if let Some(previous) = merged.last()
            && previous.label == field.label
        {
            unification::unify(state, context, previous.id, field.id)?;
            continue;
        }
        merged.push(field);
    }

    Ok(context.intern_services(merged, tail))
}
