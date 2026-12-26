use building_types::QueryProxy;
use files::FileId;
use indexing::{ImportId, ImportItemId, ImportKind, TermItemId, TypeItemId};
use itertools::Itertools;
use lowering::{
    BinderId, ExpressionId, ExpressionKind, LoweredModule, RecordPunId, TermReference,
    TermVariableResolution, TypeId, TypeKind, TypeReference, TypeVariableBindingId,
    TypeVariableResolution,
};
use lsp_types::*;
use parsing::ParsedModule;
use resolving::{ResolvedExports, ResolvedImport};
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::{SmolStr, ToSmolStr};
use stabilizing::{AstId, StabilizedModule};
use syntax::ast::{AstNode, AstPtr};
use syntax::{SyntaxNode, TextRange, cst};

use crate::nominal::NamedItem;
use crate::position::PositionConverter;
use crate::{AnalyzerContext, AnalyzerError, common, locate};

#[derive(Default)]
pub struct ImportersCache {
    imports: FxHashMap<FileId, Vec<SmolStr>>,
    importers: FxHashMap<SmolStr, FxHashSet<FileId>>,
}

impl ImportersCache {
    pub fn invalidate(&mut self, file_id: FileId) {
        let Some(names) = self.imports.remove(&file_id) else { return };
        for name in names {
            if let Some(importers) = self.importers.get_mut(&name) {
                importers.remove(&file_id);
                if importers.is_empty() {
                    self.importers.remove(&name);
                }
            }
        }
    }

    fn refresh(
        &mut self,
        context: &AnalyzerContext<impl crate::AnalyzerHost>,
    ) -> Result<(), AnalyzerError> {
        let mut source_count = 0;
        for file_id in context.source_files() {
            source_count += 1;
            if self.imports.contains_key(&file_id) {
                continue;
            }
            let names = imported_module_names(context, file_id)?;
            for name in &names {
                self.importers.entry(SmolStr::clone(name)).or_default().insert(file_id);
            }
            self.imports.insert(file_id, names);
        }

        if self.imports.len() != source_count {
            let source_files = context.source_files().collect::<FxHashSet<_>>();
            let removed = self.imports.keys().filter(|file_id| !source_files.contains(file_id));
            for file_id in removed.copied().collect_vec() {
                self.invalidate(file_id);
            }
        }

        #[cfg(debug_assertions)]
        {
            let mut importers = FxHashMap::<SmolStr, FxHashSet<FileId>>::default();
            for file_id in context.source_files() {
                for name in imported_module_names(context, file_id)? {
                    importers.entry(name).or_default().insert(file_id);
                }
            }
            assert_eq!(self.importers, importers, "invariant violated: stale importers cache");
        }

        Ok(())
    }

    fn importers(&self, module_name: &str) -> impl Iterator<Item = FileId> + '_ {
        self.importers.get(module_name).into_iter().flatten().copied()
    }
}

fn imported_module_names(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    file_id: FileId,
) -> Result<Vec<SmolStr>, AnalyzerError> {
    let indexed = context.queries().indexed(file_id)?;
    let names = indexed.imports.values().filter_map(|import| import.name.clone());
    Ok(names.unique().collect())
}

