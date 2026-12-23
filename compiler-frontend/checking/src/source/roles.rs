//! Implements role checking for source type declarations.

use std::iter;
use std::sync::Arc;

use building_types::QueryResult;
use indexing::{TermItemId, TypeItemId};

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::{
    ApplicationArgument, ForallBinder, Role, Type, TypeId, normalise, signature, toolkit,
};
use crate::error::{ErrorCrumb, TypeErrorKind};
use crate::source::synonym;
use crate::source::type_items::PendingType;
use crate::state::CheckState;

pub(super) fn infer_data_roles<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    parameters: &[ForallBinder],
    constructors: &[(TermItemId, Vec<PendingType>)],
    roles: &[Role],
) -> QueryResult<Vec<Role>>
where
    Q: ExternalQueries,
{
    let mut inference = RoleInference { state, context, parameters, roles: roles.to_vec() };

    for (_, arguments) in constructors {
        for &PendingType { type_id, .. } in arguments {
            infer_roles(&mut inference, type_id, Role::Representational)?;
        }
    }

    Ok(inference.roles)
}

pub fn count_kind_arguments<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    kind: TypeId,
) -> QueryResult<usize>
where
    Q: ExternalQueries,
{
    let signature = signature::decompose_signature(
        state,
        context,
        kind,
        signature::DecomposeSignatureMode::Full,
    )?;
    Ok(signature.arguments().count())
}

pub fn declared_roles(
    parameter_count: usize,
    declared: &[lowering::Role],
    undeclared: Role,
) -> Arc<[Role]> {
    let roles = (0..parameter_count).map(|index| {
        let declared = declared.get(index).and_then(lower_role);
        declared.unwrap_or(undeclared)
    });

    roles.collect()
}

pub fn check_declared_roles(
    state: &mut CheckState,
    item_id: TypeItemId,
    inferred: &[Role],
    declared: &[lowering::Role],
) {
    for (index, (&inferred, declared)) in iter::zip(inferred, declared).enumerate() {
        let Some(declared) = lower_role(declared) else {
            continue;
        };

        if declared < inferred {
            state.with_error_crumb(ErrorCrumb::TypeDeclaration(item_id), |state| {
                state.insert_error(TypeErrorKind::InvalidRoleDeclaration {
                    index,
                    declared,
                    inferred,
                });
            });
        }
    }
}

fn lower_role(role: &lowering::Role) -> Option<Role> {
    match role {
        lowering::Role::Nominal => Some(Role::Nominal),
        lowering::Role::Representational => Some(Role::Representational),
        lowering::Role::Phantom => Some(Role::Phantom),
        lowering::Role::Unknown => None,
    }
}

struct RoleInference<'a, 'q, Q>
where
    Q: ExternalQueries,
{
    state: &'a mut CheckState,
    context: &'a CheckContext<'q, Q>,
    parameters: &'a [ForallBinder],
    roles: Vec<Role>,
}

fn infer_roles<Q>(
    inference: &mut RoleInference<Q>,
    type_id: TypeId,
    position: Role,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    if position == Role::Phantom {
        return Ok(());
    }

    let kind_position = if position == Role::Nominal { Role::Nominal } else { Role::Phantom };
    let type_id = normalise::expand(inference.state, inference.context, type_id)?;

    match *inference.context.lookup_type(type_id) {
        Type::Rigid(name, _, _) => {
            let index = inference.parameters.iter().position(|parameter| parameter.name == name);

            if let Some(index) = index {
                inference.roles[index] = inference.roles[index].max(position);
            }
        }

        Type::Application(_, _) | Type::KindApplication(_, _) => {
            infer_application_roles(inference, type_id, position)?;
        }

        Type::Constrained(constraint, inner) => {
            infer_roles(inference, constraint, Role::Nominal)?;
            infer_roles(inference, inner, position)?;
        }

        Type::ConstraintOrigin(constraint, _) => {
            infer_roles(inference, constraint, position)?;
        }

        Type::Forall(binder_id, inner) => {
            let binder = inference.context.lookup_forall_binder(binder_id);

            infer_roles(inference, binder.kind, kind_position)?;
            infer_roles(inference, inner, position)?;
        }

        Type::Function(argument, result) => {
            infer_roles(inference, argument, position)?;
            infer_roles(inference, result, position)?;
        }

        Type::Kinded(inner, kind) => {
            infer_roles(inference, inner, position)?;
            infer_roles(inference, kind, kind_position)?;
        }

        Type::Row(row_id) => {
            let row = inference.context.lookup_row_type(row_id);

            for field in row.fields.iter() {
                infer_roles(inference, field.id, position)?;
            }

            if let Some(tail) = row.tail {
                infer_roles(inference, tail, position)?;
            }
        }

        Type::Services(set_id) => {
            let set = inference.context.lookup_service_set(set_id);

            for member in set.members.iter() {
                infer_roles(inference, member.service, position)?;
            }

            if let Some(tail) = set.tail {
                infer_roles(inference, tail, position)?;
            }
        }

        Type::Constructor(_, _)
        | Type::Synonym(_, _)
        | Type::Integer(_)
        | Type::String(_, _)
        | Type::Unification(_)
        | Type::Free(_)
        | Type::Unknown(_) => {}
    }

    Ok(())
}

fn infer_application_roles<Q>(
    inference: &mut RoleInference<Q>,
    type_id: TypeId,
    position: Role,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let (head, arguments) =
        toolkit::extract_all_applications(inference.state, inference.context, type_id)?;

    if let Type::Synonym(file_id, item_id) = *inference.context.lookup_type(head)
        && synonym::is_recursive_synonym(inference.context, file_id, item_id)?
    {
        return Ok(());
    }

    infer_roles(inference, head, position)?;

    let roles = if let Type::Constructor(file_id, item_id) = *inference.context.lookup_type(head) {
        toolkit::lookup_file_roles(inference.state, inference.context, file_id, item_id)?
    } else {
        None
    };

    let undeclared_role = if roles.is_some() { Role::Phantom } else { Role::Nominal };

    let roles = roles.unwrap_or_default();
    let mut roles = roles.iter().copied();

    for argument in arguments {
        let (argument, role) = match argument {
            ApplicationArgument::Kind(argument) => (argument, Role::Phantom),
            ApplicationArgument::Type(argument) => {
                (argument, roles.next().unwrap_or(undeclared_role))
            }
        };

        let position = if position == Role::Nominal { Role::Nominal } else { role };
        infer_roles(inference, argument, position)?;
    }

    Ok(())
}
