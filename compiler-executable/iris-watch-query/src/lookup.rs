//! The queries themselves, over a snapshot of the engine.

use std::path::Path;

use files::FileId;
use iris_analysis::nominal::{self, NamedItem, QualifiedName};
use iris_analysis::position::PositionEncoding;
use iris_analysis::refactor::{let_signatures, stylex_class_name};
use iris_analysis::references::ImportersCache;
use iris_analysis::{
    AnalyzerCapabilities, AnalyzerContext, AnalyzerError, AnalyzerHost, type_search,
};
use iris_build::SourceKind;
use iris_diagnostics::Severity;
use iris_watch_server::protocol::{InstanceSearch, Namespace, RefactorKind};
use lsp_types::{Location, Uri};
use url::Url;

use crate::{
    BuildState, Declaration, DeclarationsAnswer, Dependent, DependentsAnswer, DiagnosticEntry,
    DiagnosticSeverity, DiagnosticsAnswer, InstanceEntry, InstancesAnswer, JavascriptAnswer,
    LocationsAnswer, QueryContext, QueryFailure, RefactorAnswer, RefactorEdit, RefactorFile,
    RefactorSkipped, SearchAnswer, SearchResult, SourceLocation, TypeSearchAnswer,
    TypeSearchResult, sha256_hex,
};

pub(crate) fn signature(
    context: &QueryContext,
    name: &str,
    namespace: Option<Namespace>,
) -> Result<DeclarationsAnswer, QueryFailure> {
    let items = named_items(context, name, namespace)?;
    let declarations = items.into_iter().map(|item| declaration(context, item));
    let declarations = declarations.collect::<Result<Vec<_>, _>>()?;
    Ok(DeclarationsAnswer { declarations })
}

pub(crate) fn module(
    context: &QueryContext,
    name: &str,
) -> Result<DeclarationsAnswer, QueryFailure> {
    let file_id = module_file(context, name)?;
    let resolved = context.engine.resolved(file_id)?;
    let exports = &resolved.exports;
    let mut items = exports
        .iter_types()
        .chain(exports.iter_classes())
        .map(|(name, file_id, type_id)| (name, NamedItem::Type(file_id, type_id)))
        .collect::<Vec<_>>();
    let mut terms = exports
        .iter_terms()
        .map(|(name, file_id, term_id)| (name, NamedItem::Term(file_id, term_id)))
        .collect::<Vec<_>>();
    items.sort_by_key(|(name, _)| *name);
    terms.sort_by_key(|(name, _)| *name);
    let declarations = items.into_iter().chain(terms).map(|(_, item)| declaration(context, item));
    let declarations = declarations.collect::<Result<Vec<_>, _>>()?;
    Ok(DeclarationsAnswer { declarations })
}

pub(crate) fn definition(
    context: &QueryContext,
    name: &str,
    namespace: Option<Namespace>,
) -> Result<LocationsAnswer, QueryFailure> {
    let items = named_items(context, name, namespace)?;
    let host = WatchHost { context };
    let analyzer =
        AnalyzerContext::new(&host, PositionEncoding::Utf32, AnalyzerCapabilities::default());
    let locations = items.into_iter().map(|item| {
        let location = nominal::definition(&analyzer, item)?;
        Ok::<_, AnalyzerError>(source_location(context, &location))
    });
    let locations = locations.collect::<Result<Vec<_>, _>>()?;
    Ok(LocationsAnswer { locations })
}

pub(crate) fn references(
    context: &QueryContext,
    name: &str,
    namespace: Option<Namespace>,
) -> Result<LocationsAnswer, QueryFailure> {
    let items = named_items(context, name, namespace)?;
    let host = WatchHost { context };
    let analyzer =
        AnalyzerContext::new(&host, PositionEncoding::Utf32, AnalyzerCapabilities::default());

    let mut locations = Vec::new();
    let mut fallback = ImportersCache::default();
    for item in items {
        let references = match context.build {
            BuildState::Failed { .. } => nominal::references(&analyzer, &mut fallback, item)?,
            _ => nominal::references(&analyzer, &mut *context.caches.importers.lock(), item)?,
        };
        locations.extend(references.iter().map(|location| source_location(context, location)));
    }

    locations.sort();
    locations.dedup();
    Ok(LocationsAnswer { locations })
}

