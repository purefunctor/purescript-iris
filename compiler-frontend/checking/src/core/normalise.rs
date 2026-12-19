//! Implements normalisation algorithms for the core representation.

use building_types::QueryResult;
use itertools::Itertools;
use smallvec::SmallVec;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::substitute::{NameToType, SubstituteName};
use crate::core::{
    ApplicationArgument, RowTypeId, SynonymBehaviour, Type, TypeFlags, TypeId, toolkit,
};
use crate::state::{CheckState, UnificationState};

pub(super) struct ReductionPath {
    checkpoint: TypeId,
    steps: u64,
}

impl ReductionPath {
    pub(super) fn new(id: TypeId) -> ReductionPath {
        ReductionPath { checkpoint: id, steps: 0 }
    }

    pub(super) fn advance(&mut self, next: TypeId) {
        assert_ne!(self.checkpoint, next, "invariant violated: cyclic type reduction");
        self.steps += 1;
        if self.steps.is_power_of_two() {
            self.checkpoint = next;
        }
    }
}

#[inline(never)]
fn simplify_row<Q>(context: &CheckContext<Q>, row_id: RowTypeId) -> Option<TypeId>
where
    Q: ExternalQueries,
{
    let row = context.lookup_row_type(row_id);
    let Type::Row(inner_row_id) = *context.lookup_type(row.tail?) else {
        return None;
    };
    if inner_row_id == row_id {
        return None;
    }
    let inner = context.lookup_row_type(inner_row_id);
    let left = row.fields.iter().cloned();
    let right = inner.fields.iter().cloned();
    let merged_fields = left.merge_by(right, |left, right| left.label <= right.label);
    Some(context.intern_row(merged_fields, inner.tail))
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
    if !context.lookup_type_flags(id).may_normalise() {
        return id;
    }
    normalise_head(state, context, id)
}

// Most types cannot normalise, so keeping the reduction loop out of line lets
// callers inline the flag check without carrying the loop's stack frame.
#[inline(never)]
pub(crate) fn normalise_head<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
) -> TypeId
where
    Q: ExternalQueries,
{
    let reduce_once = |id| match *context.lookup_type(id) {
        Type::Unification(variable) => {
            if let UnificationState::Solved(solution) = state.unifications.get(variable).state() {
                Some(solution)
            } else {
                None
            }
        }
        Type::Row(row_id) => simplify_row(context, row_id),
        _ => None,
    };
    let original_id = id;
    let Some(first) = reduce_once(id) else { return id };
    id = first;
    let mut path = ReductionPath::new(first);
    while let Some(next) = reduce_once(id) {
        path.advance(next);
        id = next;
    }

    if first != id {
        compress_unifications(state, context, original_id, id);
    }

    id
}

fn compress_unifications<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut current: TypeId,
    normalised: TypeId,
) where
    Q: ExternalQueries,
{
    while let Type::Unification(unification_id) = *context.lookup_type(current)
        && let UnificationState::Solved(solution_id) =
            state.unifications.get(unification_id).state()
    {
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
    expand_core(state, context, id, flags)
}

#[inline(never)]
fn expand_core<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
    mut flags: TypeFlags,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    // Keeping the reduction head normalised avoids repeating the same
    // unification pruning while discovering synonym application spines.
    let mut path = ReductionPath::new(id);
    while flags.may_expand() {
        let expanded = if flags.may_normalise() {
            normalise_head(state, context, id)
        } else {
            match context.lookup_type(id) {
                Type::ConstraintOrigin(constraint, _) => *constraint,
                Type::Synonym(..) | Type::Application(..) | Type::KindApplication(..) => {
                    expand_synonym(state, context, id, Expansion::Inspect)?
                }
                Type::Row(_) => expand_row_tail(state, context, id)?,
                Type::Services(set_id) => {
                    let set = context.lookup_service_set(*set_id);
                    let Some(tail) = set.tail else { break };
                    let expanded = expand(state, context, tail)?;
                    if expanded == tail {
                        break;
                    }
                    context.intern_services(set.members.iter().copied(), Some(expanded))
                }
                _ => break,
            }
        };

        if expanded == id {
            break;
        }
        id = expanded;
        flags = context.lookup_type_flags(id);
        if flags.may_expand() {
            path.advance(id);
        }
    }
    Ok(id)
}