pub(crate) fn visible_files(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    item: NamedItem,
) -> Result<Option<FxHashSet<FileId>>, AnalyzerError> {
    let engine = context.queries();
    let (source_file, term_id, type_id) = match item {
        NamedItem::Term(file_id, term_id) => (file_id, Some(term_id), None),
        NamedItem::Type(file_id, type_id) => (file_id, None, Some(type_id)),
    };
    if source_file == engine.prim_id() {
        return Ok(None);
    }

    let indexed = engine.indexed(source_file)?;
    let type_id = type_id.or_else(|| indexed.constructor_type(term_id?));
    let term_item = term_id.map(|term_id| Some((indexed.items[term_id].name.clone()?, term_id)));
    let type_item = type_id.map(|type_id| Some((indexed.items[type_id].name.clone()?, type_id)));
    if matches!(term_item, Some(None)) || matches!(type_item, Some(None)) {
        return Ok(None);
    }
    let (term_item, type_item) = (term_item.flatten(), type_item.flatten());
    let exports_item = |exports: &ResolvedExports| {
        let term_exported = term_item.as_ref().is_some_and(|(name, term_id)| {
            exports.lookup_term(name) == Some((source_file, *term_id))
        });
        let type_exported = type_item.as_ref().is_some_and(|(name, type_id)| {
            let item = Some((source_file, *type_id));
            exports.lookup_type(name) == item || exports.lookup_class(name) == item
        });
        term_exported || type_exported
    };

    cache.refresh(context)?;

    let mut visible = FxHashSet::default();
    visible.insert(source_file);
    let mut exporters = vec![source_file];
    while let Some(exporter) = exporters.pop() {
        let Some(name) = engine.indexed(exporter)?.name.clone() else { continue };
        for file_id in cache.importers(&name) {
            if !visible.insert(file_id) {
                continue;
            }
            if exports_item(&engine.resolved(file_id)?.exports) {
                exporters.push(file_id);
            }
        }
    }

    Ok(Some(visible))
}

pub fn implementation(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    uri: Uri,
    position: Position,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let current_file = {
        let uri = uri.as_str();
        context.file_id(uri).ok_or(AnalyzerError::NonFatal)?
    };

    let content = context.queries().content(current_file)?;
    let positions = PositionConverter::new(&content, context.position_encoding());
    let position = positions.protocol_position_to_utf8(position).ok_or(AnalyzerError::NonFatal)?;

    let located = locate::locate(context.queries(), current_file, &positions, position)?;

    match located {
        locate::Located::ModuleName(module_name) => {
            references_module_name(context, cache, current_file, module_name)
        }
        locate::Located::ImportItem(import_id) => {
            references_import(context, cache, current_file, import_id)
        }
        locate::Located::Binder(binder_id) => {
            references_binder(context, cache, current_file, binder_id)
        }
        locate::Located::Expression(expression_id) => {
            references_expression(context, cache, current_file, expression_id)
        }
        locate::Located::Type(type_id) => references_type(context, cache, current_file, type_id),
        locate::Located::TermOperator(operator_id) => {
            let lowered = context.queries().lowered(current_file)?;
            let (f_id, t_id) =
                lowered.tree.get_term_operator(operator_id).ok_or(AnalyzerError::NonFatal)?;
            references_file_term(context, cache, current_file, f_id, t_id)
        }
        locate::Located::TypeOperator(operator_id) => {
            let lowered = context.queries().lowered(current_file)?;
            let (f_id, t_id) =
                lowered.tree.get_type_operator(operator_id).ok_or(AnalyzerError::NonFatal)?;
            references_file_type(context, cache, current_file, f_id, t_id)
        }
        locate::Located::TermReference(file_id, term_id) => {
            references_file_term(context, cache, current_file, file_id, term_id)
        }
        locate::Located::TypeReference(file_id, type_id) => {
            references_file_type(context, cache, current_file, file_id, type_id)
        }
        locate::Located::InstanceHead(file_id, type_id) => {
            references_file_type(context, cache, current_file, file_id, type_id)
        }
        locate::Located::TermItem(term_id) => {
            references_file_term(context, cache, current_file, current_file, term_id)
        }
        locate::Located::TypeItem(type_id) => {
            references_file_type(context, cache, current_file, current_file, type_id)
        }
        locate::Located::InstanceItem(item_id) => {
            let uri = common::file_uri(context, current_file)?;
            let location = common::file_instance_location(context, uri, current_file, item_id)?;
            Ok(Some(vec![location]))
        }
        locate::Located::DeriveItem(item_id) => {
            let uri = common::file_uri(context, current_file)?;
            let location = common::file_derive_location(context, uri, current_file, item_id)?;
            Ok(Some(vec![location]))
        }
        locate::Located::LetBinding(let_id) => {
            references_local(context, current_file, TermVariableResolution::Let(let_id))
        }
        locate::Located::BinderPun(pun_id) => {
            references_local(context, current_file, TermVariableResolution::RecordPun(pun_id))
        }
        locate::Located::ExpressionPun(pun_id) => {
            references_expression_pun(context, cache, current_file, pun_id)
        }
        locate::Located::InstanceMember(_, _) => Ok(None),
        locate::Located::RecordAccessLabel(_) => Ok(None),
        locate::Located::RecordField(_) => Ok(None),
        locate::Located::RecordUpdate(_) => Ok(None),
        locate::Located::DoStatement(_) => Ok(None),
        locate::Located::TypeVariableBinding(binding_id) => {
            references_type_variable(context, current_file, binding_id)
        }
        locate::Located::Nothing => Ok(None),
    }
}