pub(crate) fn dependents(
    context: &QueryContext,
    name: &str,
) -> Result<DependentsAnswer, QueryFailure> {
    let target = module_file(context, name)?;
    let host = WatchHost { context };
    let analyzer =
        AnalyzerContext::new(&host, PositionEncoding::Utf32, AnalyzerCapabilities::default());

    let found = nominal::dependents(&analyzer, &mut context.caches.importers.lock(), target)?;
    let dependents = found.into_iter().map(|dependent| {
        let through = dependent.through.map(|through| module_name(context, through)).transpose()?;
        let module = module_name(context, dependent.file_id)?;
        let path = display_path(context, dependent.file_id);
        Ok::<_, QueryFailure>(Dependent { module, path, through })
    });
    let mut dependents = dependents.collect::<Result<Vec<_>, _>>()?;
    dependents.sort_by(|left, right| {
        let left = (left.through.is_some(), &left.module);
        left.cmp(&(right.through.is_some(), &right.module))
    });
    Ok(DependentsAnswer { dependents })
}

pub(crate) fn instances(
    context: &QueryContext,
    name: &str,
    search: InstanceSearch,
) -> Result<InstancesAnswer, QueryFailure> {
    let items = named_items(context, name, Some(Namespace::Type))?;
    let Some(&NamedItem::Type(file_id, type_id)) = items.first() else {
        unreachable!("invariant violated: the type namespace holds only types and classes");
    };
    let target = (file_id, type_id);
    match (search, nominal::is_class(&context.engine, target)?) {
        (InstanceSearch::Class, false) => {
            let message = format!("`{name}` is not a class; see `instances type {name}`");
            return Err(QueryFailure::Failed(message));
        }
        (InstanceSearch::Type, true) => {
            let message = format!("`{name}` is a class; see `instances class {name}`");
            return Err(QueryFailure::Failed(message));
        }
        (InstanceSearch::Class, true) | (InstanceSearch::Type, false) => {}
    }
    let search = match search {
        InstanceSearch::Class => nominal::InstanceSearch::OfClass,
        InstanceSearch::Type => nominal::InstanceSearch::MentioningType,
    };
    let host = WatchHost { context };
    let analyzer =
        AnalyzerContext::new(&host, PositionEncoding::Utf32, AnalyzerCapabilities::default());
    let found = nominal::instances(&analyzer, target, search)?;
    let instances = found.into_iter().map(|instance| {
        let location = source_location(context, &instance.location);
        InstanceEntry { location, head: instance.head }
    });
    let mut instances = instances.collect::<Vec<_>>();
    instances.sort_by(|left, right| left.location.cmp(&right.location));
    Ok(InstancesAnswer { instances })
}

/// How many results `search` answers with signatures; the rest are only counted.
const SEARCH_RESULTS: usize = 50;

pub(crate) fn search(context: &QueryContext, pattern: &str) -> Result<SearchAnswer, QueryFailure> {
    let host = WatchHost { context };
    let analyzer =
        AnalyzerContext::new(&host, PositionEncoding::Utf32, AnalyzerCapabilities::default());

    let symbols = nominal::search(&analyzer, &mut context.caches.symbols.lock(), pattern)?;
    let found = nominal::ranked(&symbols);
    let matches = found.len();

    let results = found.into_iter().take(SEARCH_RESULTS).map(|found| {
        let name = format!("{}.{}", found.module, found.name);
        search_result(context, found.item, name)
    });
    let results = results.collect::<Result<Vec<_>, _>>()?;
    Ok(SearchAnswer { results, matches })
}

pub(crate) fn search_type(
    context: &QueryContext,
    signature: &str,
) -> Result<TypeSearchAnswer, QueryFailure> {
    let found = type_search::search(&context.engine, context.files.keys().copied(), signature)?;
    let matches = found.len();
    let results = found.into_iter().take(SEARCH_RESULTS).map(|found| {
        let declaration = search_result(context, found.item, found.name)?;
        let rank = found.rank.as_str().to_string();
        Ok::<_, QueryFailure>(TypeSearchResult { declaration, rank })
    });
    let results = results.collect::<Result<Vec<_>, _>>()?;
    Ok(TypeSearchAnswer { results, matches })
}

fn search_result(
    context: &QueryContext,
    item: NamedItem,
    name: String,
) -> Result<SearchResult, QueryFailure> {
    let signature = nominal::signature_on_one_line(&context.engine, item, &name)?;
    Ok(SearchResult { name, signature })
}

