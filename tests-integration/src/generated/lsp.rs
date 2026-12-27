mod nominal;
pub mod render;

use std::fmt::Write;
use std::path::Path;

use building::QueryEngine;
use files::{FileId, Files};
use iris_analysis as analyzer;
use iris_analysis::completion::SuggestionsCache;
use iris_analysis::position::PositionEncoding;
use iris_analysis::{AnalyzerCapabilities, AnalyzerError, AnalyzerHost};
use itertools::Itertools;
use line_index::{LineIndex, TextSize};
use lsp_types::{
    BaseSymbolInformation, Code, CodeActionContext, CodeActionKind, CodeActionResponse,
    CodeActionTriggerKind, CompletionItemKind, CompletionList, CompletionResponse, Contents,
    Definition, DefinitionResponse, DocumentChange, DocumentHighlight, DocumentSymbolResponse,
    Edit, Location, Message, Position, PrepareRenameDefaultBehavior, PrepareRenamePlaceholder,
    PrepareRenameResult, Range, SemanticTokens, SymbolInformation, TextEdit, Uri, WorkspaceEdit,
    WorkspaceSymbolResponse,
};
use render::{TabledCompletionItem, TabledDetailedCompletionItem};
use similar::TextDiff;
use syntax::ast::AstNode;
use syntax::{SyntaxKind, TokenAtOffset, cst};
use tabled::Table;
use tabled::settings::{Padding, Style};

struct IntegrationAnalyzerHost<'a> {
    queries: &'a QueryEngine,
    files: &'a Files,
}

impl AnalyzerHost for IntegrationAnalyzerHost<'_> {
    type Queries = QueryEngine;

    fn queries(&self) -> &QueryEngine {
        self.queries
    }

    fn file_id(&self, uri: &str) -> Option<FileId> {
        self.files.id(uri)
    }

    fn file_uri(&self, file_id: FileId) -> Result<Option<Uri>, url::ParseError> {
        let uri = self.files.path(file_id);
        Uri::parse(&uri).map(Some)
    }

    fn source_files(&self) -> impl Iterator<Item = FileId> + '_ {
        self.files.iter_id()
    }

    fn is_editable(&self, _file_id: FileId) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy)]
enum CursorKind {
    GotoDefinition,
    Hover,
    HoverPlainText,
    Completion,
    CompletionCached,
    CompletionDocumentation,
    References,
    Rename,
    PrepareRename,
    DocumentHighlight,
    DocumentSymbols,
    CodeAction,
}

impl CursorKind {
    const CHARACTERS: &[char] = &['@', '$', '*', '^', '~', '+', '%', '/', '?', '!', '&', '.'];

    fn parse(text: &str) -> Option<CursorKind> {
        match text {
            "@" => Some(CursorKind::GotoDefinition),
            "$" => Some(CursorKind::Hover),
            "*" => Some(CursorKind::HoverPlainText),
            "^" => Some(CursorKind::Completion),
            "~" => Some(CursorKind::CompletionCached),
            "+" => Some(CursorKind::CompletionDocumentation),
            "%" => Some(CursorKind::References),
            "/" => Some(CursorKind::Rename),
            "?" => Some(CursorKind::PrepareRename),
            "&" => Some(CursorKind::DocumentHighlight),
            "!" => Some(CursorKind::DocumentSymbols),
            "." => Some(CursorKind::CodeAction),
            _ => None,
        }
    }

    fn valid(c: char) -> bool {
        CursorKind::CHARACTERS.contains(&c)
    }
}

fn cursor_marker_line(line: &str) -> bool {
    let Some(markers) = line.strip_prefix("--") else { return false };
    markers.chars().all(|character| character.is_whitespace() || CursorKind::valid(character))
}

enum Request {
    Cursor(Position, CursorKind),
    Diagnostics,
    SemanticTokens,
    WorkspaceSymbols(String),
    Nominal(String),
}