fn expand_row_tail<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let Type::Row(row_id) = *context.lookup_type(id) else {
        return Ok(id);
    };

    let row = context.lookup_row_type(row_id);
    let Some(original_tail) = row.tail else {
        return Ok(id);
    };
    let tail = expand(state, context, original_tail)?;
    if tail == original_tail {
        return Ok(id);
    }
    let mut fields = row.fields.to_vec();
    let mut tail = Some(tail);
    while let Some(current) = tail
        && let Type::Row(inner) = *context.lookup_type(current)
    {
        let row = context.lookup_row_type(inner);
        fields.extend(row.fields.iter().cloned());
        tail = row.tail;
    }
    Ok(context.intern_row(fields, tail))
}

enum Expansion {
    Inspect,
    Promote,
}

pub(crate) fn expand_for_promotion<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    t: &Type,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    match *t {
        Type::ConstraintOrigin(constraint, _) => Ok(constraint),
        Type::Synonym(..) | Type::Application(..) | Type::KindApplication(..) => {
            expand_synonym(state, context, id, Expansion::Promote)
        }
        _ => Ok(id),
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
#[inline(never)]
fn expand_synonym<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    expansion: Expansion,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    // Collect the application spine in a single pass, preserving normalisation
    // along the spine. Most application heads are not synonyms, in which case
    // the collected spine is discarded without further work.
    let mut arguments: SmallVec<[ApplicationArgument; 4]> = SmallVec::new();
    let mut current = id;
    let mut path = ReductionPath::new(id);
    while let Some((function, argument)) = context.lookup_type(current).application() {
        arguments.push(argument);
        current = normalise(state, context, function);
        path.advance(current);
    }

    let Type::Synonym(file_id, type_id) = *context.lookup_type(current) else {
        return Ok(id);
    };

    let checked_synonym = toolkit::lookup_file_synonym(state, context, file_id, type_id)?;
    let Some(checked_synonym) = checked_synonym else {
        return Ok(id);
    };
    if checked_synonym.behaviour == SynonymBehaviour::Recursive {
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
    while let Type::Forall(binder_id, inner) = *context.lookup_type(normalise(state, context, kind))
    {
        let Some(ApplicationArgument::Kind(argument)) = arguments.next() else {
            return Ok(id);
        };

        let binder = context.lookup_forall_binder(binder_id);
        bindings.insert(binder.name, argument);

        kind = inner;
    }

    // Create substitutions for type arguments.
    for parameter in &checked_synonym.parameters {
        let Some(ApplicationArgument::Type(argument)) = arguments.next() else {
            return Ok(id);
        };
        bindings.insert(parameter.name, argument);
    }

    if matches!(expansion, Expansion::Promote)
        && arguments.len() == 0
        && checked_synonym.behaviour == SynonymBehaviour::Preserving
    {
        return Ok(id);
    }

    // Apply the substitutions if there are any.
    let mut substituted = if bindings.is_empty() {
        checked_synonym.expansion
    } else {
        SubstituteName::many(state, context, &bindings, checked_synonym.expansion)?
    };

    // Reconstruct applications from remaining oversaturated arguments.
    for argument in arguments {
        substituted = context.queries.intern_type(argument.apply_to(substituted));
    }

    Ok(substituted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CoreInterners;

    #[test]
    #[should_panic(expected = "cyclic type reduction")]
    fn detects_a_cycle_after_an_acyclic_prefix() {
        let interners = CoreInterners::default();
        let mut path = ReductionPath::new(interners.intern_type(Type::Unification(0)));
        for variable in [1, 2, 3, 4, 5, 3, 4, 5] {
            path.advance(interners.intern_type(Type::Unification(variable)));
        }
    }
}