fn references_module_name(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    current_file: FileId,
    module_name: AstPtr<cst::ModuleName>,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let engine = context.queries();
    let content = engine.content(current_file)?;
    let (parsed, _) = engine.parsed(current_file)?;

    let root = parsed.syntax_node();
    let module_name = module_name.try_to_node(&root).ok_or(AnalyzerError::NonFatal)?;

    let module_name = module_name.syntax().text(&content).to_smolstr();
    let module_id = engine.module_file(&module_name).ok_or(AnalyzerError::NonFatal)?;

    let candidates = probe_imports_for(context, cache, &module_name, module_id)?;
    let mut candidates_by_file: FxHashMap<FileId, Vec<(usize, ImportId)>> = FxHashMap::default();
    for (position, (file_id, import_id)) in candidates.into_iter().enumerate() {
        candidates_by_file.entry(file_id).or_default().push((position, import_id));
    }

    let mut locations = Vec::new();
    for (candidate_id, import_ids) in candidates_by_file {
        let uri = common::file_uri(context, candidate_id)?;

        let content = engine.content(candidate_id)?;
        let positions = PositionConverter::new(&content, context.position_encoding());
        let (parsed, _) = engine.parsed(candidate_id)?;
        let root = parsed.syntax_node();

        let stabilized = engine.stabilized(candidate_id)?;
        for (position, import_id) in import_ids {
            let ptr = stabilized.syntax_ptr(import_id).ok_or(AnalyzerError::NonFatal)?;
            let range = locate::syntax_range(&positions, &root, &ptr)
                .and_then(|range| positions.utf8_range_to_protocol(range))
                .ok_or(AnalyzerError::NonFatal)?;

            locations.push((position, Location { uri: uri.clone(), range }));
        }
    }

    locations.sort_by_key(|(position, _)| *position);
    let locations = locations.into_iter().map(|(_, location)| location).collect();
    Ok(Some(locations))
}

fn references_import(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    current_file: FileId,
    import_id: ImportItemId,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    match common::import_item_target(context.queries(), current_file, import_id)? {
        NamedItem::Term(f_id, t_id) => {
            references_file_term(context, cache, current_file, f_id, t_id)
        }
        NamedItem::Type(f_id, t_id) => {
            references_file_type(context, cache, current_file, f_id, t_id)
        }
    }
}

fn references_binder(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    current_file: FileId,
    binder_id: BinderId,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;

    let kind = lowered.tree.get_binder_kind(binder_id).ok_or(AnalyzerError::NonFatal)?;
    match kind {
        lowering::BinderKind::Constructor { resolution, .. } => {
            let (f_id, t_id) = resolution.as_ref().ok_or(AnalyzerError::NonFatal)?;
            references_file_term(context, cache, current_file, *f_id, *t_id)
        }
        lowering::BinderKind::Named { .. } | lowering::BinderKind::Variable { .. } => {
            let target = TermVariableResolution::Binder(binder_id);
            references_local(context, current_file, target)
        }
        _ => Ok(None),
    }
}