const DIAGNOSTICS_DIRECTIVE: &str = "-- diagnostics";
const SEMANTIC_TOKENS_DIRECTIVE: &str = "-- semantic tokens";
const WORKSPACE_SYMBOLS_DIRECTIVE: &str = "-- #";

fn extract_cursors(content: &str) -> Vec<(usize, Request)> {
    let line_index = LineIndex::new(content);
    let mut cursors = Vec::new();

    for (index, text) in content.match_indices(CursorKind::valid) {
        let line_col = line_index.line_col(TextSize::new(index as u32));
        let line_range = line_index.line(line_col.line).unwrap();
        if !cursor_marker_line(&content[line_range]) {
            continue;
        }

        let line = line_col.line - 1;
        let character = line_col.col;
        let position = Position::new(line, character);
        let Some(kind) = CursorKind::parse(text) else { continue };

        cursors.push((index, Request::Cursor(position, kind)));
    }

    cursors
}

fn extract_workspace_symbol_queries(content: &str) -> Vec<(usize, Request)> {
    let line_index = LineIndex::new(content);
    let mut queries = Vec::new();

    for (index, _) in content.match_indices(WORKSPACE_SYMBOLS_DIRECTIVE) {
        let line_col = line_index.line_col(TextSize::new(index as u32));
        let line_range = line_index.line(line_col.line).unwrap();
        let line = &content[line_range];
        if !line.starts_with(WORKSPACE_SYMBOLS_DIRECTIVE) {
            continue;
        }

        let query = line
            .strip_prefix(WORKSPACE_SYMBOLS_DIRECTIVE)
            .expect("line starts with workspace symbols directive")
            .trim()
            .to_string();

        queries.push((index, Request::WorkspaceSymbols(query)));
    }

    queries
}

fn extract_nominal_queries(content: &str) -> Vec<(usize, Request)> {
    let lines = content.match_indices(nominal::DIRECTIVE).filter_map(|(index, _)| {
        let line = content[index..].lines().next()?;
        let starts_line = index == 0 || content[..index].ends_with('\n');
        let query = line.strip_prefix(nominal::DIRECTIVE)?.trim().to_string();
        starts_line.then_some((index, Request::Nominal(query)))
    });
    lines.collect()
}

fn extract_semantic_tokens_requests(content: &str) -> Vec<(usize, Request)> {
    content
        .match_indices(SEMANTIC_TOKENS_DIRECTIVE)
        .map(|(index, _)| (index, Request::SemanticTokens))
        .collect()
}

fn extract_diagnostics_requests(content: &str) -> Vec<(usize, Request)> {
    content
        .match_indices(DIAGNOSTICS_DIRECTIVE)
        .map(|(index, _)| (index, Request::Diagnostics))
        .collect()
}

fn extract_requests(content: &str) -> Vec<Request> {
    let mut requests = extract_cursors(content);
    requests.extend(extract_diagnostics_requests(content));
    requests.extend(extract_semantic_tokens_requests(content));
    requests.extend(extract_workspace_symbol_queries(content));
    requests.extend(extract_nominal_queries(content));
    requests.sort_by_key(|(index, _)| *index);
    requests.into_iter().map(|(_, request)| request).collect()
}

