//! Implements the subtyping and unification algorithms.

use std::sync::Arc;

use building_types::QueryResult;
use itertools::{EitherOrBoth, Itertools};
use smol_str::SmolStr;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::substitute::SubstituteName;
use crate::core::{
    Depth, Name, RowField, RowType, RowTypeId, ServiceMember, ServiceSet, ServiceSetId, Type,
    TypeFlags, TypeId, normalise, toolkit,
};
use crate::error::UnificationErrorKind;
use crate::evidence::EvidenceVarId;
use crate::source::types;
use crate::state::CheckState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanUnify {
    Equal,
    Apart,
    Unify,
}

impl CanUnify {
    pub fn and_then(self, f: impl FnOnce() -> QueryResult<CanUnify>) -> QueryResult<CanUnify> {
        if let CanUnify::Equal = self { f() } else { Ok(self) }
    }
}

/// The outcome of the recursive cores behind [`unify`], [`subtype_with`], and [`solve`].
///
/// The cores return the first failure instead of reporting it, so that each
/// entry point reports a single error for the check that it was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unified {
    Success,
    /// The innermost pair of types that could not be unified.
    Mismatch {
        t1: TypeId,
        t2: TypeId,
    },
    /// Labels that a closed row does not allow during record subtyping.
    Labels {
        missing: Arc<[SmolStr]>,
        additional: Arc<[SmolStr]>,
    },
}