fn references_expression(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    current_file: FileId,
    expression_id: ExpressionId,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;
    let kind = lowered.tree.get_expression_kind(expression_id).ok_or(AnalyzerError::NonFatal)?;
    match kind {
        ExpressionKind::Constructor { resolution, .. } => {
            let (f_id, t_id) = resolution.as_ref().ok_or(AnalyzerError::NonFatal)?;
            references_file_term(context, cache, current_file, *f_id, *t_id)
        }
        ExpressionKind::Variable { resolution, .. } => {
            let resolution = resolution.as_ref().ok_or(AnalyzerError::NonFatal)?;
            match resolution {
                TermVariableResolution::Binder(binder_id) => {
                    references_binder(context, cache, current_file, *binder_id)
                }
                TermVariableResolution::Let(_) | TermVariableResolution::RecordPun(_) => {
                    references_local(context, current_file, *resolution)
                }
                TermVariableResolution::Reference(f_id, t_id) => {
                    references_file_term(context, cache, current_file, *f_id, *t_id)
                }
            }
        }
        ExpressionKind::OperatorName { resolution, .. } => {
            let (f_id, t_id) = resolution.as_ref().ok_or(AnalyzerError::NonFatal)?;
            references_file_term(context, cache, current_file, *f_id, *t_id)
        }
        _ => Ok(None),
    }
}

fn references_type(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    current_file: FileId,
    type_id: TypeId,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;
    let kind = lowered.tree.get_type_kind(type_id).ok_or(AnalyzerError::NonFatal)?;
    match kind {
        TypeKind::Constructor { resolution, .. } => {
            let (f_id, t_id) = resolution.as_ref().ok_or(AnalyzerError::NonFatal)?;
            references_file_type(context, cache, current_file, *f_id, *t_id)
        }
        TypeKind::Operator { resolution, .. } => {
            let (f_id, t_id) = resolution.as_ref().ok_or(AnalyzerError::NonFatal)?;
            references_file_type(context, cache, current_file, *f_id, *t_id)
        }
        TypeKind::Variable {
            resolution: Some(TypeVariableResolution::Forall(binding_id)), ..
        } => references_type_variable(context, current_file, *binding_id),
        _ => Ok(None),
    }
}

fn references_type_variable(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    binding_id: TypeVariableBindingId,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let uri = common::file_uri(context, current_file)?;
    let content = context.queries().content(current_file)?;
    let positions = PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let stabilized = context.queries().stabilized(current_file)?;
    let lowered = context.queries().lowered(current_file)?;

    let mut locations = Vec::new();
    for (type_id, kind) in lowered.tree.iter_type() {
        let TypeKind::Variable {
            resolution: Some(TypeVariableResolution::Forall(candidate_id)),
            ..
        } = kind
        else {
            continue;
        };
        if *candidate_id != binding_id {
            continue;
        }

        let range =
            id_range(&positions, &parsed, &stabilized, type_id).ok_or(AnalyzerError::NonFatal)?;
        locations.push(Location { uri: uri.clone(), range });
    }

    Ok(Some(locations))
}

fn id_range<T>(
    positions: &PositionConverter<'_>,
    parsed: &ParsedModule,
    stabilized: &StabilizedModule,
    item_id: AstId<T>,
) -> Option<Range>
where
    T: AstNode,
{
    let root = parsed.syntax_node();
    let ptr = stabilized.syntax_ptr(item_id)?;
    let range = locate::syntax_range(positions, &root, &ptr)?;
    positions.utf8_range_to_protocol(range)
}

pub(crate) trait ReferenceSyntax: Copy {
    fn text_range(self, root: &SyntaxNode, stabilized: &StabilizedModule) -> Option<TextRange>;
}