pub fn report(engine: &QueryEngine, files: &Files, id: FileId, prim_directory: &Path) -> String {
    let uri = {
        let path = files.path(id);
        Uri::parse(&path).unwrap()
    };

    let content = engine.content(id).unwrap();
    let line_index = LineIndex::new(&content);
    let requests = extract_requests(&content);

    let mut suggestions_cache = SuggestionsCache::default();
    let mut symbols_cache = analyzer::symbols::WorkspaceSymbolsCache::default();
    let mut result = String::new();
    for (index, request) in requests.iter().enumerate() {
        let uri = uri.clone();

        if index > 0 {
            writeln!(result, "\n").unwrap();
        }

        match request {
            Request::Cursor(position, cursor) => {
                writeln!(result, "{cursor:#?} at {position:?}\n").unwrap();

                let line_0 = line_index.line(position.line);
                let line_1 = line_index.line(position.line + 1);
                if let Some((line_0, line_1)) = line_0.zip(line_1) {
                    let line_0 = &content[line_0];
                    let line_1 = &content[line_1];
                    writeln!(result, "```").unwrap();
                    write!(result, "{line_0}").unwrap();
                    write!(result, "{line_1}").unwrap();
                    writeln!(result, "```").unwrap();
                }
                writeln!(result).unwrap();

                if matches!(cursor, CursorKind::Completion | CursorKind::CompletionDocumentation) {
                    suggestions_cache = SuggestionsCache::default();
                }

                dispatch_cursor(
                    &mut result,
                    engine,
                    files,
                    &mut suggestions_cache,
                    *position,
                    *cursor,
                    uri,
                );
            }
            Request::WorkspaceSymbols(query) => {
                writeln!(result, "WorkspaceSymbols query {query:?}\n").unwrap();
                dispatch_workspace_symbols(&mut result, engine, files, &mut symbols_cache, query);
            }
            Request::Nominal(query) => {
                writeln!(result, "Nominal {query}\n").unwrap();
                nominal::dispatch(&mut result, engine, files, query);
            }
            Request::Diagnostics => {
                writeln!(result, "Diagnostics\n").unwrap();
                dispatch_diagnostics(&mut result, engine, files, id);
            }
            Request::SemanticTokens => {
                writeln!(result, "SemanticTokens\n").unwrap();
                dispatch_semantic_tokens(&mut result, engine, files, uri, &content);
            }
        }
    }

    redact_paths(result, prim_directory)
}

fn dispatch_diagnostics(result: &mut String, engine: &QueryEngine, files: &Files, file_id: FileId) {
    let encoding = PositionEncoding::Utf16;
    let host = IntegrationAnalyzerHost { queries: engine, files };
    let capabilities = AnalyzerCapabilities::default();
    let context = analyzer::AnalyzerContext::new(&host, encoding, capabilities);
    let collected = match analyzer::diagnostics::implementation(&context, file_id) {
        Ok(collected) => collected,
        Err(error) => {
            writeln!(result, "<error> {error}").unwrap();
            return;
        }
    };
    if collected.diagnostics.is_empty() {
        writeln!(result, "<empty>").unwrap();
        return;
    }

    for diagnostic in collected.diagnostics {
        let code = match diagnostic.code {
            Some(Code::Int(code)) => code.to_string(),
            Some(Code::String(code)) => code,
            None => "<no code>".to_owned(),
        };
        let source = diagnostic.source.as_deref().unwrap_or("<no source>");
        let message = match diagnostic.message {
            Message::String(message) => message,
            Message::MarkupContent(markup) => markup.value,
        };
        writeln!(result, "{} {source} [{code}] {message}", render_range(diagnostic.range)).unwrap();
    }
}

fn dispatch_semantic_tokens(
    result: &mut String,
    engine: &QueryEngine,
    files: &Files,
    uri: Uri,
    content: &str,
) {
    let encoding = PositionEncoding::Utf16;
    let host = IntegrationAnalyzerHost { queries: engine, files };
    let capabilities = AnalyzerCapabilities::default().with_change_annotations();
    let context = analyzer::AnalyzerContext::new(&host, encoding, capabilities);
    let response = analyzer::semantic_tokens::implementation(&context, uri);
    let Some(SemanticTokens { data, .. }) = answered(result, response) else {
        return;
    };

    let mut line = 0;
    let mut start = 0;
    let positions = analyzer::position::PositionConverter::new(content, encoding);
    for token in data {
        line += token.delta_line;
        start = if token.delta_line == 0 { start + token.delta_start } else { token.delta_start };

        let start_position = Position::new(line, start);
        let end_position = Position::new(line, start + token.length);
        let token_text = positions
            .protocol_position_to_utf8(start_position)
            .zip(positions.protocol_position_to_utf8(end_position))
            .and_then(|(start, end)| {
                let start = positions.utf8_position_to_offset(start)?;
                let end = positions.utf8_position_to_offset(end)?;
                content.get(usize::from(start)..usize::from(end))
            })
            .unwrap_or("<invalid range>");

        let token_type = &analyzer::semantic_tokens::TOKEN_TYPES[token.token_type as usize];
        let modifiers = analyzer::semantic_tokens::TOKEN_MODIFIERS
            .iter()
            .enumerate()
            .filter_map(|(index, modifier)| {
                let bit = 1 << index;
                (token.token_modifiers_bitset & bit != 0).then(|| modifier.as_str())
            })
            .join(", ");
        let modifiers =
            if modifiers.is_empty() { String::new() } else { format!(" [{modifiers}]") };

        writeln!(
            result,
            "{line}:{start}..{} {}{modifiers} {token_text:?}",
            start + token.length,
            token_type.as_str(),
        )
        .unwrap();
    }
}

