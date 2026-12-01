//! Implements normalisation algorithms for the core representation.

use building_types::QueryResult;
use smallvec::SmallVec;

use crate::context::CheckContext;
use crate::core::substitute::{NameToType, SubstituteName};
use crate::core::{ApplicationArgument, RowTypeId, Type, TypeId, toolkit};
use crate::state::{CheckState, UnificationState};
use crate::{ExternalQueries, safe_loop};

#[inline(never)]
fn flatten_concrete_tail<Q>(context: &CheckContext<Q>, mut row_id: RowTypeId) -> Option<TypeId>
where
    Q: ExternalQueries,
{
    let mut fields = Vec::new();
    let mut flattened = false;
    safe_loop! {
        let row = context.lookup_row_type(row_id);
        if let Some(tail) = row.tail
            && let Type::Row(inner) = *context.lookup_type(tail)
            && inner != row_id
        {
            fields.extend_from_slice(&row.fields);
            row_id = inner;
            flattened = true;
        } else {
            return flattened.then(|| {
                fields.extend_from_slice(&row.fields);
                context.intern_row(fields, row.tail)
            });
        }
    }
}

/// Normalises a [`Type`] head.
///
/// Notably, this function applies the following rules:
/// 1. Replaces solved unfiication variables, compressing them
///    if they solve to other solved unification variables.
/// 2. Simplifies row types by merging concrete row tails.
///
/// This function should be used in checking rules where
/// synonyms must remain opaque such as in kind checking.
#[inline]
pub fn normalise<Q>(state: &mut CheckState, context: &CheckContext<Q>, id: TypeId) -> TypeId
where
    Q: ExternalQueries,
{
    match *context.lookup_type(id) {
        Type::Unification(index) => normalise_variable(state, context, id, index),
        Type::Row(_) if context.lookup_type_flags(id).may_normalise() => {
            normalise_head(state, context, id)
        }
        _ => id,
    }
}

#[inline]
fn normalise_variable<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    index: u32,
) -> TypeId
where
    Q: ExternalQueries,
{
    let UnificationState::Solved(solution) = state.unifications.get(index).state else { return id };
    if !context.lookup_type_flags(solution).may_normalise() {
        return solution;
    }
    let normalised = normalise_head(state, context, solution);
    if normalised != solution {
        state.unifications.solve(index, normalised);
    }
    normalised
}

// Most types cannot normalise, so keeping the reduction loop out of line lets
// callers inline the flag check without carrying the loop's stack frame.
#[inline(never)]
pub(crate) fn normalise_head<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> TypeId
where
    Q: ExternalQueries,
{
    let mut current = id;
    let mut first_solution = None;
    safe_loop! {
        match *context.lookup_type(current) {
            Type::Unification(index) => match state.unifications.get(index).state {
                UnificationState::Solved(solution) => {
                    first_solution.get_or_insert(solution);
                    current = solution;
                }
                UnificationState::Unsolved => break,
            },
            Type::Row(row) => match flatten_concrete_tail(context, row) {
                Some(flattened) => current = flattened,
                None => break,
            },
            _ => break,
        }
    }

    if first_solution.is_some_and(|solution| solution != current) {
        compress_unifications(state, context, id, current);
    }
    current
}

fn compress_unifications<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut current: TypeId,
    normalised: TypeId,
) where
    Q: ExternalQueries,
{
    safe_loop! {
        let Type::Unification(unification_id) = *context.lookup_type(current) else {
            break;
        };
        let UnificationState::Solved(solution_id) = state.unifications.get(unification_id).state
        else {
            break;
        };
        if solution_id != normalised {
            state.unifications.solve(unification_id, normalised);
        }
        current = solution_id;
    }
}

/// Expands synonym constructor applications.
///
/// This function also applies normalisation using [`normalise`],
/// and should be used in checking rules where synonyms must be
/// transparent and inspected.
#[inline]
pub fn expand<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let flags = context.lookup_type_flags(id);
    if !flags.may_expand() {
        return Ok(id);
    }
    if flags.may_normalise() {
        return expand_variable_or_row(state, context, id);
    }
    expand_core::<true, _>(state, context, id)
}