impl ReferenceSyntax for TermReference {
    fn text_range(self, root: &SyntaxNode, stabilized: &StabilizedModule) -> Option<TextRange> {
        match self {
            TermReference::Expression(id) => locate::id_text_range(root, stabilized, id),
            TermReference::RecordPun(id) => locate::id_text_range(root, stabilized, id),
            TermReference::Binder(id) => locate::id_text_range(root, stabilized, id),
            TermReference::Operator(id) => locate::id_text_range(root, stabilized, id),
            TermReference::Infix(id) => locate::infix_reference_text_range(root, stabilized, id),
        }
    }
}

impl ReferenceSyntax for TypeReference {
    fn text_range(self, root: &SyntaxNode, stabilized: &StabilizedModule) -> Option<TextRange> {
        match self {
            TypeReference::Type(id) => locate::id_text_range(root, stabilized, id),
            TypeReference::Operator(id) => locate::id_text_range(root, stabilized, id),
            TypeReference::Infix(id) => locate::infix_reference_text_range(root, stabilized, id),
            TypeReference::Instance(id) => locate::instance_head_text_range(root, stabilized, id),
            TypeReference::Derive(id) => locate::instance_head_text_range(root, stabilized, id),
        }
    }
}

pub(crate) fn references_file_term(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    current_file: FileId,
    file_id: FileId,
    term_id: TermItemId,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let indexed = context.queries().indexed(file_id)?;
    let name = indexed.items[term_id].name.as_deref();
    let visible = visible_files(context, cache, NamedItem::Term(file_id, term_id))?;
    workspace_references(
        context,
        current_file,
        file_id,
        visible,
        |lowered| lowered.references.of_term(file_id, term_id),
        |import| {
            let imported = name.and_then(|name| import.lookup_term(name));
            imported.is_some_and(|(f_id, t_id, kind)| {
                kind != ImportKind::Hidden && (f_id, t_id) == (file_id, term_id)
            })
        },
    )
}

pub(crate) fn references_file_type(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    current_file: FileId,
    file_id: FileId,
    type_id: TypeItemId,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let indexed = context.queries().indexed(file_id)?;
    let name = indexed.items[type_id].name.as_deref();
    let visible = visible_files(context, cache, NamedItem::Type(file_id, type_id))?;
    workspace_references(
        context,
        current_file,
        file_id,
        visible,
        |lowered| lowered.references.of_type(file_id, type_id),
        |import| {
            let Some(name) = name else { return false };
            let types = import.lookup_type(name).into_iter();
            let mut imported = types.chain(import.lookup_class(name));
            imported.any(|(f_id, t_id, kind)| {
                kind != ImportKind::Hidden && (f_id, t_id) == (file_id, type_id)
            })
        },
    )
}

fn workspace_references<Reference: ReferenceSyntax>(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    source_file: FileId,
    visible: Option<FxHashSet<FileId>>,
    references_in: impl Fn(&LoweredModule) -> &[Reference],
    imports_item: impl Fn(&ResolvedImport) -> bool,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let engine = context.queries();
    let source_is_prim = source_file == engine.prim_id();
    let mut locations = Vec::new();

    for file_id in [current_file, source_file].into_iter().dedup() {
        let lowered = engine.lowered(file_id)?;
        push_reference_locations(context, file_id, references_in(&lowered), &mut locations)?;
    }

    for file_id in context.source_files() {
        if file_id == current_file || file_id == source_file {
            continue;
        }
        if visible.as_ref().is_some_and(|visible| !visible.contains(&file_id)) {
            continue;
        }

        let lowered = engine.lowered(file_id)?;
        let references = references_in(&lowered);
        if !references.is_empty()
            && (source_is_prim || imports_any(context, file_id, &imports_item)?)
        {
            push_reference_locations(context, file_id, references, &mut locations)?;
        }
    }

    Ok(Some(locations))
}