fn render_location(location: Location) -> String {
    format!(
        "{} @ {}:{}..{}:{}",
        location.uri,
        location.range.start.line,
        location.range.start.character,
        location.range.end.line,
        location.range.end.character,
    )
}

fn render_range(range: Range) -> String {
    format!(
        "{}:{}..{}:{}",
        range.start.line, range.start.character, range.end.line, range.end.character,
    )
}

fn render_text_edit(edit: TextEdit) -> String {
    format!(
        "{}:{}..{}:{} => {:?}",
        edit.range.start.line,
        edit.range.start.character,
        edit.range.end.line,
        edit.range.end.character,
        edit.new_text,
    )
}

fn render_workspace_edit(edit: WorkspaceEdit) -> Vec<String> {
    let mut result = Vec::new();

    if let Some(changes) = edit.changes {
        for edits in changes.into_values() {
            result.extend(edits.into_iter().map(render_text_edit));
        }
    }

    result.sort();
    result
}

fn assert_rename_annotations(edit: &WorkspaceEdit) {
    let Some(annotations) = edit.change_annotations.as_ref() else { return };
    assert!(edit.changes.is_none(), "annotated rename edits must not also use changes");
    assert!(!annotations.is_empty(), "annotated rename edits must define an annotation");
    assert!(
        annotations.values().all(|annotation| annotation.needs_confirmation == Some(true)),
        "rename change annotations must require confirmation"
    );

    let Some(documents) = edit.document_changes.as_ref() else {
        panic!("annotated rename edits must use text document edits");
    };
    assert!(!documents.is_empty(), "annotated rename edits must edit a document");
    for document in documents {
        let DocumentChange::TextDocumentEdit(document) = document else {
            panic!("annotated rename edits must use text document edits");
        };
        assert!(!document.edits.is_empty(), "annotated rename documents must contain an edit");
        for edit in &document.edits {
            let Edit::AnnotatedTextEdit(edit) = edit else {
                panic!("every edit in an annotated rename must reference an annotation");
            };
            assert!(
                annotations.contains_key(&edit.annotation_id),
                "annotated rename edit references an unknown annotation"
            );
        }
    }
}

