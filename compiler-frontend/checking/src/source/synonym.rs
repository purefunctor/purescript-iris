//! Implements syntax-driven checking rules for synonym detection.
use std::mem;
use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use indexing::TypeItemId;
use itertools::Itertools;
use rustc_hash::FxHashSet;
use smallvec::SmallVec;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::fold::{FoldAction, TypeFold, fold_type};
use crate::core::{
    ApplicationArgument, CheckedSynonym, ForallBinder, Name, SynonymBehaviour, Type, TypeFlags,
    TypeId, normalise, toolkit,
};
use crate::error::{ErrorCrumb, TypeErrorKind};
use crate::source::types::{self, application};
use crate::state::CheckState;

#[derive(Debug, Clone, Copy)]
pub struct ParsedSynonym {
    pub file_id: FileId,
    pub type_id: TypeItemId,
    pub kind: TypeId,
    pub arity: usize,
}

pub fn parse_synonym<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    function: lowering::TypeId,
) -> QueryResult<Option<ParsedSynonym>>
where
    Q: ExternalQueries,
{
    let resolution = match context.lowered.tree.get_type_kind(function) {
        Some(lowering::TypeKind::Constructor { resolution }) => *resolution,
        Some(lowering::TypeKind::Operator { resolution: Some((file_id, type_id)) }) => {
            toolkit::resolve_type_operator_target(context, *file_id, *type_id)?
        }
        _ => None,
    };

    let Some((file_id, type_id)) = resolution else {
        return Ok(None);
    };

    let Some(CheckedSynonym { kind, parameters, .. }) =
        toolkit::lookup_file_synonym(state, context, file_id, type_id)?
    else {
        return Ok(None);
    };

    let arity = parameters.len();
    Ok(Some(ParsedSynonym { file_id, type_id, kind, arity }))
}

pub fn infer_synonym_constructor<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    synonym: ParsedSynonym,
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    let ParsedSynonym { file_id, type_id, kind, arity } = synonym;

    if arity > 0 {
        let error = TypeErrorKind::PartialSynonymApplication { file_id, type_id };

        if state.defer_expansion {
            let synonym_type = context.queries.intern_type(Type::Synonym(file_id, type_id));
            state.defer_partial_synonym(synonym_type, error);

            return Ok((synonym_type, kind));
        }

        state.insert_error(error);
        let unknown = context.unknown("partial synonym application");

        return Ok((unknown, unknown));
    }

    if is_recursive_synonym(context, file_id, type_id)? {
        state.insert_error(TypeErrorKind::RecursiveSynonymExpansion { file_id, type_id });
    }

    let synonym_type = context.queries.intern_type(Type::Synonym(file_id, type_id));

    Ok((synonym_type, kind))
}

pub fn infer_synonym_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    synonym: ParsedSynonym,
    arguments: &[lowering::TypeId],
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    let ParsedSynonym { file_id, type_id, kind, arity } = synonym;

    if arguments.len() < arity {
        if state.defer_expansion {
            return infer_partial_synonym_application(
                state,
                context,
                (file_id, type_id),
                kind,
                arguments,
            );
        }

        state.insert_error(TypeErrorKind::PartialSynonymApplication { file_id, type_id });
        types::infer_unvisited_types(state, context, arguments.iter().copied())?;

        let unknown = context.unknown("partial synonym application");
        return Ok((unknown, unknown));
    }

    let arguments = arguments.iter().copied().map(application::Argument::Syntax).collect_vec();

    let deferred_start = state.deferred_synonyms.len();
    let defer_expansion = mem::replace(&mut state.defer_expansion, true);
    let inferred = check_synonym_application_arguments(state, context, synonym, &arguments);
    state.defer_expansion = defer_expansion;

    check_saturation(state, context, deferred_start, inferred?)
}

pub fn check_saturation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    deferred_start: usize,
    (inferred_type, inferred_kind): application::FnTypeKind,
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    if state.defer_expansion || state.deferred_synonyms.len() == deferred_start {
        return Ok((inferred_type, inferred_kind));
    }

    report_unsaturated(state, context, deferred_start, (inferred_type, inferred_kind))
}

#[inline(never)]
fn report_unsaturated<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    deferred_start: usize,
    (inferred_type, inferred_kind): application::FnTypeKind,
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    let deferred = state.deferred_synonyms.split_off(deferred_start);

    let mut unsaturated = UnsaturatedSynonyms::default();
    unsaturated.pending.push(inferred_type);

    while let Some(pending) = unsaturated.pending.pop() {
        unsaturated.inside = false;
        fold_type(state, context, pending, &mut unsaturated)?;
    }

    let UnsaturatedSynonyms { partial, .. } = unsaturated;
    if partial.is_empty() {
        return Ok((inferred_type, inferred_kind));
    }

    let deferred = deferred.into_iter().filter(|deferred| partial.contains(&deferred.partial));
    let errors = deferred.map(|deferred| deferred.error).collect_vec();

    if errors.is_empty() {
        return Ok((inferred_type, inferred_kind));
    }

    state.checked.errors.extend(errors);

    let unknown = context.unknown("partial synonym application");
    Ok((unknown, unknown))
}