impl Unified {
    fn and_then(self, f: impl FnOnce() -> QueryResult<Unified>) -> QueryResult<Unified> {
        if let Unified::Success = self { f() } else { Ok(self) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtypeApplication {
    Type { result: TypeId },
    Evidence { evidence: EvidenceVarId, constraint: TypeId, result: TypeId },
}

/// Strategy for handling constrained types during [`subtype_with`].
///
/// Elaboration involves pushing constraints as "wanted". This behaviour is
/// only wanted in positions where the type checker can insert dictionaries.
///
/// For example in [`Type::Function`], subtyping is [`NonElaborating`]
/// because it's impossible to insert dictionaries there; the same is
/// true when checking [`lowering::BinderKind`] in arguments and patterns.
pub trait SubtypePolicy<Q>
where
    Q: ExternalQueries,
{
    fn on_constrained(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        t1: TypeId,
        constraint: TypeId,
        constrained: TypeId,
        t2: TypeId,
    ) -> QueryResult<Unified>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Elaborating;

impl<Q> SubtypePolicy<Q> for Elaborating
where
    Q: ExternalQueries,
{
    fn on_constrained(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        _t1: TypeId,
        constraint: TypeId,
        constrained: TypeId,
        t2: TypeId,
    ) -> QueryResult<Unified> {
        state.push_wanted(constraint);
        subtype_core::<Self, Q>(state, context, constrained, t2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NonElaborating;

impl<Q> SubtypePolicy<Q> for NonElaborating
where
    Q: ExternalQueries,
{
    fn on_constrained(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        t1: TypeId,
        _constraint: TypeId,
        _constrained: TypeId,
        t2: TypeId,
    ) -> QueryResult<Unified> {
        unify_core(state, context, t1, t2)
    }
}

pub fn subtype<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    subtype_with::<Elaborating, Q>(state, context, t1, t2)
}

pub fn subkind<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    k1: TypeId,
    k2: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    subtype_with::<NonElaborating, Q>(state, context, k1, k2)
}

/// Checks subtyping and returns implicit applications introduced by outer
/// `forall` and constrained types on the inferred side.
///
/// Applications are not collected when the expected type is a `forall`. Any
/// constraints of the inferred type are then solved without returning their
/// evidence, so the caller must instantiate the expression before this check.
pub fn subtype_with_applications<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<Vec<SubtypeApplication>>
where
    Q: ExternalQueries,
{
    let (t1, applications) = instantiate_applications(state, context, t1, t2)?;
    subtype(state, context, t1, t2)?;
    Ok(applications)
}

pub fn subtype_with_applications_quiet<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<(bool, Vec<SubtypeApplication>)>
where
    Q: ExternalQueries,
{
    let (t1, applications) = instantiate_applications(state, context, t1, t2)?;
    let unified = subtype_quiet(state, context, t1, t2)?;
    Ok((unified, applications))
}

fn instantiate_applications<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut t1: TypeId,
    t2: TypeId,
) -> QueryResult<(TypeId, Vec<SubtypeApplication>)>
where
    Q: ExternalQueries,
{
    let mut applications = Vec::new();

    loop {
        let t1_expanded = normalise::expand(state, context, t1)?;
        let t2_expanded = normalise::expand(state, context, t2)?;

        if t1_expanded == t2_expanded {
            break;
        }

        match (context.lookup_type(t1_expanded), context.lookup_type(t2_expanded)) {
            // Instantiating against an unknown type would leave constraints
            // that nothing solves, and the unknown type is already an error.
            (_, Type::Unknown(_)) => break,
            // The inferred expression remains polymorphic at this boundary, so
            // ordinary subtyping handles it without collecting applications.
            (_, Type::Forall(_, _)) => break,
            (Type::Forall(binder_id, inner), _) => {
                let binder = context.lookup_forall_binder(*binder_id);
                let argument =
                    state.fresh_unification_from_binder(context.queries, binder.kind, *binder_id);
                let result = SubstituteName::one(state, context, binder.name, argument, *inner)?;
                applications.push(SubtypeApplication::Type { result });
                t1 = result;
            }
            (Type::Constrained(constraint, result), _) => {
                let evidence = state.push_wanted(*constraint);
                applications.push(SubtypeApplication::Evidence {
                    evidence,
                    constraint: *constraint,
                    result: *result,
                });
                t1 = *result;
            }
            (_, _) => break,
        }
    }

    Ok((t1, applications))
}

pub fn subtype_with<P, Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<bool>
where
    P: SubtypePolicy<Q>,
    Q: ExternalQueries,
{
    let unified = subtype_core::<P, Q>(state, context, t1, t2)?;
    Ok(report(state, unified, t1, t2))
}

/// Checks subtyping like [`subtype`], leaving the failure for the caller to report.
pub fn subtype_quiet<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let unified = subtype_core::<Elaborating, Q>(state, context, t1, t2)?;
    Ok(unified == Unified::Success)
}

fn subtype_core<P, Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<Unified>
where
    P: SubtypePolicy<Q>,
    Q: ExternalQueries,
{
    let t1_expanded = normalise::expand(state, context, t1)?;
    let t2_expanded = normalise::expand(state, context, t2)?;

    if t1_expanded == t2_expanded {
        return Ok(Unified::Success);
    }

    let t1_core = context.lookup_type(t1_expanded);
    let t2_core = context.lookup_type(t2_expanded);

    match (t1_core, t2_core) {
        // Unknown types are unified before quantifiers are instantiated, so
        // that no constraints are left for the error that they replace.
        (Type::Unknown(_), _) | (_, Type::Unknown(_)) => {
            unify_core(state, context, t1_expanded, t2_expanded)
        }

        // Function subtyping is contravariant on the argument type and
        // covariant on the result type. It must also be non-elaborating
        // on both positions; it's impossible to generate any constraint
        // dictionaries at this position.
        (Type::Function(t1_argument, t1_result), Type::Function(t2_argument, t2_result)) => {
            subtype_function::<Q>(
                state,
                context,
                (*t1_argument, *t1_result),
                (*t2_argument, *t2_result),
            )
        }

        // Preserve function subtyping on the application representation.
        (Type::Application(_, _), Type::Function(t2_argument, t2_result)) => {
            if let Some((t1_argument, t1_result)) =
                toolkit::decompose_function(state, context, t1_expanded)?
            {
                subtype_function::<Q>(
                    state,
                    context,
                    (t1_argument, t1_result),
                    (*t2_argument, *t2_result),
                )
            } else {
                unify_core(state, context, t1_expanded, t2_expanded)
            }
        }
        (Type::Function(t1_argument, t1_result), Type::Application(_, _)) => {
            if let Some((t2_argument, t2_result)) =
                toolkit::decompose_function(state, context, t2_expanded)?
            {
                subtype_function::<Q>(
                    state,
                    context,
                    (*t1_argument, *t1_result),
                    (t2_argument, t2_result),
                )
            } else {
                unify_core(state, context, t1_expanded, t2_expanded)
            }
        }

        (Type::Unification(_), Type::Forall(_, _)) => {
            unify_expanded(state, context, t1, t2, t1_expanded, t2_expanded)
        }

        // Forall-R
        //
        //   A <: forall b. B
        //   A <: B[b := b']
        //
        // In practice, this disallows the subtyping
        //
        //   (Int -> Int) <: (forall b. b -> b)
        //   (Int -> Int) <: (b' -> b')
        //
        // The rigid variable b' is scoped within the `forall`; this is
        // enforced in two ways. Unification and rigid variables carry
        // their depth, and promote_type checks that unification
        // variables cannot be shallower than rigid variable depths.
        // This catches b' in the solution of a variable from a
        // shallower scope, but b' has the depth of the scope that
        // compares the types, so variables of that scope can be
        // solved to it. The ownership check in the skolem module
        // catches those, by rejecting b' in judgments outside of the
        // expression or pattern that owns it.
        //
        // The classic example is `runST`
        //
        //   runST :: forall a. (forall h. ST h a) -> a
        //
        // If `?a` is solved to a type containing `h`, the ownership
        // check is triggered because `h` appears in the type of the
        // application, outside of the argument that owns it.
        (_, Type::Forall(binder_id, inner)) => {
            let binder = context.lookup_forall_binder(*binder_id);
            let text = toolkit::lookup_name(state, context, binder.name)?;
            let skolem = state.fresh_introduced_rigid(context.queries, &binder, *inner, text);

            let inner = SubstituteName::one(state, context, binder.name, skolem, *inner)?;
            state.with_depth(|state| subtype_core::<P, Q>(state, context, t1, inner))
        }

        // Forall-L
        //
        //   forall a. A <: B
        //    A[a := ?a] <: B
        //
        // In practice, this allows the subtyping
        //
        //   (forall a. a -> a) <: Int -> Int
        //           (?a -> ?a) <: Int -> Int
        //
        // with the substitution [?a := Int], and
        //
        //   (forall a. a -> a) <: (forall b. b -> b)
        //           (?a -> ?a) <: (b' -> b')
        //
        // with the substitution [?a := b'].
        (Type::Forall(binder_id, inner), _) => {
            let binder = context.lookup_forall_binder(*binder_id);
            let unification =
                state.fresh_unification_from_binder(context.queries, binder.kind, *binder_id);

            let inner = SubstituteName::one(state, context, binder.name, unification, *inner)?;
            subtype_core::<P, Q>(state, context, inner, t2)
        }

        (Type::Constrained(constraint, constrained), _) => {
            P::on_constrained(state, context, t1, *constraint, *constrained, t2)
        }

        // Record subtyping is implemented through subtype_rows. Unlike
        // unification, the directionality of subtyping allows us to emit
        // errors like AdditionalProperty and PropertyIsMissing.
        (
            Type::Application(t1_function, t1_argument),
            Type::Application(t2_function, t2_argument),
        ) if *t1_function == context.prim.record && *t2_function == context.prim.record => {
            let t1_argument = normalise::expand(state, context, *t1_argument)?;
            let t2_argument = normalise::expand(state, context, *t2_argument)?;

            let t1_argument_core = context.lookup_type(t1_argument);
            let t2_argument_core = context.lookup_type(t2_argument);

            if let (Type::Row(t1_row_id), Type::Row(t2_row_id)) =
                (t1_argument_core, t2_argument_core)
            {
                subtype_rows::<NonElaborating, Q>(
                    state,
                    context,
                    (t1_argument, *t1_row_id),
                    (t2_argument, *t2_row_id),
                )
            } else {
                unify_core(state, context, t1_expanded, t2_expanded)
            }
        }

        (_, _) => unify_expanded(state, context, t1, t2, t1_expanded, t2_expanded),
    }
}

fn subtype_function<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: (TypeId, TypeId),
    t2: (TypeId, TypeId),
) -> QueryResult<Unified>
where
    Q: ExternalQueries,
{
    let (t1_argument, t1_result) = t1;
    let (t2_argument, t2_result) = t2;
    subtype_core::<NonElaborating, Q>(state, context, t2_argument, t1_argument)?
        .and_then(|| subtype_core::<NonElaborating, Q>(state, context, t1_result, t2_result))
}

pub fn unify<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let unified = unify_core(state, context, t1, t2)?;
    Ok(report(state, unified, t1, t2))
}

/// Reports the failure returned by a recursive core for the types given to an entry point.
fn report(state: &mut CheckState, unified: Unified, t1: TypeId, t2: TypeId) -> bool {
    match unified {
        Unified::Success => true,
        Unified::Mismatch { t1: mismatch_t1, t2: mismatch_t2 } => {
            let outer = (t1, t2);
            state.insert_error(UnificationErrorKind::CannotUnify {
                t1: mismatch_t1,
                t2: mismatch_t2,
                outer,
            });
            false
        }
        Unified::Labels { missing, additional } => {
            if !missing.is_empty() {
                state.insert_error(UnificationErrorKind::PropertyIsMissing { labels: missing });
            }
            if !additional.is_empty() {
                state.insert_error(UnificationErrorKind::AdditionalProperty { labels: additional });
            }
            false
        }
    }
}

fn unify_core<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<Unified>
where
    Q: ExternalQueries,
{
    if t1 == t2 {
        return Ok(Unified::Success);
    }

    let t1_expanded = normalise::expand(state, context, t1)?;
    let t2_expanded = normalise::expand(state, context, t2)?;

    if t1_expanded == t2_expanded {
        return Ok(Unified::Success);
    }

    unify_expanded(state, context, t1, t2, t1_expanded, t2_expanded)
}

fn unify_expanded<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
    t1_expanded: TypeId,
    t2_expanded: TypeId,
) -> QueryResult<Unified>
where
    Q: ExternalQueries,
{
    let t1_core = context.lookup_type(t1_expanded);
    let t2_core = context.lookup_type(t2_expanded);

    let unified = match (t1_core, t2_core) {
        // PureScript has an impredicative type system i.e. unification
        // variables can be solved to Type::Forall. These rules must
        // be placed before the one-sided Type::Forall skolemisation.
        (Type::Unification(_), Type::Unification(id))
            if normalise::normalise(state, context, t1) != t1_expanded
                && normalise::normalise(state, context, t2) == t2_expanded =>
        {
            solve_core(state, context, t2_expanded, *id, t1)?
        }
        (Type::Unification(id), _) => solve_core(state, context, t1_expanded, *id, t2)?,
        (_, Type::Unification(id)) => solve_core(state, context, t2_expanded, *id, t1)?,

        // Unknown types replace syntax and types whose errors are reported
        // elsewhere, so they unify with anything instead of reporting again.
        (Type::Unknown(_), _) => {
            state.absorb_unknown(t1_expanded);
            Unified::Success
        }
        (_, Type::Unknown(_)) => {
            state.absorb_unknown(t2_expanded);
            Unified::Success
        }

        (
            Type::Application(t1_function, t1_argument),
            Type::Application(t2_function, t2_argument),
        ) => unify_core(state, context, *t1_function, *t2_function)?
            .and_then(|| unify_core(state, context, *t1_argument, *t2_argument))?,

        (
            Type::KindApplication(t1_function, t1_argument),
            Type::KindApplication(t2_function, t2_argument),
        ) => unify_core(state, context, *t1_function, *t2_function)?
            .and_then(|| unify_core(state, context, *t1_argument, *t2_argument))?,

        // Forall-Forall
        //
        //   forall a. A ~ forall b. B
        //     A[a := c] ~ B[b := c]
        //
        // The rigid variable c is scoped within both `forall`. Unlike
        // subtyping that has directionality, unification needs both
        // types to be instantiated with the same fresh varible. It
        // does not make sense for Forall to instantiate either side.
        (Type::Forall(t1_binder_id, t1_inner), Type::Forall(t2_binder_id, t2_inner)) => {
            let t1_binder = context.lookup_forall_binder(*t1_binder_id);
            let t2_binder = context.lookup_forall_binder(*t2_binder_id);

            unify(state, context, t1_binder.kind, t2_binder.kind)?;

            let text = match toolkit::lookup_name(state, context, t1_binder.name)? {
                Some(text) => Some(text),
                None => toolkit::lookup_name(state, context, t2_binder.name)?,
            };

            state.with_depth_below_unifications(|state| {
                let skolem = state.fresh_rigid_named(context.queries, t1_binder.kind, text);

                let t1_name = t1_binder.name;
                let t1_inner = SubstituteName::one(state, context, t1_name, skolem, *t1_inner)?;

                let t2_name = t2_binder.name;
                let t2_inner = SubstituteName::one(state, context, t2_name, skolem, *t2_inner)?;

                unify_core(state, context, t1_inner, t2_inner)
            })?
        }

        // Forall-B, A-Forall
        //
        // The Type::Unification pattern above is an early catch-all that
        // enables impredicativity. In practice, this unifies the following:
        //
        //   (forall a. a -> a) ~ (?b -> ?b)
        //           (a' -> a') ~ (?b -> ?b)
        //
        // with the substitution [?b := 'a], and
        //
        //   (?a -> ?a) ~ (forall b. b -> b)
        //   (?a -> ?a) ~ (b' -> b')
        //
        // with the substitution [?a := 'b].
        (Type::Forall(binder_id, inner), _) => {
            let binder = context.lookup_forall_binder(*binder_id);
            let text = toolkit::lookup_name(state, context, binder.name)?;
            let skolem = state.fresh_introduced_rigid(context.queries, &binder, *inner, text);
            let inner = SubstituteName::one(state, context, binder.name, skolem, *inner)?;
            unify_core(state, context, inner, t2)?
        }
        (_, Type::Forall(binder_id, inner)) => {
            let binder = context.lookup_forall_binder(*binder_id);
            let text = toolkit::lookup_name(state, context, binder.name)?;
            let skolem = state.fresh_introduced_rigid(context.queries, &binder, *inner, text);
            let inner = SubstituteName::one(state, context, binder.name, skolem, *inner)?;
            unify_core(state, context, t1, inner)?
        }

        (
            Type::Constrained(t1_constraint, t1_inner),
            Type::Constrained(t2_constraint, t2_inner),
        ) => unify_core(state, context, *t1_constraint, *t2_constraint)?
            .and_then(|| unify_core(state, context, *t1_inner, *t2_inner))?,

        // The function type is rewritten into an application of the
        // Function constructor, which the source never mentions. Mismatches
        // inside of the rewritten type are reported on the original types.
        (Type::Application(_, _), Type::Function(t2_argument, t2_result)) => {
            let t2_application = context.intern_function_application(*t2_argument, *t2_result);
            match unify_core(state, context, t1_expanded, t2_application)? {
                Unified::Mismatch { .. } => Unified::Mismatch { t1: t1_expanded, t2: t2_expanded },
                unified => unified,
            }
        }
        (Type::Function(t1_argument, t1_result), Type::Application(_, _)) => {
            let t1_application = context.intern_function_application(*t1_argument, *t1_result);
            match unify_core(state, context, t1_application, t2_expanded)? {
                Unified::Mismatch { .. } => Unified::Mismatch { t1: t1_expanded, t2: t2_expanded },
                unified => unified,
            }
        }

        (Type::Function(t1_argument, t1_result), Type::Function(t2_argument, t2_result)) => {
            unify_core(state, context, *t1_argument, *t2_argument)?
                .and_then(|| unify_core(state, context, *t1_result, *t2_result))?
        }

        (Type::Kinded(t1_inner, t1_kind), Type::Kinded(t2_inner, t2_kind)) => {
            unify_core(state, context, *t1_inner, *t2_inner)?
                .and_then(|| unify_core(state, context, *t1_kind, *t2_kind))?
        }

        (
            Type::Constructor(t1_file, t1_item) | Type::Synonym(t1_file, t1_item),
            Type::Constructor(t2_file, t2_item) | Type::Synonym(t2_file, t2_item),
        ) if t1_file == t2_file && t1_item == t2_item => Unified::Success,

        (Type::Integer(t1_value), Type::Integer(t2_value)) if t1_value == t2_value => {
            Unified::Success
        }

        (Type::String(t1_kind, t1_value), Type::String(t2_kind, t2_value))
            if t1_kind == t2_kind && t1_value == t2_value =>
        {
            Unified::Success
        }

        (Type::Row(t1_row_id), Type::Row(t2_row_id)) => {
            unify_rows(state, context, (t1_expanded, *t1_row_id), (t2_expanded, *t2_row_id))?
        }

        (Type::Services(t1_set_id), Type::Services(t2_set_id)) => {
            unify_services(state, context, (t1_expanded, *t1_set_id), (t2_expanded, *t2_set_id))?
        }

        (Type::Rigid(t1_name, _, t1_kind), Type::Rigid(t2_name, _, t2_kind))
            if t1_name == t2_name =>
        {
            unify_core(state, context, *t1_kind, *t2_kind)?
        }

        _ => Unified::Mismatch { t1: t1_expanded, t2: t2_expanded },
    };

    Ok(unified)
}