fn render_rename_edit(edit: WorkspaceEdit, files: &Files, encoding: PositionEncoding) -> String {
    assert_rename_annotations(&edit);
    let annotation = edit.change_annotations.and_then(|annotations| {
        annotations.into_values().next().map(|annotation| {
            let confirmation = if annotation.needs_confirmation == Some(true) {
                " (confirmation required)"
            } else {
                ""
            };
            format!("{}{}", annotation.label, confirmation)
        })
    });

    let changes = if let Some(changes) = edit.changes {
        changes
    } else if let Some(documents) = edit.document_changes {
        let documents = documents.into_iter().map(|document| {
            let DocumentChange::TextDocumentEdit(document) = document else {
                panic!("rename edits must only contain text document edits");
            };
            let edits = document.edits.into_iter().map(|edit| match edit {
                Edit::TextEdit(edit) => edit,
                Edit::AnnotatedTextEdit(edit) => edit.text_edit,
                Edit::SnippetTextEdit(_) => panic!("rename edits must not contain snippets"),
            });
            let edits = edits.collect();
            (document.text_document.text_document_identifier.uri, edits)
        });
        documents.collect()
    } else {
        return String::new();
    };

    let mut changes = changes.into_iter().collect::<Vec<_>>();
    changes.sort_by(|(left, _), (right, _)| left.as_str().cmp(right.as_str()));

    let mut rendered = changes.into_iter().map(|(uri, edits)| {
        let file_id = files.id(uri.as_str()).expect("rename edit references a loaded file");
        let content = files.content(file_id);
        let changed = apply_text_edits(&content, edits, encoding);
        let file_name = uri
            .to_file_path()
            .ok()
            .and_then(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()))
            .unwrap_or_else(|| uri.to_string());

        let diff = TextDiff::from_lines(content.as_ref(), changed.as_str());
        let diff = diff.unified_diff().header(&file_name, &file_name).to_string();
        let mut diff = diff.lines().map(|line| if line == " " { "" } else { line });
        let diff = diff.join("\n");

        format!("```diff\n{diff}\n```")
    });

    let rendered = rendered.join("\n\n");
    if let Some(annotation) = annotation { format!("{annotation}\n\n{rendered}") } else { rendered }
}

fn apply_text_edits(content: &str, edits: Vec<TextEdit>, encoding: PositionEncoding) -> String {
    let positions = analyzer::position::PositionConverter::new(content, encoding);
    let edits = edits.into_iter().map(|edit| {
        let start = positions
            .protocol_position_to_utf8(edit.range.start)
            .and_then(|position| positions.utf8_position_to_offset(position))
            .expect("rename edit starts at a valid source position");
        let end = positions
            .protocol_position_to_utf8(edit.range.end)
            .and_then(|position| positions.utf8_position_to_offset(position))
            .expect("rename edit ends at a valid source position");

        (usize::from(start), usize::from(end), edit.new_text)
    });
    let mut edits = edits.collect::<Vec<_>>();
    edits.sort_by_key(|(start, end, _)| (*start, *end));

    let mut result = String::with_capacity(content.len());
    let mut cursor = 0;

    for (start, end, new_text) in edits {
        assert!(cursor <= start, "rename edits must not overlap");
        result.push_str(&content[cursor..start]);
        result.push_str(&new_text);
        cursor = end;
    }

    result.push_str(&content[cursor..]);
    result
}

fn render_code_action_response(response: Vec<CodeActionResponse>) -> String {
    let mut result = Vec::new();

    for action in response {
        match action {
            CodeActionResponse::CodeAction(action) => {
                let kind = action.kind.as_ref().map(CodeActionKind::as_str).unwrap_or("<none>");

                if let Some(edit) = action.edit {
                    let edits = render_workspace_edit(edit);
                    if edits.is_empty() {
                        result.push(format!("{} [{kind}] <no edit>", action.title));
                    } else {
                        for edit in edits {
                            result.push(format!("{} [{kind}] {edit}", action.title));
                        }
                    }
                } else {
                    result.push(format!("{} [{kind}] <no edit>", action.title));
                }
            }
            CodeActionResponse::Command(command) => {
                result.push(format!("{} [command:{}]", command.title, command.command));
            }
        }
    }

    if result.is_empty() { "<empty>".to_string() } else { result.join("\n") }
}