#[derive(Default)]
struct UnsaturatedSynonyms {
    partial: FxHashSet<TypeId>,
    visited: FxHashSet<TypeId>,
    pending: Vec<TypeId>,
    inside: bool,
}

impl UnsaturatedSynonyms {
    #[inline(never)]
    fn visit_application<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
    ) -> QueryResult<()>
    where
        Q: ExternalQueries,
    {
        let mut prefixes = SmallVec::<[TypeId; 4]>::new();
        let mut arguments = SmallVec::<[TypeId; 4]>::new();
        let mut arity = 0;
        let mut head = id;

        while let Some((function, argument)) = context.lookup_type(head).application() {
            if let ApplicationArgument::Type(_) = argument {
                arity += 1;
            }

            arguments.push(argument.type_id());
            prefixes.push(head);
            head = normalise::normalise(state, context, function);
        }

        if let Type::Synonym(file_id, type_id) = *context.lookup_type(head) {
            let synonym = toolkit::lookup_file_synonym(state, context, file_id, type_id)?;

            if synonym.is_some_and(|synonym| arity < synonym.parameters.len()) {
                self.partial.extend(prefixes);
                self.partial.insert(head);

                return Ok(());
            }
        } else {
            self.pending.push(head);
        }

        self.pending.extend(arguments);

        Ok(())
    }
}

impl TypeFold for UnsaturatedSynonyms {
    fn transform<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        if self.inside {
            self.pending.push(id);

            return Ok(FoldAction::Replace(id));
        }

        if !self.visited.insert(id) {
            return Ok(FoldAction::Replace(id));
        }

        let expanded = normalise::expand_for_promotion(state, context, id, t)?;
        if expanded != id {
            return Ok(FoldAction::ReplaceThen(expanded));
        }

        match t {
            Type::Synonym(..) | Type::Application(..) | Type::KindApplication(..) => {
                self.visit_application(state, context, id)?;

                Ok(FoldAction::Replace(id))
            }
            _ => {
                self.inside = true;

                Ok(FoldAction::Continue)
            }
        }
    }

    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.has_synonym() || flags.has_unification()
    }
}

pub fn is_deferring_head<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
) -> bool
where
    Q: ExternalQueries,
{
    while let Some((function, _)) = context.lookup_type(id).application() {
        id = normalise::normalise(state, context, function);
    }

    match *context.lookup_type(id) {
        Type::Synonym(_, _) => true,
        Type::Constructor(file_id, type_id) => has_unsolved_kind(state, context, file_id, type_id),
        _ => false,
    }
}

pub fn has_unsolved_kind<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    type_id: TypeItemId,
) -> bool
where
    Q: ExternalQueries,
{
    if file_id != context.id {
        return false;
    }

    let kind = state.checked.lookup_type_item_kind(type_id);

    kind.is_some_and(|kind| context.lookup_type_flags(kind).has_unification())
}

#[inline(never)]
pub fn is_unsolved_kind<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    kind: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let mut binders = SmallVec::<[Name; 4]>::new();
    let mut kind = normalise::expand(state, context, kind)?;

    while let Type::Forall(binder_id, inner) = *context.lookup_type(kind) {
        let binder = context.lookup_forall_binder(binder_id);
        binders.push(binder.name);
        kind = normalise::expand(state, context, inner)?;
    }

    Ok(match *context.lookup_type(kind) {
        Type::Unification(_) => true,
        Type::Rigid(name, _, _) => binders.contains(&name),
        _ => false,
    })
}

pub enum OperatorSaturation {
    Saturated,
    Deferred,
    Partial,
}

pub fn check_synonym_operator<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    operator_id: lowering::TypeOperatorId,
    (file_id, type_id): (FileId, TypeItemId),
) -> QueryResult<OperatorSaturation>
where
    Q: ExternalQueries,
{
    let Some(CheckedSynonym { parameters, .. }) =
        toolkit::lookup_file_synonym(state, context, file_id, type_id)?
    else {
        return Ok(OperatorSaturation::Saturated);
    };

    if parameters.len() > 2 {
        if state.defer_expansion {
            return Ok(OperatorSaturation::Deferred);
        }

        state.with_error_crumb(ErrorCrumb::TypeOperator(operator_id), |state| {
            state.insert_error(TypeErrorKind::PartialSynonymApplication { file_id, type_id });
        });

        return Ok(OperatorSaturation::Partial);
    }

    if is_recursive_synonym(context, file_id, type_id)? {
        state.with_error_crumb(ErrorCrumb::TypeOperator(operator_id), |state| {
            state.insert_error(TypeErrorKind::RecursiveSynonymExpansion { file_id, type_id });
        });
    }

    Ok(OperatorSaturation::Saturated)
}