/// Determines if two types [`CanUnify`].
///
/// This is a speculative version of [`unify`] that does not solve any
/// unification variables or report any errors. It may intern types, and
/// creates a fresh name to compare two [`Type::Forall`]. It is used in
/// instance matching to check whether two types bound to the same rigid
/// variable can actually unify before generating an equality.
pub fn can_unify<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1: TypeId,
    t2: TypeId,
) -> QueryResult<CanUnify>
where
    Q: ExternalQueries,
{
    let t1 = normalise::expand(state, context, t1)?;
    let t2 = normalise::expand(state, context, t2)?;

    if t1 == t2 {
        return Ok(CanUnify::Equal);
    }

    let t1_core = context.lookup_type(t1);
    let t2_core = context.lookup_type(t2);

    match (t1_core, t2_core) {
        (Type::Unification(_), _) | (_, Type::Unification(_)) => Ok(CanUnify::Unify),
        (Type::Unknown(_), _) | (_, Type::Unknown(_)) => Ok(CanUnify::Unify),
        (Type::Row(_), Type::Row(_)) | (Type::Services(_), Type::Services(_)) => {
            Ok(CanUnify::Unify)
        }

        (
            Type::Application(t1_function, t1_argument),
            Type::Application(t2_function, t2_argument),
        ) => can_unify(state, context, *t1_function, *t2_function)?
            .and_then(|| can_unify(state, context, *t1_argument, *t2_argument)),

        (Type::Function(t1_argument, t1_result), Type::Function(t2_argument, t2_result)) => {
            can_unify(state, context, *t1_argument, *t2_argument)?
                .and_then(|| can_unify(state, context, *t1_result, *t2_result))
        }

        (Type::Application(t1_function, _), Type::Function(t2_argument, t2_result)) => {
            let t1_function = normalise::expand(state, context, *t1_function)?;
            if matches!(context.lookup_type(t1_function), Type::Application(_, _)) {
                let t2 = context.intern_function_application(*t2_argument, *t2_result);
                can_unify(state, context, t1, t2)
            } else {
                Ok(CanUnify::Apart)
            }
        }
        (Type::Function(t1_argument, t1_result), Type::Application(t2_function, _)) => {
            let t2_function = normalise::expand(state, context, *t2_function)?;
            if matches!(context.lookup_type(t2_function), Type::Application(_, _)) {
                let t1 = context.intern_function_application(*t1_argument, *t1_result);
                can_unify(state, context, t1, t2)
            } else {
                Ok(CanUnify::Apart)
            }
        }

        (
            Type::KindApplication(t1_function, t1_argument),
            Type::KindApplication(t2_function, t2_argument),
        ) => can_unify(state, context, *t1_function, *t2_function)?
            .and_then(|| can_unify(state, context, *t1_argument, *t2_argument)),

        (Type::Kinded(t1_inner, t1_kind), Type::Kinded(t2_inner, t2_kind)) => {
            can_unify(state, context, *t1_inner, *t2_inner)?
                .and_then(|| can_unify(state, context, *t1_kind, *t2_kind))
        }

        (
            Type::Constrained(t1_constraint, t1_constrained),
            Type::Constrained(t2_constraint, t2_constrained),
        ) => can_unify(state, context, *t1_constraint, *t2_constraint)?
            .and_then(|| can_unify(state, context, *t1_constrained, *t2_constrained)),

        (Type::Rigid(t1_name, _, t1_kind), Type::Rigid(t2_name, _, t2_kind)) => {
            if t1_name == t2_name {
                can_unify(state, context, *t1_kind, *t2_kind)
            } else {
                Ok(CanUnify::Apart)
            }
        }

        (Type::Forall(t1_binder, t1_inner), Type::Forall(t2_binder, t2_inner)) => {
            let t1_binder = context.lookup_forall_binder(*t1_binder);
            let t2_binder = context.lookup_forall_binder(*t2_binder);

            can_unify(state, context, t1_binder.kind, t2_binder.kind)?.and_then(|| {
                let skolem = state.fresh_rigid(context.queries, t1_binder.kind);

                let t1_name = t1_binder.name;
                let t1_inner = SubstituteName::one(state, context, t1_name, skolem, *t1_inner)?;

                let t2_name = t2_binder.name;
                let t2_inner = SubstituteName::one(state, context, t2_name, skolem, *t2_inner)?;

                can_unify(state, context, t1_inner, t2_inner)
            })
        }

        _ => Ok(CanUnify::Apart),
    }
}

