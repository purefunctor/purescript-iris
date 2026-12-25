mod edit;
mod filter;
mod item;
mod prelude;
mod sources;

pub mod resolve;

use std::sync::Arc;

use building_types::QueryProxy;
use filter::{FuzzyMatch, NoFilter, StartsWith};
use lsp_types::*;
use prelude::{CompletionContext, CompletionSource, CursorSemantics, CursorText, Filter};
use radix_trie::Trie;
use smol_str::SmolStr;
use sources::{
    Classes, ImportClasses, Imported, Local, Prim, QualifiedModules, QualifiedSuggestions,
    ScopeTerms, ScopeTypes, Suggested, Terms, Types, WorkspaceModules,
};
use syntax::{SyntaxKind, TokenAtOffset};

use crate::position::PositionConverter;
use crate::{AnalyzerContext, AnalyzerError};

#[derive(Clone, Default)]
pub struct SuggestionsCache {
    terms: Trie<String, Arc<Vec<CompletionItem>>>,
    types: Trie<String, Arc<Vec<CompletionItem>>>,
    classes: Trie<String, Arc<Vec<CompletionItem>>>,
}

pub fn implementation(
    language: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut SuggestionsCache,
    uri: Uri,
    position: Position,
) -> Result<Option<CompletionResponse>, AnalyzerError> {
    let current_file = {
        let uri = uri.as_str();
        language.file_id(uri).ok_or(AnalyzerError::NonFatal)?
    };

    let engine = language.queries();
    let encoding = language.position_encoding();
    let prim_id = engine.prim_id();
    let content = engine.content(current_file)?;
    let positions = PositionConverter::new(&content, encoding);
    let position = positions.protocol_position_to_utf8(position).ok_or(AnalyzerError::NonFatal)?;
    let (parsed, _) = engine.parsed(current_file)?;

    let offset = positions.utf8_position_to_offset(position).ok_or(AnalyzerError::NonFatal)?;

    let node = parsed.syntax_node();
    let token = node.token_at_offset(offset);

    let is_term_hole = |token: &syntax::SyntaxToken| {
        token.kind() == SyntaxKind::HOLE
            && token.parent_ancestors().any(|node| node.kind() == SyntaxKind::ExpressionHole)
    };
    let token = match token {
        TokenAtOffset::None => return Ok(None),
        TokenAtOffset::Single(token) => token,
        TokenAtOffset::Between(_, right) if is_term_hole(&right) => right,
        TokenAtOffset::Between(left, right) => {
            let left_annotation = left.parent_ancestors().any(|node| {
                let kind = node.kind();
                matches!(kind, SyntaxKind::Annotation)
            });
            if left_annotation { right } else { left }
        }
    };

    let semantics = CursorSemantics::new(&positions, position);
    let (text, range) = CursorText::new(&positions, &token);

    let stabilized = engine.stabilized(current_file)?;
    let resolved = engine.resolved(current_file)?;
    let prim_resolved = engine.resolved(prim_id)?;

    let mut context = CompletionContext {
        language,
        current_file,
        positions: &positions,
        stabilized: &stabilized,
        parsed: &parsed,
        resolved: &resolved,
        prim_id,
        prim_resolved: &prim_resolved,
        semantics,
        text,
        range,
        offset,
    };

    let items = if is_term_hole(&token) {
        context.range = positions.text_range_to_protocol(token.text_range());
        sources::term_hole(&context, &token)?
    } else {
        collect(&context, cache)?
    };
    let is_incomplete = items.len() > 5;
    let typed = typed_word(&content[..usize::from(offset)]);
    let items = limit_items(items, typed);

    Ok(Some(CompletionResponse::CompletionList(CompletionList {
        is_incomplete,
        items,
        ..CompletionList::default()
    })))
}

const ITEM_LIMIT: usize = 200;

fn typed_word(before: &str) -> &str {
    let is_word = |character: char| character.is_alphanumeric() || matches!(character, '_' | '\'');
    let start = before.char_indices().rev().take_while(|&(_, character)| is_word(character)).last();
    start.map_or("", |(start, _)| &before[start..])
}

fn limit_items(mut items: Vec<CompletionItem>, typed: &str) -> Vec<CompletionItem> {
    if items.len() <= ITEM_LIMIT {
        return items;
    }
    items.sort_by_key(|item| {
        let suggested = item.additional_text_edits.is_some();
        let inexact = !item.label.starts_with(typed);
        (suggested, inexact, item.label.len())
    });
    items.truncate(ITEM_LIMIT);
    items
}

