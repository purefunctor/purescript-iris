//! Implements syntax-driven checking rules for synonym detection.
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
    CheckedSynonym, ForallBinder, Name, SynonymBehaviour, Type, TypeId, normalise, toolkit,
};
use crate::error::TypeErrorKind;
use crate::source::types::application;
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
    let Some(lowering::TypeKind::Constructor { resolution }) =
        context.lowered.tree.get_type_kind(function)
    else {
        return Ok(None);
    };

    let Some((file_id, type_id)) = *resolution else {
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
    id: lowering::TypeId,
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    let ParsedSynonym { file_id, type_id, kind, arity } = synonym;

    if arity > 0 {
        if state.defer_expansion {
            let synonym_type = context.queries.intern_type(Type::Synonym(file_id, type_id));
            return Ok((synonym_type, kind));
        }

        state.insert_error(TypeErrorKind::PartialSynonymApplication { id });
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
    id: lowering::TypeId,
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

        state.insert_error(TypeErrorKind::PartialSynonymApplication { id });
        let unknown = context.unknown("partial synonym application");
        return Ok((unknown, unknown));
    }

    let arguments = arguments.iter().copied().map(application::Argument::Syntax).collect_vec();

    state.with_defer_expansion(|state| {
        check_synonym_application_arguments(state, context, synonym, &arguments)
    })
}

pub fn check_synonym_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    synonym: ParsedSynonym,
    arguments: &[application::FnTypeKind],
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    let arguments = arguments
        .iter()
        .copied()
        .map(|(type_id, kind_id)| application::Argument::Core(type_id, kind_id))
        .collect_vec();

    state.with_defer_expansion(|state| {
        check_synonym_application_arguments(state, context, synonym, &arguments)
    })
}

pub fn try_check_synonym_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (file_id, type_id): (FileId, TypeItemId),
    kind: TypeId,
    arguments: &[application::FnTypeKind],
) -> QueryResult<Option<application::FnTypeKind>>
where
    Q: ExternalQueries,
{
    let Some(CheckedSynonym { parameters, .. }) =
        toolkit::lookup_file_synonym(state, context, file_id, type_id)?
    else {
        return Ok(None);
    };

    let synonym = ParsedSynonym { file_id, type_id, kind, arity: parameters.len() };
    let checked = check_synonym_application(state, context, synonym, arguments)?;
    Ok(Some(checked))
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

    Ok((synonym_type, synonym_kind))
}

pub(super) fn classify<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item: TypeItemId,
    mut kind: TypeId,
    parameters: &[ForallBinder],
    expansion: TypeId,
) -> QueryResult<SynonymBehaviour>
where
    Q: ExternalQueries,
{
    if is_recursive_synonym(context, context.id, item)? {
        return Ok(SynonymBehaviour::Recursive);
    }

    let names = parameters.iter().map(|parameter| parameter.name);
    let mut binders = names.collect::<SmallVec<[_; 4]>>();
    while let Type::Forall(binder, inner) = *context.lookup_type(kind) {
        binders.push(context.lookup_forall_binder(binder).name);
        kind = inner;
    }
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