fn dispatch_cursor(
    result: &mut String,
    engine: &QueryEngine,
    files: &Files,
    cache: &mut SuggestionsCache,
    position: Position,
    cursor: CursorKind,
    uri: Uri,
) {
    let encoding = PositionEncoding::Utf16;
    let host = IntegrationAnalyzerHost { queries: engine, files };
    let mut capabilities = AnalyzerCapabilities::default().with_change_annotations();
    if matches!(cursor, CursorKind::Hover) {
        capabilities = capabilities.with_markdown_hover();
    }
    let context = analyzer::AnalyzerContext::new(&host, encoding, capabilities);

    match cursor {
        CursorKind::GotoDefinition => {
            let response = analyzer::definition::implementation(&context, uri, position);
            if let Some(response) = answered(result, response) {
                match response {
                    DefinitionResponse::Definition(Definition::Location(location)) => {
                        let location = render_location(location);
                        writeln!(result, "{location}").unwrap();
                    }
                    DefinitionResponse::Definition(Definition::LocationList(location)) => {
                        let location = location.into_iter().map(render_location).join("\n");
                        writeln!(result, "{location}").unwrap();
                    }
                    DefinitionResponse::DefinitionLinkList(_) => (),
                }
            }
        }
        CursorKind::Hover | CursorKind::HoverPlainText => {
            let file_id = host.file_id(uri.as_str()).expect("hover URI references a loaded file");
            let content = engine.content(file_id).unwrap();
            let positions = analyzer::position::PositionConverter::new(&content, encoding);
            let response = analyzer::hover::implementation(&context, uri, position);
            if let Some(response) = answered(result, response) {
                let range = response.range.and_then(|range| {
                    positions
                        .protocol_position_to_utf8(range.start)
                        .zip(positions.protocol_position_to_utf8(range.end))
                        .and_then(|(start, end)| {
                            let start = positions.utf8_position_to_offset(start)?;
                            let end = positions.utf8_position_to_offset(end)?;
                            content.get(usize::from(start)..usize::from(end))
                        })
                });
                if let Some(range) = range {
                    writeln!(result, "Range: {range:?}\n").unwrap();
                } else {
                    writeln!(result, "Range: <none>\n").unwrap();
                }

                match response.contents {
                    Contents::MarkupContent(markup) => {
                        let expected = if matches!(cursor, CursorKind::Hover) {
                            lsp_types::MarkupKind::Markdown
                        } else {
                            lsp_types::MarkupKind::PlainText
                        };
                        assert_eq!(markup.kind, expected);
                        if markup.value.is_empty() {
                            writeln!(result, "<empty>").unwrap();
                        } else {
                            writeln!(result, "{}", markup.value).unwrap();
                        }
                    }
                    _ => panic!("hover must use MarkupContent"),
                }
            }
        }
        CursorKind::CodeAction => {
            let range = Range::new(position, position);
            let action_context = CodeActionContext {
                diagnostics: Vec::new(),
                only: Some(vec![CodeActionKind::QuickFix]),
                trigger_kind: Some(CodeActionTriggerKind::Invoked),
            };

            let response =
                analyzer::code_action::implementation(&context, uri, range, action_context);
            if let Some(response) = answered(result, response) {
                writeln!(result, "{}", render_code_action_response(response)).unwrap();
            }
        }
        CursorKind::Completion
        | CursorKind::CompletionCached
        | CursorKind::CompletionDocumentation => {
            let response = analyzer::completion::implementation(&context, cache, uri, position);
            if let Some(response) = answered(result, response) {
                match response {
                    CompletionResponse::CompletionItemList(items)
                    | CompletionResponse::CompletionList(CompletionList { items, .. }) => {
                        let items = items.into_iter().map(|item| {
                            match analyzer::completion::resolve::implementation(engine, item) {
                                Ok(item) | Err((AnalyzerError::NonFatal, item)) => item,
                                Err((error, item)) => {
                                    panic!("failed to resolve completion {}: {error}", item.label)
                                }
                            }
                        });
                        let items = items.collect_vec();

                        if matches!(cursor, CursorKind::CompletionDocumentation) {
                            for item in items.into_iter().sorted_by(|a, b| a.label.cmp(&b.label)) {
                                let docs = serde_json::to_string(&item.documentation).unwrap();
                                writeln!(result, "{}: {docs}", item.label).unwrap();
                            }
                            return;
                        }

                        let has_values =
                            items.iter().any(|item| item.kind == Some(CompletionItemKind::Value));

                        let mut table = if has_values {
                            let items: Vec<TabledDetailedCompletionItem> =
                                items.into_iter().map(TabledDetailedCompletionItem::from).collect();
                            Table::new(items)
                        } else {
                            let items: Vec<TabledCompletionItem> =
                                items.into_iter().map(TabledCompletionItem::from).collect();
                            Table::new(items)
                        };
                        table.with(Style::modern_rounded());
                        table.with(Padding::new(2, 2, 0, 0));

                        writeln!(result, "{table}").unwrap();
                    }
                }
            }
        }
        CursorKind::DocumentSymbols => {
            let response = analyzer::symbols::document(&context, uri);
            if let Some(response) = answered(result, response) {
                writeln!(result, "{}", render_document_symbols_response(response)).unwrap();
            }
        }
        CursorKind::References => {
            let cache = &mut analyzer::references::ImportersCache::default();
            let response = analyzer::references::implementation(&context, cache, uri, position);
            if let Some(location) = answered(result, response) {
                let location = location.into_iter().map(render_location).join("\n");
                writeln!(result, "{location}").unwrap();
            }
        }
        CursorKind::Rename => {
            let Some(new_name) = rename_target_name(engine, files, uri.clone(), position, encoding)
            else {
                writeln!(result, "<empty>").unwrap();
                return;
            };
            let cache = &mut analyzer::references::ImportersCache::default();
            let response = analyzer::rename::implementation(
                &context,
                cache,
                uri.clone(),
                position,
                new_name.clone(),
            );
            if let Some(edit) = answered(result, response) {
                let annotated = edit.change_annotations.is_some();
                let edit = render_rename_edit(edit, files, encoding);
                writeln!(result, "{edit}").unwrap();
                if annotated {
                    let context = analyzer::AnalyzerContext::new(
                        &host,
                        encoding,
                        AnalyzerCapabilities::default(),
                    );
                    let response =
                        analyzer::rename::implementation(&context, cache, uri, position, new_name);
                    if let Err(error) = response {
                        writeln!(result, "\nWithout change annotations: {error}").unwrap();
                    }
                }
            }
        }
        CursorKind::PrepareRename => {
            let response = analyzer::rename::prepare(&context, uri, position);
            match answered(result, response) {
                Some(PrepareRenameResult::Range(range)) => {
                    writeln!(result, "{}", render_range(range)).unwrap();
                }
                Some(PrepareRenameResult::PrepareRenamePlaceholder(PrepareRenamePlaceholder {
                    range,
                    placeholder,
                })) => {
                    writeln!(result, "{} {placeholder}", render_range(range)).unwrap();
                }
                Some(PrepareRenameResult::PrepareRenameDefaultBehavior(
                    PrepareRenameDefaultBehavior { default_behavior },
                )) => {
                    writeln!(result, "default behavior: {default_behavior}").unwrap();
                }
                None => {}
            }
        }
        CursorKind::DocumentHighlight => {
            let render_highlight = |h: DocumentHighlight| -> String {
                format!(
                    "{}:{}..{}:{}",
                    h.range.start.line,
                    h.range.start.character,
                    h.range.end.line,
                    h.range.end.character
                )
            };

            let response = analyzer::document_highlight::implementation(&context, uri, position);
            if let Some(highlights) = answered(result, response) {
                let highlights = highlights.into_iter().map(render_highlight).join("\n");
                writeln!(result, "{highlights}").unwrap();
            }
        }
    }
}