#[inline(never)]
fn expand_variable_or_row<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    match *context.lookup_type(id) {
        Type::Unification(index) => {
            let UnificationState::Solved(solution) = state.unifications.get(index).state else {
                return Ok(id);
            };
            let flags = context.lookup_type_flags(solution);
            if !flags.may_expand() {
                return Ok(solution);
            }
            if flags.may_normalise() {
                let normalised = normalise_head(state, context, solution);
                if normalised != solution {
                    state.unifications.solve(index, normalised);
                    if !context.lookup_type_flags(normalised).may_expand() {
                        return Ok(normalised);
                    }
                    return expand_core::<true, _>(state, context, normalised);
                }
            }
            expand_core::<true, _>(state, context, solution)
        }
        Type::Row(row) => expand_row_tail(state, context, id, row),
        _ => unreachable!(),
    }
}

#[inline(never)]
fn expand_core<const EXPAND_ROWS: bool, Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    safe_loop! {
        let expanded = match *context.lookup_type(id) {
            Type::Unification(index) => normalise_variable(state, context, id, index),
            Type::ConstraintOrigin(constraint, _) => constraint,
            Type::Synonym(..) | Type::Application(..) | Type::KindApplication(..) => {
                expand_synonym(state, context, id)?
            }
            Type::Row(row) if EXPAND_ROWS => return expand_row_tail(state, context, id, row),
            _ => return Ok(id),
        };

        if expanded == id || !context.lookup_type_flags(expanded).may_expand() {
            return Ok(expanded);
        }
        id = expanded;
    }
}

#[inline(never)]
fn expand_row_tail<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    row_id: RowTypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    if let Some(&expanded) = state.instantiated_synonyms.get(&id) {
        debug_assert_eq!(expand_row_tail_uncached(state, context, id, row_id)?, expanded);
        return Ok(expanded);
    }
    expand_row_tail_uncached(state, context, id, row_id)
}

fn stable_synonym_path(state: &CheckState, mut tail: TypeId, expanded: TypeId) -> bool {
    safe_loop! {
        if tail == expanded {
            return true;
        }
        match state.instantiated_synonyms.get(&tail) {
            Some(&next) if next != tail => tail = next,
            _ => return false,
        }
    }
}

fn expand_row_tail_uncached<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    row_id: RowTypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let original = context.lookup_row_type(row_id);
    let mut fields = Vec::new();
    let mut row = original;
    let mut stable = true;
    let tail = safe_loop! {
        let Some(tail) = row.tail else { break None };
        let expanded = if context.lookup_type_flags(tail).may_expand() {
            expand_core::<false, _>(state, context, tail)?
        } else {
            tail
        };
        let Type::Row(next) = *context.lookup_type(expanded) else { break Some(expanded) };
        stable = stable && stable_synonym_path(state, tail, expanded);
        fields.extend_from_slice(&row.fields);
        row = context.lookup_row_type(next);
    };
    if !fields.is_empty() {
        fields.extend_from_slice(&row.fields);
        let expanded = context.intern_row(fields, tail);
        if stable && tail.is_none() {
            state.instantiated_synonyms.insert(id, expanded);
        }
        Ok(expanded)
    } else if original.tail == tail {
        Ok(id)
    } else {
        let row =
            context.intern_row_type(crate::core::RowType { fields: row.fields.clone(), tail });
        Ok(context.intern_row_id(row))
    }
}