/// Solves a unification variable to a given type.
pub fn solve<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    unification: TypeId,
    id: u32,
    solution: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let unified = solve_core(state, context, unification, id, solution)?;
    Ok(report(state, unified, unification, solution))
}

fn solve_core<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    unification: TypeId,
    id: u32,
    solution: TypeId,
) -> QueryResult<Unified>
where
    Q: ExternalQueries,
{
    let PromoteResult::Ok(solution) = promote_type(state, context, id, solution)? else {
        return Ok(Unified::Mismatch { t1: unification, t2: solution });
    };

    // The kinds are reported on their own, since the solution is kept.
    let unification_kind = state.unifications.get(id).kind;
    let expanded_solution = normalise::expand(state, context, solution)?;
    let solution_kind = types::elaborate_expanded_kind(state, context, expanded_solution)?;
    unify(state, context, unification_kind, solution_kind)?;

    if let Some(origin) = state.unifications.get(id).origin()
        && let Type::Unification(_) = context.lookup_type(expanded_solution)
        && let Type::Unification(target_id) =
            *context.lookup_type(normalise::expand(state, context, expanded_solution)?)
    {
        let named = if let Some(existing) = state.unifications.get(target_id).origin() {
            let name = context.lookup_forall_binder(existing).name;
            toolkit::lookup_name(state, context, name)?.is_some()
        } else {
            false
        };
        if !named {
            state.unifications.set_origin(target_id, origin);
        }
    }

    state.unifications.solve(id, solution);
    Ok(Unified::Success)
}

