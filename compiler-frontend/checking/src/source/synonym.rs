//! Implements syntax-driven checking rules for synonym detection.
use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use indexing::TypeItemId;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::{CheckedSynonym, Type, TypeId, toolkit};
use crate::error::TypeErrorKind;
use crate::source::types::application;
use crate::state::CheckState;

#[derive(Debug, Clone, Copy)]
pub struct ParsedSynonym {
    pub file_id: FileId,
    pub type_id: TypeItemId,
    pub kind: TypeId,
    pub arity: usize,
    recursive: bool,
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

    let Some(CheckedSynonym { kind, parameters, recursive, .. }) =
        toolkit::lookup_file_synonym(state, context, file_id, type_id)?
    else {
        return Ok(None);
    };

    let arity = parameters.len();
    debug_assert_eq!(recursive, is_recursive_synonym(context, file_id, type_id)?);
    Ok(Some(ParsedSynonym { file_id, type_id, kind, arity, recursive }))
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
    let ParsedSynonym { file_id, type_id, kind, arity, recursive } = synonym;

    if arity > 0 {
        if state.defer_expansion {
            let synonym_type = context.queries.intern_type(Type::Synonym(file_id, type_id));
            return Ok((synonym_type, kind));
        }

        state.insert_error(TypeErrorKind::PartialSynonymApplication { id });
        let unknown = context.unknown("partial synonym application");
        return Ok((unknown, unknown));
    }

    if recursive {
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
    if arguments.len() < synonym.arity && !state.defer_expansion {
        state.insert_error(TypeErrorKind::PartialSynonymApplication { id });
        let unknown = context.unknown("partial synonym application");
        return Ok((unknown, unknown));
    }

    let arguments = arguments.iter().copied().map(application::Argument::Syntax);
    state.with_defer_expansion(|state| {
        check_synonym_application_arguments(state, context, synonym, arguments)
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
    assert!(arguments.len() >= synonym.arity);
    let arguments = arguments
        .iter()
        .copied()
        .map(|(type_id, kind_id)| application::Argument::Core(type_id, kind_id));

    state.with_defer_expansion(|state| {
        check_synonym_application_arguments(state, context, synonym, arguments)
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
    let Some(CheckedSynonym { parameters, recursive, .. }) =
        toolkit::lookup_file_synonym(state, context, file_id, type_id)?
    else {
        return Ok(None);
    };

    let synonym = ParsedSynonym { file_id, type_id, kind, arity: parameters.len(), recursive };
    let checked = check_synonym_application(state, context, synonym, arguments)?;
    Ok(Some(checked))
}

fn check_synonym_application_arguments<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    synonym: ParsedSynonym,
    arguments: impl ExactSizeIterator<Item = application::Argument>,
) -> QueryResult<application::FnTypeKind>
where
    Q: ExternalQueries,
{
    let ParsedSynonym { file_id, type_id, kind, arity, recursive } = synonym;
    if recursive && arguments.len() >= arity {
        state.insert_error(TypeErrorKind::RecursiveSynonymExpansion { file_id, type_id });
    }

    let function_type = context.queries.intern_type(Type::Synonym(file_id, type_id));
    application::infer_application_arguments(
        state,
        context,
        (function_type, kind),
        arguments,
        application::Options::SYNONYM,
    )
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