pub(crate) fn diagnostics(
    context: &QueryContext,
    name: Option<&str>,
) -> Result<DiagnosticsAnswer, QueryFailure> {
    let files = match name {
        Some(name) => vec![module_file(context, name)?],
        None => {
            let files = context.files.iter();
            let project = files.filter(|(_, file)| file.kind == SourceKind::Project);
            project.map(|(file_id, _)| *file_id).collect()
        }
    };
    let collections = iris_diagnostics::collect_diagnostics(&context.engine, &files)?;
    let mut diagnostics = Vec::new();
    for collection in collections {
        let content = context.engine.content(collection.file_id)?;
        let path = display_path(context, collection.file_id);
        for diagnostic in collection.diagnostics() {
            let (line, column) = line_column(&content, diagnostic.span.start as usize);
            let severity = match diagnostic.severity {
                Severity::Error => DiagnosticSeverity::Error,
                Severity::Warning => DiagnosticSeverity::Warning,
            };
            diagnostics.push(DiagnosticEntry {
                location: SourceLocation { path: String::clone(&path), line, column },
                severity,
                code: diagnostic.code.to_string(),
                message: String::clone(&diagnostic.message),
            });
        }
    }
    Ok(DiagnosticsAnswer { diagnostics })
}

pub(crate) fn javascript(
    context: &QueryContext,
    name: &str,
) -> Result<JavascriptAnswer, QueryFailure> {
    let file_id = module_file(context, name)?;
    let reason = match &context.build {
        BuildState::Succeeded => None,
        BuildState::Diagnostics => Some("some module has errors".to_string()),
        BuildState::NoInputs => Some("the project has no sources".to_string()),
        BuildState::Failed { message } => Some(format!("the rebuild failed: {message}")),
    };
    if let Some(reason) = reason {
        return Err(QueryFailure::Failed(format!(
            "the latest rebuild did not write output/ because {reason}; see `iris watch query wait`"
        )));
    }
    match context.engine.javascript(file_id)? {
        Ok(module) => Ok(JavascriptAnswer {
            source: module.files().index_source().to_string(),
            stylex_theme_source: module.files().stylex_theme_source().map(str::to_string),
        }),
        Err(_) => Err(QueryFailure::Failed(format!("no JavaScript was generated for {name}"))),
    }
}

pub(crate) fn refactor(
    context: &QueryContext,
    refactor: RefactorKind,
    module: Option<&str>,
) -> Result<RefactorAnswer, QueryFailure> {
    let target_files = match module {
        Some(name) => {
            let file_id = module_file(context, name)?;
            let is_editable = context.files.get(&file_id).is_some_and(|file| file.editable);
            if !is_editable {
                return Err(QueryFailure::Failed(format!(
                    "module {name} is not an editable project source file"
                )));
            }
            vec![file_id]
        }
        None => {
            let mut project_files = context
                .files
                .iter()
                .filter(|(_, file)| file.editable)
                .map(|(&file_id, file)| (relative(context, &file.path), file_id))
                .collect::<Vec<_>>();
            project_files.sort_by(|(left_path, _), (right_path, _)| left_path.cmp(right_path));
            project_files.into_iter().map(|(_, file_id)| file_id).collect()
        }
    };

    let plan = match refactor {
        RefactorKind::LetSignatures => {
            let_signatures::add_let_signatures(&context.engine, target_files)?
        }
        RefactorKind::StyleXClassName => {
            stylex_class_name::rewrite_stylex_class_names(&context.engine, target_files)?
        }
    };

    let mut files = Vec::with_capacity(plan.files.len());
    for file_plan in plan.files {
        let content = context.engine.content(file_plan.file_id)?;
        let path = display_path(context, file_plan.file_id);
        let sha256 = sha256_hex(&content);
        let edits = file_plan.edits.into_iter().map(|edit| {
            let (line, column) = line_column(&content, edit.start_byte);
            RefactorEdit {
                start_byte: edit.start_byte,
                end_byte: edit.end_byte,
                line,
                column,
                new_text: edit.new_text,
            }
        });
        let edits = edits.collect();
        files.push(RefactorFile {
            path,
            sha256,
            edits,
            signatures_added: file_plan.signatures_added,
            calls_rewritten: file_plan.calls_rewritten,
            imports_added: file_plan.imports_added,
            imports_updated: file_plan.imports_updated,
        });
    }

    let mut skipped = Vec::with_capacity(plan.skipped.len());
    for entry in plan.skipped {
        let content = context.engine.content(entry.file_id)?;
        let path = display_path(context, entry.file_id);
        let (line, column) = line_column(&content, entry.offset);
        skipped.push(RefactorSkipped {
            location: SourceLocation { path, line, column },
            name: entry.name,
            reason: entry.reason.as_str().to_string(),
            detail: entry.detail,
        });
    }

    Ok(RefactorAnswer { files, skipped })
}

