//! Implements role checking for source type declarations.

use std::iter;
use std::sync::Arc;

use building_types::QueryResult;
use indexing::{TermItemId, TypeItemId};

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::{
    ApplicationArgument, ForallBinder, Name, Role, Type, TypeId, normalise, signature, toolkit,
};
use crate::error::{ErrorCrumb, TypeErrorKind};
use crate::source::synonym;
use crate::source::type_items::PendingType;
use crate::state::CheckState;

pub(super) struct DataRoles {
    pub(super) kind_roles: Vec<Role>,
    pub(super) roles: Vec<Role>,
}

pub(super) fn infer_data_roles<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    kind_variables: &[Name],
    parameters: &[ForallBinder],
    constructors: &[(TermItemId, Vec<PendingType>)],
    roles: DataRoles,
) -> QueryResult<DataRoles>
where
    Q: ExternalQueries,
{
    let mut inference = RoleInference { state, context, kind_variables, parameters, roles };

    for (_, arguments) in constructors {
        for &PendingType { type_id, .. } in arguments {
            infer_roles(&mut inference, type_id, Role::Representational)?;
        }
    }

    Ok(inference.roles)
}

pub fn kind_variables<Q>(
    context: &CheckContext<Q>,
    signature: &signature::DecomposedSignature,
) -> Vec<Name>
where
    Q: ExternalQueries,
{
    let names = signature.abstractions.iter().filter_map(|abstraction| {
        let signature::DecomposedAbstraction::Type { binder } = *abstraction else {
            return None;
        };

        let ForallBinder { name, .. } = context.lookup_forall_binder(binder);
        Some(name)
    });

    names.collect()
}

pub fn declared_kind_roles<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature: &signature::DecomposedSignature,
    roles: &[Role],
) -> QueryResult<Vec<Role>>
where
    Q: ExternalQueries,
{
    let kind_variables = kind_variables(context, signature);
    let mut kind_roles = vec![Role::Phantom; kind_variables.len()];

    for (name, kind_role) in iter::zip(kind_variables, &mut kind_roles) {
        if toolkit::contains_rigid(state, context, signature.result, name)? {
            *kind_role = Role::Nominal;
            continue;
        }

        for (argument, &role) in iter::zip(signature.arguments(), roles) {
            if role != Role::Phantom && toolkit::contains_rigid(state, context, argument, name)? {
                *kind_role = Role::Nominal;
                break;
            }
        }
    }

    Ok(kind_roles)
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
    kind_variables: &'a [Name],
    parameters: &'a [ForallBinder],
    roles: DataRoles,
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
            let DataRoles { kind_roles, roles } = &mut inference.roles;

            let parameters = inference.parameters.iter().map(|parameter| parameter.name);
            let parameters = iter::zip(parameters, roles);

            let kind_variables = inference.kind_variables.iter().copied();
            let kind_variables = iter::zip(kind_variables, kind_roles);

            let mut variables = parameters.chain(kind_variables);

            if let Some((_, role)) = variables.find(|(variable, _)| *variable == name) {
                *role = position.max(*role);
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

    let constructor = match *inference.context.lookup_type(head) {
        Type::Constructor(file_id, item_id) => Some((file_id, item_id)),
        _ => None,
    };

    let (kind_roles, roles) = if let Some((file_id, item_id)) = constructor {
        let RoleInference { state, context, .. } = inference;
        let kind_roles = toolkit::lookup_file_kind_roles(state, context, file_id, item_id)?;
        let roles = toolkit::lookup_file_roles(state, context, file_id, item_id)?;
        (kind_roles.unwrap_or_default(), roles.unwrap_or_default())
    } else {
        Default::default()
    };

    let excess_kind = if constructor.is_some() { Role::Nominal } else { Role::Phantom };

    let mut kind_roles = kind_roles.iter().copied();
    let mut roles = roles.iter().copied();

    for argument in arguments {
        let (argument, role) = match argument {
            ApplicationArgument::Kind(argument) => {
                (argument, kind_roles.next().unwrap_or(excess_kind))
            }
            ApplicationArgument::Type(argument) => {
                (argument, roles.next().unwrap_or(Role::Nominal))
            }
        };

        let position = if position == Role::Nominal { Role::Nominal } else { role };
        infer_roles(inference, argument, position)?;
    }

    Ok(())
}