/// Expands synonym constructor applications with respect to oversaturation.
///
/// In certain cases, type synonyms can be oversaturated or applied with more
/// arguments than they're declared to accept. In the following example:
///
/// ```purescript
/// type Identity :: forall k. k -> k
/// type Identity a = a
///
/// data Tuple a b = Tuple a b
///
/// test1 :: Identity Array Int
/// test1 = [42]
///
/// test2 :: Identity Tuple Int String
/// test2 = Tuple 42 "hello"
///
/// forceSolve = { test1, test2 }
/// ```
///
/// The `Identity Array` and `Identity Tuple` will be expanded to reveal
/// `Array` and `Tuple` which are applied to their respective arguments.
fn expand_synonym<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    if let Some(&instantiated) = state.instantiated_synonyms.get(&id) {
        debug_assert_eq!(instantiate_synonym(state, context, id)?, instantiated);
        return Ok(instantiated);
    }
    instantiate_synonym(state, context, id)
}

#[inline(never)]
fn instantiate_synonym<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    // Collect the application spine in a single pass, preserving normalisation
    // along the spine. Most application heads are not synonyms, in which case
    // the collected spine is discarded without further work.
    let mut arguments: SmallVec<[ApplicationArgument; 4]> = SmallVec::new();
    let mut current = id;
    let mut static_spine = true;
    let head = safe_loop! {
        let (function, argument) = match *context.lookup_type(current) {
            Type::Application(function, argument) => (function, ApplicationArgument::Type(argument)),
            Type::KindApplication(function, argument) => {
                (function, ApplicationArgument::Kind(argument))
            }
            ref head => break head,
        };
        arguments.push(argument);
        current = normalise(state, context, function);
        static_spine &= current == function;
    };

    let Type::Synonym(file_id, type_id) = *head else {
        return Ok(id);
    };

    let checked_synonym = toolkit::lookup_file_synonym(state, context, file_id, type_id)?;
    let Some(checked_synonym) = checked_synonym else {
        return Ok(id);
    };

    if arguments.len() < checked_synonym.parameters.len() {
        if static_spine {
            state.instantiated_synonyms.insert(id, id);
        }
        return Ok(id);
    }

    let mut bindings = NameToType::default();
    let mut kind = checked_synonym.kind;
    arguments.reverse();
    let mut arguments = arguments.into_iter();

    // Create substitutions for kind arguments. For example,
    //
    //   type T :: forall k. k -> Type
    //   type T (a :: k) = Proxy (a :: k)
    //
    // given an application such as,
    //
    //   T @Type Int
    //
    // this loop produces the replacement,
    //
    //   k := Type
    //
    // which is later substituted into the synonym body. Without this step,
    // expansion would leave `k` rigid inside the synonym body causing
    // unification errors downstream.
    safe_loop! {
        kind = normalise(state, context, kind);

        let Type::Forall(binder_id, inner) = *context.lookup_type(kind) else {
            break;
        };

        let Some(ApplicationArgument::Kind(argument)) = arguments.next() else {
            return Ok(id);
        };

        let binder = context.lookup_forall_binder(binder_id);
        bindings.insert(binder.name, argument);

        kind = inner;
    }

    // Create substitutions for type arguments.
    for parameter in checked_synonym.parameters.iter() {
        let Some(ApplicationArgument::Type(argument)) = arguments.next() else {
            return Ok(id);
        };
        bindings.insert(parameter.name, argument);
    }

    // Apply the substitutions if there are any.
    let mut substituted = if bindings.is_empty() {
        checked_synonym.expansion
    } else {
        SubstituteName::many(state, context, &bindings, checked_synonym.expansion)?
    };

    // Reconstruct applications from remaining oversaturated arguments.
    for argument in arguments {
        substituted = match argument {
            ApplicationArgument::Type(argument) => {
                context.intern_application(substituted, argument)
            }
            ApplicationArgument::Kind(argument) => {
                context.intern_kind_application(substituted, argument)
            }
        };
    }

    if static_spine
        && !context.lookup_type_flags(checked_synonym.kind).has_unification()
        && !context.lookup_type_flags(checked_synonym.expansion).has_unification()
    {
        state.instantiated_synonyms.insert(id, substituted);
    }
    Ok(substituted)
}
