use building_types::QueryResult;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::substitute::SubstituteName;
use crate::core::{Type, TypeId, normalise, toolkit, unification};
use crate::error::TypeErrorKind;
use crate::state::CheckState;

use super::{check_kind, infer_kind, instantiate_kind_applications};

pub type FnTypeKind = (TypeId, TypeId);

#[derive(Debug, Clone, Copy)]
pub enum Argument {
    Syntax(lowering::TypeId),
    Core(TypeId, TypeId),
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub message: &'static str,
}

impl Options {
    pub const TYPES: Options = Options { message: "cannot apply function type" };
    pub const SYNONYM: Options = Options { message: "cannot apply synonym type" };
}

pub fn infer_application_kind<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (mut function_type, mut function_kind): FnTypeKind,
    argument: Argument,
    options: Options,
) -> QueryResult<FnTypeKind>
where
    Q: ExternalQueries,
{
    function_kind = normalise::expand(state, context, function_kind)?;
    while let Type::Forall(binder_id, inner_kind) = *context.lookup_type(function_kind) {
        let binder = context.lookup_forall_binder(binder_id);
        let binder_kind = normalise::expand(state, context, binder.kind)?;
        let kind_argument =
            state.fresh_unification_from_binder(context.queries, binder_kind, binder_id);
        function_type = context.intern_kind_application(function_type, kind_argument);
        function_kind =
            SubstituteName::one(state, context, binder.name, kind_argument, inner_kind)?;
        function_kind = normalise::expand(state, context, function_kind)?;
    }

    let function_parts = match *context.lookup_type(function_kind) {
        Type::Unification(_) => toolkit::decompose_function(state, context, function_kind)?,
        _ => toolkit::function_parts(state, context, function_kind)?,
    };

    let Some((argument_kind, result_kind)) = function_parts else {
        // The argument type must still be inferred even with an
        // invalid function type. This is important for implicit
        // type variables as checking them also binds them.
        let argument_type = infer_invalid_application_argument(state, context, argument)?;

        if let Type::Unknown(_) = context.lookup_type(function_kind) {
            state.absorb_unknown(function_kind);
        } else {
            state.insert_error(TypeErrorKind::InvalidTypeApplication {
                function_type,
                function_kind,
                argument_type,
            });
        }

        // Keeping the ill-kinded application would report it again
        // wherever the type is used, unlike an unknown type.
        let unknown = context.unknown(options.message);
        return Ok((unknown, unknown));
    };

    let argument_type = check_application_argument_kind(state, context, argument, argument_kind)?;
    let result_type = context.intern_application(function_type, argument_type);
    let result_kind = normalise::expand(state, context, result_kind)?;
    Ok((result_type, result_kind))
}

pub fn infer_application_arguments<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut function: FnTypeKind,
    arguments: &[Argument],
    options: Options,
) -> QueryResult<FnTypeKind>
where
    Q: ExternalQueries,
{
    for &argument in arguments {
        function = infer_application_kind(state, context, function, argument, options)?;
    }

    Ok(function)
}

fn check_application_argument_kind<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    argument: Argument,
    expected_kind: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    match argument {
        Argument::Syntax(argument_id) => {
            let (argument_type, _) = check_kind(state, context, argument_id, expected_kind)?;
            Ok(argument_type)
        }
        Argument::Core(argument_type, argument_kind) => {
            let (argument_type, argument_kind) = instantiate_kind_applications(
                state,
                context,
                argument_type,
                argument_kind,
                expected_kind,
            )?;
            unification::subtype(state, context, argument_kind, expected_kind)?;
            Ok(argument_type)
        }
    }
}

fn infer_invalid_application_argument<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    argument: Argument,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    match argument {
        Argument::Syntax(argument_id) => {
            let (argument_type, _) = infer_kind(state, context, argument_id)?;
            Ok(argument_type)
        }
        Argument::Core(argument_type, _) => Ok(argument_type),
    }
}
