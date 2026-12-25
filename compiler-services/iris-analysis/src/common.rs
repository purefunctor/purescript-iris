use building_types::QueryProxy;
use files::FileId;
use indexing::{DeriveItemId, ImportItemId, InstanceItemId, TermItemId, TypeItemId};
use lsp_types::*;
use smol_str::ToSmolStr;
use syntax::ast::AstNode;
use syntax::{SyntaxNode, SyntaxNodePtr, cst};

use crate::nominal::NamedItem;
use crate::position::{PositionConverter, Utf8Range};
use crate::{AnalyzerContext, AnalyzerError, AnalyzerQueries, locate};

pub fn file_term_location(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    uri: Uri,
    file_id: FileId,
    positions: &PositionConverter<'_>,
    term_id: TermItemId,
) -> Result<Location, AnalyzerError> {
    let engine = context.queries();
    let (parsed, _) = engine.parsed(file_id)?;

    let stabilized = engine.stabilized(file_id)?;
    let indexed = engine.indexed(file_id)?;

    let root = parsed.syntax_node();
    let pointers = indexed.term_item_ptr(&stabilized, term_id);

    let range = pointers_range(positions, root, pointers)?;
    let range = positions.utf8_range_to_protocol(range).ok_or(AnalyzerError::NonFatal)?;
    Ok(Location { uri, range })
}

pub fn file_type_location(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    uri: Uri,
    file_id: FileId,
    positions: &PositionConverter<'_>,
    type_id: TypeItemId,
) -> Result<Location, AnalyzerError> {
    let engine = context.queries();
    let (parsed, _) = engine.parsed(file_id)?;

    let stabilized = engine.stabilized(file_id)?;
    let indexed = engine.indexed(file_id)?;

    let root = parsed.syntax_node();
    let pointers = indexed.type_item_ptr(&stabilized, type_id);

    let range = pointers_range(positions, root, pointers)?;
    let range = positions.utf8_range_to_protocol(range).ok_or(AnalyzerError::NonFatal)?;

    Ok(Location { uri, range })
}

pub fn file_instance_location(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    uri: Uri,
    file_id: FileId,
    item_id: InstanceItemId,
) -> Result<Location, AnalyzerError> {
    let indexed = context.queries().indexed(file_id)?;
    file_source_location(context, uri, file_id, indexed.items[item_id].id)
}

pub fn file_derive_location(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    uri: Uri,
    file_id: FileId,
    item_id: DeriveItemId,
) -> Result<Location, AnalyzerError> {
    let indexed = context.queries().indexed(file_id)?;
    file_source_location(context, uri, file_id, indexed.items[item_id].id)
}

fn file_source_location<T: AstNode>(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    uri: Uri,
    file_id: FileId,
    source_id: stabilizing::AstId<T>,
) -> Result<Location, AnalyzerError> {
    let content = context.queries().content(file_id)?;
    let positions = PositionConverter::new(&content, context.position_encoding());
    let stabilized = context.queries().stabilized(file_id)?;
    let range =
        locate::id_range(&positions, &context.queries().parsed(file_id)?.0, &stabilized, source_id)
            .ok_or(AnalyzerError::NonFatal)?;
    let range = positions.utf8_range_to_protocol(range).ok_or(AnalyzerError::NonFatal)?;
    Ok(Location { uri, range })
}

pub fn import_item_target(
    engine: &impl AnalyzerQueries,
    current_file: FileId,
    import_id: ImportItemId,
) -> Result<NamedItem, AnalyzerError> {
    let content = engine.content(current_file)?;
    let (parsed, _) = engine.parsed(current_file)?;
    let stabilized = engine.stabilized(current_file)?;

    let root = parsed.syntax_node();
    let ptr = stabilized.ast_ptr(import_id).ok_or(AnalyzerError::NonFatal)?;
    let node = ptr.try_to_node(&root).ok_or(AnalyzerError::NonFatal)?;

    let statement = node
        .syntax()
        .ancestors()
        .find_map(cst::ImportStatement::cast)
        .ok_or(AnalyzerError::NonFatal)?;
    let module_name = statement
        .module_name()
        .ok_or(AnalyzerError::NonFatal)?
        .syntax()
        .text(&content)
        .to_smolstr();

    let imported_file = engine.module_file(&module_name).ok_or(AnalyzerError::NonFatal)?;
    let resolved = engine.resolved(imported_file)?;
    let exports = &resolved.exports;

    let token = match &node {
        cst::ImportItem::ImportValue(cst) => cst.name_token(),
        cst::ImportItem::ImportClass(cst) => cst.name_token(),
        cst::ImportItem::ImportType(cst) => cst.name_token(),
        cst::ImportItem::ImportOperator(cst) => cst.name_token(),
        cst::ImportItem::ImportTypeOperator(cst) => cst.name_token(),
    };
    let token = token.ok_or(AnalyzerError::NonFatal)?;
    let name = token.text(&content).trim_start_matches('(').trim_end_matches(')');

    let item = match node {
        cst::ImportItem::ImportValue(_) | cst::ImportItem::ImportOperator(_) => {
            let term = exports.lookup_term(name);
            term.map(|(file_id, term_id)| NamedItem::Term(file_id, term_id))
        }
        cst::ImportItem::ImportClass(_) => {
            let class = exports.lookup_class(name).or_else(|| exports.lookup_type(name));
            class.map(|(file_id, type_id)| NamedItem::Type(file_id, type_id))
        }
        cst::ImportItem::ImportType(_) | cst::ImportItem::ImportTypeOperator(_) => {
            let type_item = exports.lookup_type(name).or_else(|| exports.lookup_class(name));
            type_item.map(|(file_id, type_id)| NamedItem::Type(file_id, type_id))
        }
    };

    item.ok_or(AnalyzerError::NonFatal)
}

pub fn file_uri(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    file_id: FileId,
) -> Result<Uri, AnalyzerError> {
    context.file_uri(file_id)?.ok_or(AnalyzerError::NonFatal)
}

pub fn pointers_range(
    positions: &PositionConverter<'_>,
    root: SyntaxNode,
    pointers: impl Iterator<Item = SyntaxNodePtr>,
) -> Result<Utf8Range, AnalyzerError> {
    pointers
        .filter_map(|ptr| locate::syntax_range(positions, &root, &ptr))
        .reduce(|start, end| Utf8Range { start: start.start, end: end.end })
        .ok_or(AnalyzerError::NonFatal)
}