enum PromoteResult {
    Ok(TypeId),
    OccursCheck,
    SkolemEscape,
}

/// Checks that solving a unification variable is safe.
///
/// This function has several responsibilities:
/// - the [occurs check], where a solution that contains the unification
///   variable being solved is rejected. This avoids infinite types;
/// - the [skolem escape check], where a solution that contains a rigid
///   type variable deeper than the unification variable is rejected;
/// - recording the variables of local signatures that appear in the solution
///   of an older unification variable, which the skolem check then inspects,
///   and treating the unification variables in that solution as older too;
/// - lastly, promotion which solves deeper unification variables into
///   fresh unification variables as shallow as the one being solved.
///
/// Since PureScript is an impredicative language i.e. it allows unification
/// variables to be solved to [`Type::Forall`], we keep track of the names
/// bound in the context specifically to allow `?t := forall a. a -> a` to
/// skip the skolem escape check completely.
///
/// [occurs check]: PromoteResult::OccursCheck
/// [skolem escape check]: PromoteResult::SkolemEscape
fn promote_type<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: u32,
    solution: TypeId,
) -> QueryResult<PromoteResult>
where
    Q: ExternalQueries,
{
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Position {
        Type,
        AppliedFunction,
    }

    struct PromotionState {
        id: u32,
        depth: Depth,
        names: Vec<Name>,
    }

    impl PromotionState {
        #[inline(always)]
        fn check<Q>(
            &mut self,
            state: &mut CheckState,
            context: &CheckContext<Q>,
            original: TypeId,
            position: Position,
        ) -> QueryResult<PromoteResult>
        where
            Q: ExternalQueries,
        {
            let flags = context.lookup_type_flags(original);
            if !flags.has_variables() && !flags.has_synonym() {
                return Ok(PromoteResult::Ok(original));
            }
            if flags.may_normalise() {
                let id = normalise::normalise_head(state, context, original);
                if id != original {
                    let flags = context.lookup_type_flags(id);
                    return match self.check_core(state, context, id, flags, position)? {
                        PromoteResult::Ok(checked) if checked == id => {
                            Ok(PromoteResult::Ok(original))
                        }
                        result => Ok(result),
                    };
                }
            }
            self.check_core(state, context, original, flags, position)
        }

        fn check_core<Q>(
            &mut self,
            state: &mut CheckState,
            context: &CheckContext<Q>,
            id: TypeId,
            flags: TypeFlags,
            position: Position,
        ) -> QueryResult<PromoteResult>
        where
            Q: ExternalQueries,
        {
            macro_rules! check {
                ($child:expr) => {
                    check!($child, Position::Type)
                };
                ($child:expr, $position:expr) => {
                    match self.check(state, context, $child, $position)? {
                        PromoteResult::Ok(checked) => checked,
                        failure => return Ok(failure),
                    }
                };
            }
            macro_rules! check_pair {
                ($left:ident, $right:ident, $intern:ident) => {
                    check_pair!($left, $right, $intern, Position::Type)
                };
                ($left:ident, $right:ident, $intern:ident, $left_position:expr) => {{
                    let left = check!($left, $left_position);
                    let right = check!($right);
                    if left == $left && right == $right { id } else { context.$intern(left, right) }
                }};
            }

            let t = context.lookup_type(id);
            if position == Position::Type && flags.may_expand() {
                let expanded = normalise::expand_for_promotion(state, context, id, t)?;
                if expanded != id {
                    return self.check(state, context, expanded, position);
                }
            }

            let checked = match *t {
                Type::Application(function, argument) => {
                    check_pair!(function, argument, intern_application, Position::AppliedFunction)
                }
                Type::KindApplication(function, argument) => {
                    check_pair!(
                        function,
                        argument,
                        intern_kind_application,
                        Position::AppliedFunction
                    )
                }
                Type::Constrained(constraint, inner) => {
                    check_pair!(constraint, inner, intern_constrained)
                }
                Type::Function(argument, result) => check_pair!(argument, result, intern_function),
                Type::Kinded(inner, kind) => check_pair!(inner, kind, intern_kinded),
                Type::ConstraintOrigin(constraint, _) => check!(constraint),
                Type::Forall(binder_id, inner) => {
                    let mut binder = context.lookup_forall_binder(binder_id);
                    let kind = check!(binder.kind);
                    self.names.push(binder.name);
                    let body = check!(inner);
                    self.names.pop();
                    if kind == binder.kind && body == inner {
                        id
                    } else {
                        binder.kind = kind;
                        context.intern_forall(context.intern_forall_binder(binder), body)
                    }
                }
                Type::Rigid(name, depth, kind) => {
                    if depth > self.depth && !self.names.contains(&name) {
                        return Ok(PromoteResult::SkolemEscape);
                    }

                    if state.unifications.may_precede_signature(self.id) {
                        state.record_escaping_skolem(self.id, name);
                    }

                    let checked = check!(kind);
                    if checked == kind { id } else { context.intern_rigid(name, depth, checked) }
                }
                Type::Row(row_id) => {
                    let row = context.lookup_row_type(row_id);
                    let mut fields = None;
                    for (index, field) in row.fields.iter().enumerate() {
                        let checked = check!(field.id);
                        if checked != field.id {
                            fields.get_or_insert_with(|| row.fields.to_vec())[index].id = checked;
                        }
                    }
                    let tail = match row.tail {
                        Some(tail) => Some(check!(tail)),
                        None => None,
                    };
                    if fields.is_none() && tail == row.tail {
                        id
                    } else {
                        let fields = fields.unwrap_or_else(|| row.fields.to_vec());
                        context.intern_row(fields, tail)
                    }
                }
                Type::Services(set_id) => {
                    let set = context.lookup_service_set(set_id);
                    let mut members = None;
                    for (index, member) in set.members.iter().enumerate() {
                        let checked = check!(member.service);
                        if checked != member.service {
                            members.get_or_insert_with(|| set.members.to_vec())[index].service =
                                checked;
                        }
                    }
                    let tail = match set.tail {
                        Some(tail) => Some(check!(tail)),
                        None => None,
                    };
                    if members.is_none() && tail == set.tail {
                        id
                    } else {
                        let members = members.unwrap_or_else(|| set.members.to_vec());
                        context.intern_services(members, tail)
                    }
                }
                Type::Unification(variable) => {
                    // Disallow `?t := ?t`
                    if variable == self.id {
                        return Ok(PromoteResult::OccursCheck);
                    }
                    // When solving `a` to a deeper unification variable `b`,
                    //
                    //   ?a[0] := ?b[1]
                    //
                    // we create a fresh variable `c` as shallow as `a`,
                    //
                    //   ?b[1] := ?c[0]
                    //
                    // which would be pruned into the final solution
                    //
                    //   ?a[0] := ?c[0]
                    //
                    // This process eliminates unsolved unification variables
                    // at depth markers that are not in scope, and replaces
                    // them with unification variables that are in scope.
                    let entry = *state.unifications.get(variable);
                    let kind = check!(entry.kind);

                    if state.unifications.may_precede_signature(self.id) {
                        state.unifications.share_age(variable, self.id);
                    }

                    if entry.depth() > self.depth {
                        let promoted =
                            state.unifications.fresh_with_origin(self.depth, kind, entry.origin());

                        if state.unifications.may_precede_signature(variable) {
                            state.unifications.share_age(promoted, variable);
                        }

                        let promoted = context.queries.intern_type(Type::Unification(promoted));
                        state.unifications.solve(variable, promoted);
                    } else if kind != entry.kind {
                        state.unifications.get_mut(variable).kind = kind;
                    }
                    id
                }
                Type::Constructor(..)
                | Type::Synonym(..)
                | Type::Integer(_)
                | Type::String(..)
                | Type::Free(_)
                | Type::Unknown(_) => id,
            };
            Ok(PromoteResult::Ok(checked))
        }
    }

    let solution = normalise::normalise(state, context, solution);
    let flags = context.lookup_type_flags(solution);
    if !flags.has_variables() && !flags.has_synonym() {
        return Ok(PromoteResult::Ok(solution));
    }
    let depth = state.unifications.get(id).depth();
    let mut promote = PromotionState { id, depth, names: Vec::new() };
    promote.check_core(state, context, solution, flags, Position::Type)
}