fn answered<T>(result: &mut String, response: Result<Option<T>, AnalyzerError>) -> Option<T> {
    match response {
        Ok(Some(response)) => Some(response),
        Ok(None) | Err(AnalyzerError::NonFatal) => {
            writeln!(result, "<empty>").unwrap();
            None
        }
        Err(error) => {
            writeln!(result, "<error> {error}").unwrap();
            None
        }
    }
}

fn rename_target_name(
    engine: &QueryEngine,
    files: &Files,
    uri: Uri,
    position: Position,
    encoding: PositionEncoding,
) -> Option<String> {
    let file_id = files.id(uri.as_str())?;
    let content = engine.content(file_id).ok()?;
    let positions = analyzer::position::PositionConverter::new(&content, encoding);
    let position = positions.protocol_position_to_utf8(position)?;
    let offset = positions.utf8_position_to_offset(position)?;
    let (parsed, _) = engine.parsed(file_id).ok()?;
    let root = parsed.syntax_node();
    let token = match root.token_at_offset(offset) {
        TokenAtOffset::None => return None,
        TokenAtOffset::Single(token) => token,
        TokenAtOffset::Between(_, right) => right,
    };

    if token.parent().kind() == SyntaxKind::Qualifier {
        return Some("Renamed".to_string());
    }
    if token.parent_ancestors().any(|node| cst::RecordPun::can_cast(node.kind())) {
        return Some("renamed".to_string());
    }

    match token.kind() {
        SyntaxKind::LOWER => Some("renamed".to_string()),
        SyntaxKind::UPPER => Some("Renamed".to_string()),
        SyntaxKind::OPERATOR
        | SyntaxKind::OPERATOR_NAME
        | SyntaxKind::COLON
        | SyntaxKind::DOUBLE_PERIOD
        | SyntaxKind::DOUBLE_PERIOD_OPERATOR_NAME
        | SyntaxKind::MINUS
        | SyntaxKind::LEFT_THICK_ARROW => Some("<~>".to_string()),
        _ => None,
    }
}

