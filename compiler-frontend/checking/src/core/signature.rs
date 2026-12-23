use std::rc::Rc;

use building_types::QueryResult;
use lowering::TypeVariableBinding;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::substitute::RigidRenaming;
use crate::core::{
    ForallBinder, ForallBinderId, Name, Type, TypeId, normalise, toolkit, unification,
};
use crate::error::{ErrorCrumb, TypeErrorKind, UnificationErrorKind};
use crate::state::CheckState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecomposedAbstraction {
    Type { binder: ForallBinderId },
    Constraint { constraint: TypeId },
    Argument { argument: TypeId },
}

pub struct DecomposedSignature {
    /// The type spine in source order, including explicit function arguments.
    pub abstractions: Vec<DecomposedAbstraction>,
    pub result: TypeId,
}

impl DecomposedSignature {
    pub fn arguments(&self) -> impl Iterator<Item = TypeId> {
        self.abstractions.iter().filter_map(|abstraction| match abstraction {
            DecomposedAbstraction::Argument { argument } => Some(*argument),
            _ => None,
        })
    }

    fn arguments_before_late_forall(&self) -> impl Iterator<Item = &DecomposedAbstraction> {
        let is_argument = |abstraction: &&DecomposedAbstraction| {
            matches!(abstraction, DecomposedAbstraction::Argument { .. })
        };

        self.abstractions
            .iter()
            .skip_while(move |abstraction| !is_argument(abstraction))
            .take_while(is_argument)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OpenedBinder {
    original: Name,
    opened: Name,
}

#[derive(Debug, Default)]
pub struct OpenedBinders {
    binders: Vec<OpenedBinder>,
    pub renaming: Rc<RigidRenaming>,
}

pub struct OpenedSignature {
    pub binders: OpenedBinders,
    pub signature: DecomposedSignature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkolemisedAbstraction {
    Type { binder: ForallBinderId, rigid: TypeId },
    Constraint { constraint: TypeId },
    Argument { argument: TypeId },
}

pub struct SkolemisedSignature {
    pub renaming: Rc<RigidRenaming>,
    pub abstractions: Vec<SkolemisedAbstraction>,
    pub result: TypeId,
}

impl SkolemisedSignature {
    pub fn arguments(&self) -> impl Iterator<Item = TypeId> {
        self.abstractions.iter().filter_map(|abstraction| match abstraction {
            SkolemisedAbstraction::Argument { argument } => Some(*argument),
            _ => None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecomposeSignatureMode {
    Full,
    Patterns { required: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureDeclaration {
    Data,
    Synonym,
    Class,
}

pub fn decompose_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut current: TypeId,
    mode: DecomposeSignatureMode,
) -> QueryResult<DecomposedSignature>
where
    Q: ExternalQueries,
{
    let mut abstractions = Vec::new();
    let mut argument_count = 0;

    current = normalise::expand(state, context, current)?;
    loop {
        let next = match *context.lookup_type(current) {
            Type::Forall(binder_id, inner) => {
                abstractions.push(DecomposedAbstraction::Type { binder: binder_id });
                inner
            }

            Type::Constrained(constraint, constrained) => {
                abstractions.push(DecomposedAbstraction::Constraint { constraint });
                constrained
            }

            _ => {
                if let DecomposeSignatureMode::Patterns { required } = mode
                    && argument_count >= required
                {
                    break;
                }
                let Some((argument, result)) = toolkit::function_parts(state, context, current)?
                else {
                    break;
                };
                abstractions.push(DecomposedAbstraction::Argument { argument });
                argument_count += 1;
                result
            }
        };
        current = normalise::expand(state, context, next)?;
    }
    Ok(DecomposedSignature { abstractions, result: current })
}

pub fn expect_type_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (signature_id, signature_type): (lowering::TypeId, TypeId),
    bindings: &[TypeVariableBinding],
    declaration: SignatureDeclaration,
) -> QueryResult<OpenedSignature>
where
    Q: ExternalQueries,
{
    let OpenedSignature { binders, signature } =
        open_type_signature(state, context, signature_type)?;

    let actual = bindings.len() as u32;
    let expected = match declaration {
        SignatureDeclaration::Data => signature.arguments().count(),
        SignatureDeclaration::Synonym | SignatureDeclaration::Class => {
            signature.arguments_before_late_forall().count()
        }
    };
    let expected = expected as u32;

    let mismatched = match declaration {
        SignatureDeclaration::Data => actual != expected,
        SignatureDeclaration::Synonym => actual > expected,
        SignatureDeclaration::Class => actual != expected,
    };

    if mismatched {
        state.insert_error(TypeErrorKind::TypeSignatureVariableMismatch {
            id: signature_id,
            expected,
            actual,
        });
    }

    let mut argument_count = signature.arguments().count();
    let mut result = signature.result;
    let mut abstractions = Vec::new();
    for abstraction in signature.abstractions.into_iter().rev() {
        match abstraction {
            DecomposedAbstraction::Argument { argument } => {
                argument_count -= 1;
                if argument_count >= bindings.len() {
                    result = context.intern_function(argument, result);
                    continue;
                }
            }
            DecomposedAbstraction::Type { binder } => {
                let substituted_by_expansion = argument_count == 0;
                let follows_bindings = argument_count >= bindings.len();

                if follows_bindings && !substituted_by_expansion {
                    result = context.intern_forall(binder, result);
                    continue;
                }
            }
            DecomposedAbstraction::Constraint { .. } => {}
        }
        abstractions.push(abstraction);
    }
    abstractions.reverse();

    if let SignatureDeclaration::Class = declaration
        && !mismatched
    {
        let signature_crumb = ErrorCrumb::CheckingKind(signature_id);
        let has_free = toolkit::contains_free(state, context, signature_type)?;

        let mut errors = state.checked.errors.iter();
        let has_signature_error = errors
            .any(|error| error.severity().is_error() && error.crumbs.contains(&signature_crumb));

        if !has_free && !has_signature_error {
            state.with_error_crumb(signature_crumb, |state| {
                check_class_result(state, context, result)
            })?;
        }
    }

    let signature = DecomposedSignature { abstractions, result };
    Ok(OpenedSignature { binders, signature })
}

fn open_type_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature_type: TypeId,
) -> QueryResult<OpenedSignature>
where
    Q: ExternalQueries,
{
    let signature =
        decompose_signature(state, context, signature_type, DecomposeSignatureMode::Full)?;

    let mut binders = Vec::new();
    for abstraction in &signature.abstractions {
        let DecomposedAbstraction::Type { binder } = *abstraction else {
            continue;
        };

        let ForallBinder { name: original, .. } = context.lookup_forall_binder(binder);
        let opened = state.names.fresh();

        if let Some(text) = toolkit::lookup_name(state, context, original)? {
            state.checked.names.insert(opened, text);
        }

        binders.push(OpenedBinder { original, opened });
    }

    let (renaming, signature) = rename_opened_binders(state, context, signature, &binders)?;
    let binders = OpenedBinders { binders, renaming: Rc::new(renaming) };

    Ok(OpenedSignature { binders, signature })
}

pub fn reopen_type_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature_type: TypeId,
    OpenedBinders { binders, .. }: &OpenedBinders,
) -> QueryResult<DecomposedSignature>
where
    Q: ExternalQueries,
{
    let signature =
        decompose_signature(state, context, signature_type, DecomposeSignatureMode::Full)?;
    let (_, signature) = rename_opened_binders(state, context, signature, binders)?;

    Ok(signature)
}

fn rename_opened_binders<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature: DecomposedSignature,
    mut binders: &[OpenedBinder],
) -> QueryResult<(RigidRenaming, DecomposedSignature)>
where
    Q: ExternalQueries,
{
    let mut renaming = RigidRenaming::default();
    if binders.is_empty() {
        return Ok((renaming, signature));
    }

    let mut abstractions = Vec::with_capacity(signature.abstractions.len());

    for abstraction in signature.abstractions {
        let abstraction = match abstraction {
            DecomposedAbstraction::Type { binder } => {
                let ForallBinder { visible, name, kind } = context.lookup_forall_binder(binder);
                let kind = renaming.substitute(state, context, kind)?;

                let name = if let [OpenedBinder { original, opened }, remaining @ ..] = binders
                    && *original == name
                {
                    let rigid = context.intern_rigid(*opened, state.depth, kind);
                    renaming.insert(context, name, rigid);
                    binders = remaining;
                    *opened
                } else {
                    name
                };

                let binder = context.intern_forall_binder(ForallBinder { visible, name, kind });

                DecomposedAbstraction::Type { binder }
            }
            DecomposedAbstraction::Constraint { constraint } => {
                let constraint = renaming.substitute(state, context, constraint)?;

                DecomposedAbstraction::Constraint { constraint }
            }
            DecomposedAbstraction::Argument { argument } => {
                let argument = renaming.substitute(state, context, argument)?;

                DecomposedAbstraction::Argument { argument }
            }
        };
        abstractions.push(abstraction);
    }

    let result = renaming.substitute(state, context, signature.result)?;
    Ok((renaming, DecomposedSignature { abstractions, result }))
}

fn check_class_result<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    result: TypeId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let expected = context.prim.constraint;
    let result = normalise::expand(state, context, result)?;

    if let Type::Forall(_, _) = context.lookup_type(result) {
        let outer = (result, expected);
        state.insert_error(UnificationErrorKind::CannotUnify { t1: result, t2: expected, outer });
    } else {
        unification::unify(state, context, result, expected)?;
    }

    Ok(())
}

pub fn expect_term_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature_type: TypeId,
    required: usize,
) -> QueryResult<SkolemisedSignature>
where
    Q: ExternalQueries,
{
    let signature =
        decompose_signature(state, context, signature_type, DecomposeSignatureMode::Full)?;
    let signature = skolemise_decomposed_signature(state, context, signature)?;
    let mut argument_count = signature.arguments().count();
    let mut result = signature.result;
    let mut abstractions = Vec::new();

    // Skolemise the whole spine to preserve hidden forall scopes, but leave
    // evidence beyond unapplied arguments in the result. With `f = g`, the
    // signature `A -> C => B` requires a body of type `A -> C => B`, not `A -> B`.
    for abstraction in signature.abstractions.into_iter().rev() {
        match abstraction {
            SkolemisedAbstraction::Argument { argument } => {
                argument_count -= 1;
                if argument_count >= required {
                    result = context.intern_function(argument, result);
                    continue;
                }
            }
            SkolemisedAbstraction::Constraint { constraint } if argument_count > required => {
                result = context.intern_constrained(constraint, result);
                continue;
            }
            _ => {}
        }
        abstractions.push(abstraction);
    }
    abstractions.reverse();

    let mut signature = SkolemisedSignature { renaming: signature.renaming, abstractions, result };
    synthesise_functions(state, context, &mut signature, required)?;

    Ok(signature)
}

pub fn skolemise_leading_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature_type: TypeId,
) -> QueryResult<SkolemisedSignature>
where
    Q: ExternalQueries,
{
    let mode = DecomposeSignatureMode::Patterns { required: 0 };
    let signature = decompose_signature(state, context, signature_type, mode)?;
    skolemise_decomposed_signature(state, context, signature)
}

fn synthesise_functions<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature: &mut SkolemisedSignature,
    required: usize,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let mut argument_count = signature.arguments().count();
    while argument_count < required {
        let current = normalise::expand(state, context, signature.result)?;

        let Type::Unification(unification_id) = *context.lookup_type(current) else {
            break;
        };

        let argument = state.fresh_unification(context.queries, context.prim.t);
        let result = state.fresh_unification(context.queries, context.prim.t);
        let function = context.intern_function(argument, result);

        if !unification::solve(state, context, current, unification_id, function)? {
            break;
        }

        signature.abstractions.push(SkolemisedAbstraction::Argument { argument });
        signature.result = result;
        argument_count += 1;
    }