/// Unification on row types.
///
/// Algorithmically, `t1 ~ t2` checks shared labels field-by-field via [`unify_core`].
/// - if both are closed, then additional fields are disallowed
/// - if `t1` is closed, additional fields in `t2` are disallowed
/// - if `t2` is closed, additional fields in `t1` are disallowed
/// - finally, [`unify_row_tails`] handles the remaining cases
fn unify_rows<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (t1, t1_row_id): (TypeId, RowTypeId),
    (t2, t2_row_id): (TypeId, RowTypeId),
) -> QueryResult<Unified>
where
    Q: ExternalQueries,
{
    let t1_row = context.lookup_row_type(t1_row_id);
    let t2_row = context.lookup_row_type(t2_row_id);

    let (left_only, right_only, unified) = partition_row_fields(state, context, t1_row, t2_row)?;

    if unified != Unified::Success {
        return Ok(unified);
    }

    let disallowed = if t1_row.tail.is_none() && t2_row.tail.is_none() {
        !left_only.is_empty() || !right_only.is_empty()
    } else {
        (t2_row.tail.is_none() && !left_only.is_empty())
            || (t1_row.tail.is_none() && !right_only.is_empty())
    };

    if disallowed {
        return Ok(Unified::Mismatch { t1, t2 });
    }

    let extras = (left_only, right_only);
    unify_row_tails(state, context, (t1, t1_row.tail), (t2, t2_row.tail), extras)
}