fn check_synonym_application_arguments<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    synonym: ParsedSynonym,
    arguments: &[application::Argument],
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    let ParsedSynonym { file_id, type_id, kind, arity } = synonym;
    debug_assert!(arguments.len() >= arity);

    if is_recursive_synonym(context, file_id, type_id)? {
        state.insert_error(TypeErrorKind::RecursiveSynonymExpansion { file_id, type_id });
    }

    let function_type = context.queries.intern_type(Type::Synonym(file_id, type_id));
    let (synonym_arguments, excess_arguments) = arguments.split_at(arity);

    let (mut synonym_type, mut synonym_kind) = application::infer_application_arguments(
        state,
        context,
        (function_type, kind),
        synonym_arguments,
        application::Options::SYNONYM,
    )?;

    if !excess_arguments.is_empty() {
        (synonym_type, synonym_kind) = application::infer_application_arguments(
            state,
            context,
            (synonym_type, synonym_kind),
            excess_arguments,
            application::Options::SYNONYM,
        )?;
    }

    Ok((synonym_type, synonym_kind))
}

fn infer_partial_synonym_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (file_id, type_id): (FileId, TypeItemId),
    kind: TypeId,
    arguments: &[lowering::TypeId],
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    let function_type = context.queries.intern_type(Type::Synonym(file_id, type_id));
    let arguments = arguments.iter().copied().map(application::Argument::Syntax).collect_vec();

    let (synonym_type, synonym_kind) = application::infer_application_arguments(
        state,
        context,
        (function_type, kind),
        &arguments,
        application::Options::SYNONYM,
    )?;

    let error = TypeErrorKind::PartialSynonymApplication { file_id, type_id };
    state.defer_partial_synonym(synonym_type, error);

    Ok((synonym_type, synonym_kind))
}

pub(super) fn classify<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item: TypeItemId,
    kind_binders: &[ForallBinder],
    parameters: &[ForallBinder],
    expansion: TypeId,
) -> QueryResult<SynonymBehaviour>
where
    Q: ExternalQueries,
{
    if is_recursive_synonym(context, context.id, item)? {
        return Ok(SynonymBehaviour::Recursive);
    }

    let names = parameters.iter().chain(kind_binders).map(|binder| binder.name);
    let binders = names.collect::<SmallVec<[_; 4]>>();
    if binders.is_empty() {
        return Ok(SynonymBehaviour::Preserving);
    }

    struct Occurrences<'a> {
        binders: &'a [Name],
        missing: SmallVec<[Name; 4]>,
        visited: FxHashSet<TypeId>,
        may_forget: bool,
    }

    impl TypeFold for Occurrences<'_> {
        fn transform<Q>(
            &mut self,
            state: &mut CheckState,
            context: &CheckContext<Q>,
            id: TypeId,
            t: &Type,
        ) -> QueryResult<FoldAction>
        where
            Q: ExternalQueries,
        {
            if self.may_forget {
                return Ok(FoldAction::Replace(id));
            }
            if context.lookup_type_flags(id).may_expand() {
                if !self.visited.insert(id) {
                    return Ok(FoldAction::Replace(id));
                }
                let expanded = normalise::expand_for_promotion(state, context, id, t)?;
                if expanded != id {
                    fold_type(state, context, expanded, self)?;
                    return Ok(FoldAction::Replace(id));
                }
            }
            match *t {
                Type::Rigid(name, ..) => {
                    self.missing.retain(|parameter| *parameter != name);
                }
                Type::Application(function, _) | Type::KindApplication(function, _) => {
                    let mut head = context.lookup_type(function);
                    while let Type::Application(inner, _) | Type::KindApplication(inner, _) = *head
                    {
                        head = context.lookup_type(inner);
                    }
                    if let Type::Rigid(name, ..) = head
                        && self.binders.contains(name)
                    {
                        return Ok(FoldAction::Replace(id));
                    }
                }
                Type::Synonym(file, item) => {
                    let synonym = toolkit::lookup_file_synonym(state, context, file, item)?;
                    self.may_forget = synonym
                        .is_none_or(|synonym| synonym.behaviour == SynonymBehaviour::Recursive);
                }
                Type::Unknown(_) => self.may_forget = true,
                _ => (),
            }
            Ok(FoldAction::Continue)
        }
    }

    let mut occurrences = Occurrences {
        binders: &binders,
        missing: binders.clone(),
        visited: FxHashSet::default(),
        may_forget: false,
    };
    fold_type(state, context, expansion, &mut occurrences)?;
    if occurrences.may_forget || !occurrences.missing.is_empty() {
        Ok(SynonymBehaviour::Forgetful)
    } else {
        Ok(SynonymBehaviour::Preserving)
    }
}

pub fn is_recursive_synonym<Q>(
    context: &CheckContext<Q>,
    file_id: FileId,
    type_id: TypeItemId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let has_recursive_error = |grouped: &lowering::GroupedModule| {
        grouped.cycle_errors.iter().any(|error| {
            if let lowering::LoweringError::RecursiveSynonym(recursive) = error {
                recursive.group.contains(&type_id)
            } else {
                false
            }
        })
    };

    let grouped = if file_id == context.id {
        Arc::clone(&context.grouped)
    } else {
        context.queries.grouped(file_id)?
    };

    Ok(has_recursive_error(&grouped))
}