fn imports_any(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    file_id: FileId,
    imports_item: impl Fn(&ResolvedImport) -> bool,
) -> Result<bool, AnalyzerError> {
    let resolved = context.queries().resolved(file_id)?;
    let unqualified = resolved.unqualified.values().flatten();
    let qualified = resolved.qualified.values().flatten();
    let mut imports = unqualified.chain(qualified);
    Ok(imports.any(imports_item))
}

fn push_reference_locations(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    file_id: FileId,
    references: &[impl ReferenceSyntax],
    locations: &mut Vec<Location>,
) -> Result<(), AnalyzerError> {
    if references.is_empty() {
        return Ok(());
    }

    let engine = context.queries();
    let uri = common::file_uri(context, file_id)?;
    let content = engine.content(file_id)?;
    let line_index = engine.line_index(file_id)?;
    let encoding = context.position_encoding();
    let positions = PositionConverter::with_line_index(&content, &line_index, encoding);
    let (parsed, _) = engine.parsed(file_id)?;
    let stabilized = engine.stabilized(file_id)?;
    let root = parsed.syntax_node();

    let ranges = references.iter().map(|reference| reference.text_range(&root, &stabilized));
    let mut ranges = ranges.collect::<Option<Vec<_>>>().ok_or(AnalyzerError::NonFatal)?;
    ranges.sort_by_key(|range| (range.start(), range.end()));

    for range in ranges {
        let range = positions.text_range_to_protocol(range).ok_or(AnalyzerError::NonFatal)?;
        locations.push(Location { uri: Uri::clone(&uri), range });
    }

    Ok(())
}

fn probe_imports_for(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    module_name: &str,
    module_id: FileId,
) -> Result<FxHashSet<(FileId, ImportId)>, AnalyzerError> {
    cache.refresh(context)?;
    let mut probe = FxHashSet::default();

    for workspace_file_id in cache.importers(module_name) {
        let resolved = context.queries().resolved(workspace_file_id)?;

        let unqualified = resolved.unqualified.values().flatten();
        let qualified = resolved.qualified.values().flatten();
        let imports = unqualified.chain(qualified);

        for import in imports {
            if import.file == module_id {
                probe.insert((workspace_file_id, import.id));
            }
        }
    }

    Ok(probe)
}

fn references_local(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    target: TermVariableResolution,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let engine = context.queries();
    let uri = common::file_uri(context, current_file)?;

    let content = engine.content(current_file)?;
    let positions = PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = engine.parsed(current_file)?;

    let stabilized = engine.stabilized(current_file)?;
    let lowered = engine.lowered(current_file)?;

    let mut locations = Vec::new();

    for (expression_id, expression_kind) in lowered.tree.iter_expression() {
        if let ExpressionKind::Variable { resolution: Some(resolution) } = expression_kind
            && *resolution == target
        {
            let uri = Uri::clone(&uri);
            let range = id_range(&positions, &parsed, &stabilized, expression_id)
                .ok_or(AnalyzerError::NonFatal)?;
            locations.push(Location { uri, range });
        }
    }

    for (expression_id, resolution) in lowered.tree.iter_expression_pun() {
        if resolution == target {
            let uri = Uri::clone(&uri);
            let range = id_range(&positions, &parsed, &stabilized, expression_id)
                .ok_or(AnalyzerError::NonFatal)?;
            locations.push(Location { uri, range });
        }
    }

    Ok(Some(locations))
}

fn references_expression_pun(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    cache: &mut ImportersCache,
    current_file: FileId,
    pun_id: RecordPunId,
) -> Result<Option<Vec<Location>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;
    let target = lowered.tree.get_expression_pun(pun_id).ok_or(AnalyzerError::NonFatal)?;
    match target {
        TermVariableResolution::Binder(binder_id) => {
            references_binder(context, cache, current_file, binder_id)
        }
        TermVariableResolution::Let(_) | TermVariableResolution::RecordPun(_) => {
            references_local(context, current_file, target)
        }
        TermVariableResolution::Reference(file_id, term_id) => {
            references_file_term(context, cache, current_file, file_id, term_id)
        }
    }
}