pub(super) struct ServiceGroup<'a> {
    first: ServiceMember,
    rest: &'a [ServiceMember],
}

impl ServiceGroup<'_> {
    pub(super) fn members(&self) -> impl Iterator<Item = ServiceMember> {
        std::iter::once(self.first).chain(self.rest.iter().copied())
    }

    pub(super) fn pairs(&self, right: &ServiceGroup<'_>) -> impl Iterator<Item = (TypeId, TypeId)> {
        self.members()
            .map(|member| (member.service, right.first.service))
            .chain(right.rest.iter().map(|member| (self.first.service, member.service)))
    }
}

pub(super) fn align_services<'a>(
    left: &'a ServiceSet,
    right: &'a ServiceSet,
) -> impl Iterator<Item = EitherOrBoth<ServiceGroup<'a>>> {
    fn groups(set: &ServiceSet) -> impl Iterator<Item = ServiceGroup<'_>> {
        set.members.chunk_by(|a, b| a.constructor == b.constructor).filter_map(|members| {
            let (&first, rest) = members.split_first()?;
            Some(ServiceGroup { first, rest })
        })
    }

    groups(left).merge_join_by(groups(right), |a, b| a.first.constructor.cmp(&b.first.constructor))
}

fn unify_services<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (t1, t1_set_id): (TypeId, ServiceSetId),
    (t2, t2_set_id): (TypeId, ServiceSetId),
) -> QueryResult<Unified>
where
    Q: ExternalQueries,
{
    let left = context.lookup_service_set(t1_set_id);
    let right = context.lookup_service_set(t2_set_id);
    let mut left_only = Vec::new();
    let mut right_only = Vec::new();
    let mut unified = Unified::Success;

    for group in align_services(left, right) {
        let mut check = |left, right| -> QueryResult<()> {
            let result = unify_core(state, context, left, right)?;
            if unified == Unified::Success {
                unified = result;
            }
            Ok(())
        };
        let only = match group {
            EitherOrBoth::Both(left, right) => {
                for (left, right) in left.pairs(&right) {
                    check(left, right)?;
                }
                continue;
            }
            EitherOrBoth::Left(left) => {
                left_only.push(left.first);
                left
            }
            EitherOrBoth::Right(right) => {
                right_only.push(right.first);
                right
            }
        };
        for member in only.rest {
            check(only.first.service, member.service)?;
        }
    }

    if unified != Unified::Success {
        return Ok(unified);
    }
    if (left.tail.is_none() && !right_only.is_empty())
        || (right.tail.is_none() && !left_only.is_empty())
    {
        return Ok(Unified::Mismatch { t1, t2 });
    }

    match (left.tail, right.tail) {
        (None, None) => Ok(Unified::Success),
        (Some(left), None) => {
            unify_core(state, context, left, context.intern_services(right_only, None))
        }
        (None, Some(right)) => {
            unify_core(state, context, right, context.intern_services(left_only, None))
        }
        (Some(left), Some(right)) if left_only.is_empty() && right_only.is_empty() => {
            unify_core(state, context, left, right)
        }
        (Some(left), Some(right)) => {
            let left = normalise::expand(state, context, left)?;
            let right = normalise::expand(state, context, right)?;
            let tail = state.fresh_unification(context.queries, context.iris_effect.services);
            if left == right {
                left_only.extend(right_only);
                let remainder = context.intern_services(left_only, Some(tail));
                return unify_core(state, context, left, remainder);
            }
            let left_remainder = context.intern_services(right_only, Some(tail));
            let right_remainder = context.intern_services(left_only, Some(tail));
            unify_core(state, context, left, left_remainder)?
                .and_then(|| unify_core(state, context, right, right_remainder))
        }
    }
}