    Ok(())
}

fn skolemise_decomposed_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature: DecomposedSignature,
) -> QueryResult<SkolemisedSignature>
where
    Q: ExternalQueries,
{
    let mut renaming = RigidRenaming::default();
    let mut abstractions = Vec::with_capacity(signature.abstractions.len());

    for abstraction in signature.abstractions {
        match abstraction {
            DecomposedAbstraction::Type { binder } => {
                let forall_binder = context.lookup_forall_binder(binder);
                let kind = renaming.substitute(state, context, forall_binder.kind)?;
                let text = toolkit::lookup_name(state, context, forall_binder.name)?;
                let rigid = state.fresh_rigid_named(context.queries, kind, text);
                renaming.insert(context, forall_binder.name, rigid);
                abstractions.push(SkolemisedAbstraction::Type { binder, rigid });
            }
            DecomposedAbstraction::Constraint { constraint } => {
                let constraint = renaming.substitute(state, context, constraint)?;
                abstractions.push(SkolemisedAbstraction::Constraint { constraint });
            }
            DecomposedAbstraction::Argument { argument } => {
                let argument = renaming.substitute(state, context, argument)?;
                abstractions.push(SkolemisedAbstraction::Argument { argument });
            }
        }
    }

    let result = renaming.substitute(state, context, signature.result)?;
    let renaming = Rc::new(renaming);

    Ok(SkolemisedSignature { renaming, abstractions, result })
}
