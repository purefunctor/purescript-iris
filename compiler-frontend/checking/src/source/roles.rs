//! Implements role checking for source type declarations.

use building_types::QueryResult;
use indexing::{TermItemId, TypeItemId};
use rustc_hash::FxHashMap;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::{
    ApplicationArgument, ForallBinder, Name, Role, Type, TypeId, normalise, signature, toolkit,
};
use crate::error::{ErrorCrumb, TypeErrorKind};
use crate::state::CheckState;

pub fn infer_data_roles<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    parameters: &[ForallBinder],
    constructors: &[(TermItemId, Vec<TypeId>)],
) -> QueryResult<Vec<Role>>
where
    Q: ExternalQueries,
{
    if parameters.is_empty() {
        return Ok(Vec::new());
    }

    let mut inference = RoleInference::new(state, context, parameters);

    for (_, arguments) in constructors {
        for &argument in arguments {
            infer_roles(&mut inference, argument, Role::Representational)?;
        }
    }

    Ok(inference.finish())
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
) -> Vec<Role> {
    (0..parameter_count)
        .map(|index| declared.get(index).and_then(lower_role).unwrap_or(undeclared))
        .collect()
}

pub fn apply_declared_roles(roles: &mut [Role], declared: &[lowering::Role]) {
    for (role, declared_role) in roles.iter_mut().zip(declared.iter()) {
        if let Some(declared_role) = lower_role(declared_role) {
            *role = (*role).max(declared_role);
        }
    }
}

pub fn check_declared_roles(
    state: &mut CheckState,
    item_id: TypeItemId,
    inferred: &[Role],
    declared: &[lowering::Role],
) {
    for (index, (&inferred_role, declared_role)) in inferred.iter().zip(declared.iter()).enumerate()
    {
        let Some(declared_role) = lower_role(declared_role) else {
            continue;
        };

        if declared_role < inferred_role {
            state.with_error_crumb(ErrorCrumb::TypeDeclaration(item_id), |state| {
                state.insert_error(TypeErrorKind::InvalidRoleDeclaration {
                    index,
                    declared: declared_role,
                    inferred: inferred_role,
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
    roles: Vec<Role>,
    parameters: FxHashMap<Name, usize>,
}

impl<'a, 'q, Q> RoleInference<'a, 'q, Q>
where
    Q: ExternalQueries,
{
    fn new(
        state: &'a mut CheckState,
        context: &'a CheckContext<'q, Q>,
        parameters: &[ForallBinder],
    ) -> RoleInference<'a, 'q, Q> {
        let parameter_count = parameters.len();
        let parameters: FxHashMap<Name, usize> = parameters
            .iter()
            .enumerate()
            .map(|(index, parameter)| (parameter.name, index))
            .collect();

        RoleInference { state, context, roles: vec![Role::Phantom; parameter_count], parameters }
    }

    fn finish(self) -> Vec<Role> {
        self.roles
    }
}

fn compose_role(outer: Role, inner: Role) -> Role {
    match outer {
        Role::Phantom => Role::Phantom,
        Role::Representational => inner,
        Role::Nominal => Role::Nominal,
    }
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

    let kind_position = compose_role(position, Role::Phantom);
    let type_id = normalise::expand(inference.state, inference.context, type_id)?;

    match *inference.context.lookup_type(type_id) {
        Type::Rigid(name, _, kind) => {
            if let Some(&index) = inference.parameters.get(&name) {
                inference.roles[index] = inference.roles[index].max(position);
            }

            infer_roles(inference, kind, kind_position)?;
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

    infer_roles(inference, head, position)?;

    let roles = if let Type::Constructor(file_id, item_id) = *inference.context.lookup_type(head) {
        toolkit::lookup_file_roles(inference.state, inference.context, file_id, item_id)?
    } else {
        None
    };

    let mut roles = roles.as_deref().unwrap_or_default().iter().copied();

    for argument in arguments {
        let (argument, role) = match argument {
            ApplicationArgument::Kind(argument) => (argument, Role::Phantom),
            ApplicationArgument::Type(argument) => {
                (argument, roles.next().unwrap_or(Role::Nominal))
            }
        };

        let child_position = compose_role(position, role);
        infer_roles(inference, argument, child_position)?;
    }

    Ok(())
}