/// Like [`unify_rows`], but uses [`subtype_core`] for partitioning.
///
/// Additionally, the directionality of the [`subtype`] relation enables the
/// addition of [`PropertyIsMissing`] and [`AdditionalProperty`] error when
/// dealing with closed rows.
///
/// Algorithmically, `t1 <: t2` checks shared labels field-by-field via [`subtype_core`].
///
/// Extra labels are only rejected when they appear against a closed row:
/// - if `t1` is closed, labels exclusive to `t2` are [`PropertyIsMissing`];
/// - if `t2` is closed, labels exclusive to `t1` are [`AdditionalProperty`].
/// - finally, [`unify_row_tails`] handles the remaining cases
///
/// [`PropertyIsMissing`]: UnificationErrorKind::PropertyIsMissing
/// [`AdditionalProperty`]: UnificationErrorKind::AdditionalProperty
fn subtype_rows<P, Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (t1, t1_row_id): (TypeId, RowTypeId),
    (t2, t2_row_id): (TypeId, RowTypeId),
) -> QueryResult<Unified>
where
    P: SubtypePolicy<Q>,
    Q: ExternalQueries,
{
    let t1_row = context.lookup_row_type(t1_row_id);
    let t2_row = context.lookup_row_type(t2_row_id);

    let (left_only, right_only, unified) = partition_row_fields_with(
        state,
        context,
        t1_row,
        t2_row,
        |state, context, left, right| subtype_core::<P, Q>(state, context, left, right),
    )?;

    if unified != Unified::Success {
        return Ok(unified);
    }

    let labels = |fields: &[RowField]| {
        Arc::from_iter(fields.iter().map(|field| SmolStr::clone(&field.label)))
    };

    let missing = if t1_row.tail.is_none() { labels(&right_only) } else { Arc::from([]) };
    let additional = if t2_row.tail.is_none() { labels(&left_only) } else { Arc::from([]) };

    if !missing.is_empty() || !additional.is_empty() {
        return Ok(Unified::Labels { missing, additional });
    }

    let extras = (left_only, right_only);
    unify_row_tails(state, context, (t1, t1_row.tail), (t2, t2_row.tail), extras)
}

fn partition_row_fields<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1_row: &RowType,
    t2_row: &RowType,
) -> QueryResult<(Vec<RowField>, Vec<RowField>, Unified)>
where
    Q: ExternalQueries,
{
    partition_row_fields_with(state, context, t1_row, t2_row, unify_core)
}

fn partition_row_fields_with<Q, F>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t1_row: &RowType,
    t2_row: &RowType,
    mut field_check: F,
) -> QueryResult<(Vec<RowField>, Vec<RowField>, Unified)>
where
    Q: ExternalQueries,
    F: FnMut(&mut CheckState, &CheckContext<Q>, TypeId, TypeId) -> QueryResult<Unified>,
{
    let mut extras_left = Vec::new();
    let mut extras_right = Vec::new();
    let mut unified = Unified::Success;

    let t1_fields = t1_row.fields.iter();
    let t2_fields = t2_row.fields.iter();

    // Every shared field is checked so that inference learns from each of
    // them, but only the first failure is kept for reporting.
    for field in t1_fields.merge_join_by(t2_fields, |left, right| left.label.cmp(&right.label)) {
        match field {
            EitherOrBoth::Both(left, right) => {
                let field_unified = field_check(state, context, left.id, right.id)?;
                if unified == Unified::Success {
                    unified = field_unified;
                }
            }
            EitherOrBoth::Left(left) => extras_left.push(left.clone()),
            EitherOrBoth::Right(right) => extras_right.push(right.clone()),
        }
    }

    Ok((extras_left, extras_right, unified))
}

fn unify_row_tails<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (t1, t1_tail): (TypeId, Option<TypeId>),
    (t2, t2_tail): (TypeId, Option<TypeId>),
    (extras_left, extras_right): (Vec<RowField>, Vec<RowField>),
) -> QueryResult<Unified>
where
    Q: ExternalQueries,
{
    match (t1_tail, t2_tail) {
        (None, None) => Ok(Unified::Success),

        // t1_tail ~ ( ...extras_right )
        (Some(t1_tail), None) => {
            let row_type = context.intern_row(extras_right, None);
            unify_core(state, context, t1_tail, row_type)
        }

        // ( ...extras_left ) ~ t2_tail
        (None, Some(t2_tail)) => {
            let row_type = context.intern_row(extras_left, None);
            unify_core(state, context, t2_tail, row_type)
        }

        // ( | t1_tail ) ~ ( | t2_tail )
        //
        // If no additional fields
        //
        //   t1_tail ~ t2_tail
        //
        // with additional fields, and one unsolved variable as both tails
        //
        //   mismatch, since no finite row solves
        //   ( ...extras_left | ?t ) ~ ( ...extras_right | ?t )
        //
        // with additional fields otherwise
        //
        //   t1_tail ~ ( ...extras_right | ?tail )
        //   t2_tail ~ (  ...extras_left | ?tail )
        //
        (Some(t1_tail), Some(t2_tail)) => {
            if extras_left.is_empty() && extras_right.is_empty() {
                return unify_core(state, context, t1_tail, t2_tail);
            }

            let t1_tail_expanded = normalise::expand(state, context, t1_tail)?;
            let t2_tail_expanded = normalise::expand(state, context, t2_tail)?;

            if t1_tail_expanded == t2_tail_expanded
                && let Type::Unification(_) = context.lookup_type(t1_tail_expanded)
            {
                return Ok(Unified::Mismatch { t1, t2 });
            }

            let tail_kind = state.fresh_unification(context.queries, context.prim.t);
            let tail = state.fresh_unification(context.queries, tail_kind);

            let left_tail_row_type = context.intern_row(extras_right, Some(tail));
            let right_tail_row_type = context.intern_row(extras_left, Some(tail));

            unify_core(state, context, t1_tail, left_tail_row_type)?
                .and_then(|| unify_core(state, context, t2_tail, right_tail_row_type))
        }
    }
}