fn collect(
    context: &CompletionContext<impl crate::AnalyzerHost>,
    cache: &mut SuggestionsCache,
) -> Result<Vec<CompletionItem>, AnalyzerError> {
    let mut items = Vec::new();
    let into = &mut items;

    if context.collect_import_classes() {
        match &context.text {
            CursorText::None => ImportClasses.collect_into(context, NoFilter, into)?,
            CursorText::Name(name) => {
                ImportClasses.collect_into(context, StartsWith(name), into)?;
            }
            CursorText::Prefix(_) | CursorText::Both(_, _) => {}
        }
        return Ok(items);
    }

    match &context.text {
        CursorText::None => {
            if context.collect_modules() {
                WorkspaceModules.collect_into(context, NoFilter, into)?;
            } else {
                QualifiedModules.collect_into(context, NoFilter, into)?;
            }
            if context.collect_terms() {
                ScopeTerms.collect_into(context, NoFilter, into)?;
                Local(Terms).collect_into(context, NoFilter, into)?;
                Imported(Terms, None).collect_into(context, NoFilter, into)?;
            }
            if context.collect_types() {
                ScopeTypes.collect_into(context, NoFilter, into)?;
                Local(Types).collect_into(context, NoFilter, into)?;
                Imported(Types, None).collect_into(context, NoFilter, into)?;
            }
            if context.collect_classes() {
                Local(Classes).collect_into(context, NoFilter, into)?;
                Imported(Classes, None).collect_into(context, NoFilter, into)?;
            }
        }
        CursorText::Prefix(p) => {
            let p = p.trim_end_matches('.');

            if context.collect_modules() {
                WorkspaceModules.collect_into(context, StartsWith(p), into)?;
            } else {
                QualifiedModules.collect_into(context, StartsWith(p), into)?;
            }
            if context.collect_terms() {
                Imported(Terms, Some(p)).collect_into(context, NoFilter, into)?;
            }
            if context.collect_types() {
                Imported(Types, Some(p)).collect_into(context, NoFilter, into)?;
            }
            if context.collect_classes() {
                Imported(Classes, Some(p)).collect_into(context, NoFilter, into)?;
            }

            let namespaces = suggestion_namespaces(context);
            if !namespaces.is_empty() && !context.has_qualified_import(p) {
                let query = format!("prefix:{p}");
                let suggestions = SuggestionSelection { prefix: Some(p), namespaces: &namespaces };
                collect_suggestions(cache, &query, context, suggestions, NoFilter, into)?;
            }
        }
        CursorText::Name(n) => {
            if context.collect_modules() {
                WorkspaceModules.collect_into(context, StartsWith(n), into)?;
            } else {
                QualifiedModules.collect_into(context, StartsWith(n), into)?;
            }
            if context.collect_terms() {
                ScopeTerms.collect_into(context, FuzzyMatch(n), into)?;
                Local(Terms).collect_into(context, FuzzyMatch(n), into)?;
                Imported(Terms, None).collect_into(context, FuzzyMatch(n), into)?;
                if context.collect_implicit_prim() {
                    Prim(Terms).collect_into(context, FuzzyMatch(n), into)?;
                }
            }
            if context.collect_types() {
                ScopeTypes.collect_into(context, FuzzyMatch(n), into)?;
                Local(Types).collect_into(context, FuzzyMatch(n), into)?;
                Imported(Types, None).collect_into(context, FuzzyMatch(n), into)?;
                if context.collect_implicit_prim() {
                    Prim(Types).collect_into(context, FuzzyMatch(n), into)?;
                }
            }
            if context.collect_classes() {
                Local(Classes).collect_into(context, FuzzyMatch(n), into)?;
                Imported(Classes, None).collect_into(context, FuzzyMatch(n), into)?;
                if context.collect_implicit_prim() {
                    Prim(Classes).collect_into(context, FuzzyMatch(n), into)?;
                }
            }

            let namespaces = suggestion_namespaces(context);
            if !namespaces.is_empty() {
                let query = format!("name:{n}");
                let suggestions = SuggestionSelection { prefix: None, namespaces: &namespaces };
                collect_suggestions(cache, &query, context, suggestions, StartsWith(n), into)?;
            }
        }
        CursorText::Both(p, n) => {
            let t: SmolStr = p.chars().chain(n.chars()).collect();
            let p = p.trim_end_matches('.');

            if context.collect_modules() {
                WorkspaceModules.collect_into(context, StartsWith(&t), into)?;
            } else {
                QualifiedModules.collect_into(context, StartsWith(&t), into)?;
            }
            if context.collect_terms() {
                Imported(Terms, Some(p)).collect_into(context, FuzzyMatch(n), into)?;
            }
            if context.collect_types() {
                Imported(Types, Some(p)).collect_into(context, FuzzyMatch(n), into)?;
            }
            if context.collect_classes() {
                Imported(Classes, Some(p)).collect_into(context, FuzzyMatch(n), into)?;
            }

            let namespaces = suggestion_namespaces(context);
            if !namespaces.is_empty() && !context.has_qualified_import(p) {
                let query = format!("both:{t}");
                let suggestions = SuggestionSelection { prefix: Some(p), namespaces: &namespaces };
                collect_suggestions(cache, &query, context, suggestions, FuzzyMatch(n), into)?;
            }
        }
    }

    Ok(items)
}

fn suggestion_namespaces(
    context: &CompletionContext<impl crate::AnalyzerHost>,
) -> Vec<ImportNamespace> {
    let namespaces = [
        (context.collect_terms(), ImportNamespace::Term),
        (context.collect_types(), ImportNamespace::Type),
        (context.collect_classes(), ImportNamespace::Class),
    ];
    let namespaces =
        namespaces.into_iter().filter_map(|(wanted, namespace)| wanted.then_some(namespace));
    namespaces.collect()
}