fn dispatch_workspace_symbols(
    result: &mut String,
    engine: &QueryEngine,
    files: &Files,
    cache: &mut analyzer::symbols::WorkspaceSymbolsCache,
    query: &str,
) {
    let encoding = PositionEncoding::Utf16;
    let host = IntegrationAnalyzerHost { queries: engine, files };
    let capabilities = AnalyzerCapabilities::default().with_change_annotations();
    let context = analyzer::AnalyzerContext::new(&host, encoding, capabilities);

    match analyzer::symbols::workspace(&context, cache, query) {
        Ok(Some(WorkspaceSymbolResponse::SymbolInformationList(symbols))) => {
            let mut lines = symbols
                .into_iter()
                .map(|symbol| {
                    let location = render_location(symbol.location);
                    let BaseSymbolInformation { name, kind, .. } = symbol.base_symbol_information;
                    format!("{name} {kind:?} {location}")
                })
                .collect_vec();

            if lines.is_empty() {
                writeln!(result, "<empty>").unwrap();
            } else {
                lines.sort();
                writeln!(result, "{}", lines.join("\n")).unwrap();
            }
        }
        Ok(Some(_)) => {
            writeln!(result, "<unsupported>").unwrap();
        }
        Ok(None) | Err(AnalyzerError::NonFatal) => {
            writeln!(result, "<none>").unwrap();
        }
        Err(error) => {
            writeln!(result, "<error> {error}").unwrap();
        }
    }
}

fn render_document_symbols_response(response: DocumentSymbolResponse) -> String {
    match response {
        DocumentSymbolResponse::SymbolInformationList(symbols) => {
            if symbols.is_empty() {
                "<empty>".into()
            } else {
                symbols.into_iter().map(render_symbol_information).join("\n")
            }
        }
        DocumentSymbolResponse::DocumentSymbolList(_) => "<nested>".into(),
    }
}

fn render_symbol_information(symbol: SymbolInformation) -> String {
    let SymbolInformation { base_symbol_information, location, .. } = symbol;
    let BaseSymbolInformation { name, kind, .. } = base_symbol_information;
    format!(
        "{name} :: {kind:?} @ {}:{}..{}:{}",
        location.range.start.line,
        location.range.start.character,
        location.range.end.line,
        location.range.end.character,
    )
}

fn redact_paths(mut result: String, prim_directory: &Path) -> String {
    let manifest_directory = env!("CARGO_MANIFEST_DIR");

    let manifest_directory_url = url::Url::from_file_path(manifest_directory).unwrap();
    let prim_directory_url = url::Url::from_file_path(prim_directory).unwrap();

    for (url, redacted) in [
        (manifest_directory_url, "file:///tests-integration"),
        (prim_directory_url, "file:///temporary-directory"),
    ] {
        let uri = url.to_string();
        result = result.replace(&uri, redacted);
    }

    result
}