/// The item's signature and documentation. An item checking rejected is still listed, marked
/// unchecked, so that an answer never looks complete when it is not.
fn declaration(context: &QueryContext, item: NamedItem) -> Result<Declaration, QueryFailure> {
    let signature = match nominal::signature(&context.engine, item)? {
        Some(signature) => signature,
        None => format!("{} :: <unchecked>", nominal::name(&context.engine, item)?),
    };
    let documentation = nominal::documentation(&context.engine, item)?;
    Ok(Declaration { signature, documentation })
}

/// The value and the type or class that a qualified name such as `Data.Maybe.Maybe` denotes, or
/// only those in `namespace`.
fn named_items(
    context: &QueryContext,
    name: &str,
    namespace: Option<Namespace>,
) -> Result<Vec<NamedItem>, QueryFailure> {
    let Some(qualified) = nominal::split_qualified_name(&context.engine, name) else {
        let message = format!("`{name}` is not a qualified name of a loaded module's item");
        return Err(QueryFailure::Failed(message));
    };
    let items = nominal::lookup(&context.engine, qualified.module_file, qualified.item)?;
    let items = items.into_iter().filter(|named| match (namespace, named) {
        (None, _) => true,
        (Some(Namespace::Value), NamedItem::Term(..)) => true,
        (Some(Namespace::Type), NamedItem::Type(..)) => true,
        (Some(_), _) => false,
    });
    let items = items.collect::<Vec<_>>();
    if items.is_empty() {
        let kind = match namespace {
            None => "item",
            Some(Namespace::Value) => "value",
            Some(Namespace::Type) => "type or class",
        };
        let QualifiedName { module, item, .. } = qualified;
        return Err(QueryFailure::Failed(format!("module {module} has no {kind} named `{item}`")));
    }
    Ok(items)
}

fn module_file(context: &QueryContext, name: &str) -> Result<FileId, QueryFailure> {
    context
        .engine
        .module_file(name)
        .ok_or_else(|| QueryFailure::Failed(format!("no loaded module is named {name}")))
}

fn module_name(context: &QueryContext, file_id: FileId) -> Result<String, QueryFailure> {
    let name = nominal::module_name(&context.engine, file_id)?;
    Ok(name.unwrap_or_else(|| display_path(context, file_id)))
}

fn source_location(context: &QueryContext, location: &Location) -> SourceLocation {
    let path = Url::parse(location.uri.as_str()).ok().and_then(|url| url.to_file_path().ok());
    let path =
        path.map_or_else(|| location.uri.as_str().to_string(), |path| relative(context, &path));
    let line = location.range.start.line as usize + 1;
    let column = location.range.start.character as usize + 1;
    SourceLocation { path, line, column }
}

fn display_path(context: &QueryContext, file_id: FileId) -> String {
    let file = context.files.get(&file_id);
    file.map_or_else(|| "<unknown>".to_string(), |file| relative(context, &file.path))
}

/// The path relative to the project root when inside it, with forward slashes on every platform
/// as in the build's diagnostics.
fn relative(context: &QueryContext, path: &Path) -> String {
    let path = path.strip_prefix(&context.root).unwrap_or(path);
    path.to_string_lossy().replace('\\', "/")
}

/// The 1-based line and character column of a byte offset.
fn line_column(content: &str, offset: usize) -> (usize, usize) {
    let before = &content[..offset.min(content.len())];
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    let line = before.matches('\n').count() + 1;
    let column = before[line_start..].chars().count() + 1;
    (line, column)
}

struct WatchHost<'a> {
    context: &'a QueryContext,
}

impl AnalyzerHost for WatchHost<'_> {
    type Queries = building::QueryEngine;

    fn queries(&self) -> &building::QueryEngine {
        &self.context.engine
    }

    fn file_id(&self, uri: &str) -> Option<FileId> {
        let path = Url::parse(uri).ok()?.to_file_path().ok()?;
        let mut files = self.context.files.iter();
        files.find(|(_, file)| file.path == path).map(|(file_id, _)| *file_id)
    }

    fn file_uri(&self, file_id: FileId) -> Result<Option<Uri>, url::ParseError> {
        let Some(file) = self.context.files.get(&file_id) else { return Ok(None) };
        let Ok(url) = Url::from_file_path(&file.path) else { return Ok(None) };
        Uri::parse(url.as_str()).map(Some)
    }

    fn source_files(&self) -> impl Iterator<Item = FileId> + '_ {
        self.context.files.keys().copied()
    }

    fn is_editable(&self, file_id: FileId) -> bool {
        self.context.files.get(&file_id).is_some_and(|file| file.editable)
    }
}