#[derive(Clone, Copy)]
struct SuggestionSelection<'a> {
    prefix: Option<&'a str>,
    namespaces: &'a [ImportNamespace],
}

fn collect_suggestions<F: Filter>(
    cache: &mut SuggestionsCache,
    query: &str,
    context: &CompletionContext<impl crate::AnalyzerHost>,
    suggestions: SuggestionSelection<'_>,
    filter: F,
    items: &mut Vec<CompletionItem>,
) -> Result<(), AnalyzerError> {
    let query = query.to_lowercase();
    let prefix = suggestions.prefix;

    for &namespace in suggestions.namespaces {
        let cache = match namespace {
            ImportNamespace::Term => &mut cache.terms,
            ImportNamespace::Type => &mut cache.types,
            ImportNamespace::Class => &mut cache.classes,
        };

        if let Some(cached) = cache.get(&query) {
            tracing::debug!("Found exact match for '{query}'");
            items.extend(collect_entries(cached, &filter, prefix, context, namespace));
            continue;
        }

        let entry = if let Some(cached) = cache.get_ancestor_value(&query) {
            tracing::debug!("Found prefix match for '{query}'");
            collect_entries(cached, &filter, prefix, context, namespace)
        } else {
            tracing::debug!("Initialising cache for '{query}'");
            populate_suggestions(context, prefix, namespace, filter)?
        };

        items.extend(entry.iter().cloned());
        cache.insert(query.clone(), Arc::new(entry));
    }

    Ok(())
}

fn populate_suggestions<F: Filter>(
    context: &CompletionContext<impl crate::AnalyzerHost>,
    prefix: Option<&str>,
    namespace: ImportNamespace,
    filter: F,
) -> Result<Vec<CompletionItem>, AnalyzerError> {
    let mut suggestions = Vec::new();

    match (prefix, namespace) {
        (None, ImportNamespace::Term) => {
            Suggested(Terms).collect_into(context, filter, &mut suggestions)?;
        }
        (None, ImportNamespace::Type) => {
            Suggested(Types).collect_into(context, filter, &mut suggestions)?;
        }
        (None, ImportNamespace::Class) => {
            Suggested(Classes).collect_into(context, filter, &mut suggestions)?;
        }
        (Some(prefix), ImportNamespace::Term) => {
            QualifiedSuggestions(Terms, prefix).collect_into(context, filter, &mut suggestions)?;
        }
        (Some(prefix), ImportNamespace::Type) => {
            QualifiedSuggestions(Types, prefix).collect_into(context, filter, &mut suggestions)?;
        }
        (Some(prefix), ImportNamespace::Class) => {
            QualifiedSuggestions(Classes, prefix).collect_into(
                context,
                filter,
                &mut suggestions,
            )?;
        }
    }

    Ok(suggestions)
}

#[derive(Clone, Copy)]
enum ImportNamespace {
    Term,
    Type,
    Class,
}

fn collect_entries<F>(
    items: &[CompletionItem],
    filter: &F,
    prefix: Option<&str>,
    context: &CompletionContext<impl crate::AnalyzerHost>,
    namespace: ImportNamespace,
) -> Vec<CompletionItem>
where
    F: Filter,
{
    let entries = items.iter().filter(|item| {
        if !filter.matches(&item.label) {
            return false;
        }
        if item.additional_text_edits.is_some() {
            let has_import = match namespace {
                ImportNamespace::Term => context.has_term_import(prefix, &item.label),
                ImportNamespace::Type => context.has_type_import(prefix, &item.label),
                ImportNamespace::Class => context.has_class_import(prefix, &item.label),
            };
            if has_import {
                return false;
            }
        }
        true
    });

    let entries = entries.cloned().map(|mut item| {
        let Some(range) = context.range else {
            return item;
        };
        if let Some(CompletionItemTextEdit::TextEdit(text_edit)) = &mut item.text_edit {
            text_edit.range = range;
        }
        item
    });

    entries.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &str, suggested: bool) -> CompletionItem {
        let additional_text_edits = suggested.then(Vec::new);
        CompletionItem { label: label.to_string(), additional_text_edits, ..Default::default() }
    }

    #[test]
    fn limited_items_keep_local_and_exact_prefix_matches() {
        let mut items = vec![];
        for index in 0..ITEM_LIMIT {
            items.push(item(&format!("fromSuggested{index}"), true));
        }
        items.push(item("fromLocalWithALongName", false));
        items.push(item("toFrom", false));
        items.push(item("from", true));
        items.push(item("aFromSuggested", true));

        assert_eq!(typed_word("import Data.Map (from"), "from");
        let limited = limit_items(items, typed_word("x = Map.from"));

        let labels: Vec<_> = limited.iter().map(|item| item.label.as_str()).collect();
        assert_eq!(limited.len(), ITEM_LIMIT);
        assert_eq!(labels[..3], ["fromLocalWithALongName", "toFrom", "from"]);
        assert!(!labels.contains(&"aFromSuggested"));
    }
}
