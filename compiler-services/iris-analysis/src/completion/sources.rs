use building_types::{QueryProxy, QueryResult};
use checking::holes::constructor_spelling;
use files::FileId;
use indexing::{ImportKind, IndexedTermItemKind, TermItemId, TypeItemId};
use itertools::{Either, Itertools};
use lowering::GraphNode;
use lsp_types::*;
use resolving::{ResolvedImport, ResolvedModule};
use rustc_hash::FxHashSet;
use smol_str::SmolStr;
use syntax::ast::{AstNode, AstPtr};
use syntax::{SyntaxToken, TokenAtOffset, cst};

use crate::nominal::NamedItem;
use crate::{AnalyzerError, type_search};

use super::edit;
use super::filter::{NoFilter, PerfectSegmentFuzzy};
use super::item::CompletionItemSpec;
use super::prelude::{CompletionContext, CompletionSource, Filter};
use super::resolve::CompletionResolveData;

fn module_name(
    context: &CompletionContext<impl crate::AnalyzerHost>,
    file_id: FileId,
) -> Result<Option<String>, AnalyzerError> {
    let indexed = context.language.queries().indexed(file_id)?;
    Ok(indexed.name.as_ref().map(|name| name.to_string()))
}

/// Yields classes exported by the module of the current import statement.
pub struct ImportClasses;

impl CompletionSource for ImportClasses {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let root = context.parsed.syntax_node();
        let statement = match root.token_at_offset(context.offset) {
            TokenAtOffset::None => None,
            TokenAtOffset::Single(token) => {
                token.parent_ancestors().find_map(cst::ImportStatement::cast)
            }
            TokenAtOffset::Between(left, right) => right
                .parent_ancestors()
                .find_map(cst::ImportStatement::cast)
                .or_else(|| left.parent_ancestors().find_map(cst::ImportStatement::cast)),
        };
        let Some(statement) = statement else { return Ok(()) };
        let Some(module_name) = statement.module_name() else { return Ok(()) };
        let module_name = module_name.syntax().text(context.positions.content()).to_string();
        let Some(import_file) = context.language.queries().module_file(&module_name) else {
            return Ok(());
        };

        let resolved = context.language.queries().resolved(import_file)?;
        let source = resolved.exports.iter_classes();
        let source = source.filter(move |(name, _, _)| filter.matches(name));

        for (name, file_id, type_id) in source {
            let mut item = CompletionItemSpec::new(
                name.to_string(),
                context.range,
                CompletionItemKind::Struct,
                CompletionResolveData::TypeItem(file_id, type_id),
            );

            item.label_description(module_name.clone());
            items.push(item.build());
        }

        Ok(())
    }
}

/// Yields the qualified names of imports.
///
/// For example:
/// ```purescript
/// import Halogen as H
/// import Halogen.HTML as HH
///
/// -- candidates -> [H, HH]
/// ```
pub struct QualifiedModules;

impl CompletionSource for QualifiedModules {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let source = context.resolved.qualified.iter();
        let source = source.filter(move |(name, _)| filter.matches(name));

        for (name, imports) in source {
            let Some(import) = imports.first() else { continue };
            let description = module_name(context, import.file)?;

            let mut item = CompletionItemSpec::new(
                name.to_string(),
                context.range,
                CompletionItemKind::Module,
                CompletionResolveData::Import(import.file),
            );

            if let Some(description) = description {
                item.label_description(description);
            }

            items.push(item.build());
        }

        Ok(())
    }
}

/// Yields local terms visible from the current lexical scope.
pub struct ScopeTerms;

impl CompletionSource for ScopeTerms {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let Some(scope_node) = context.scope_node()? else { return Ok(()) };

        ScopeTerms::collect_in_scope(context, scope_node, filter, items)
    }
}

impl ScopeTerms {
    fn collect_in_scope(
        context: &CompletionContext<impl crate::AnalyzerHost>,
        scope_node: lowering::GraphNodeId,
        filter: impl Filter,
        items: &mut Vec<CompletionItem>,
    ) -> Result<(), AnalyzerError> {
        let lowered = context.language.queries().lowered(context.current_file)?;
        let mut seen = FxHashSet::default();

        for (_, node) in lowered.graph.traverse(scope_node) {
            match node {
                GraphNode::Binder { binders, puns, .. } => {
                    let mut binders = binders.iter().collect_vec();
                    binders.sort_by_key(|(left, _)| *left);

                    for (name, binder_id) in binders {
                        if !filter.matches(name) || !seen.insert(name.clone()) {
                            continue;
                        }

                        let mut item = CompletionItemSpec::new(
                            name.to_string(),
                            context.range,
                            CompletionItemKind::Variable,
                            CompletionResolveData::Binder(context.current_file, *binder_id),
                        );

                        item.label_description("Local".to_string());

                        items.push(item.build());
                    }

                    let mut puns = puns.iter().collect_vec();
                    puns.sort_by_key(|(left, _)| *left);

                    for (name, pun_id) in puns {
                        if !filter.matches(name) || !seen.insert(name.clone()) {
                            continue;
                        }

                        let mut item = CompletionItemSpec::new(
                            name.to_string(),
                            context.range,
                            CompletionItemKind::Variable,
                            CompletionResolveData::RecordPun(context.current_file, *pun_id),
                        );

                        item.label_description("Local".to_string());

                        items.push(item.build());
                    }
                }
                GraphNode::Let { bindings, .. } => {
                    let mut bindings = bindings.iter().collect_vec();
                    bindings.sort_by_key(|(left, _)| *left);

                    for (name, let_id) in bindings {
                        if !filter.matches(name) || !seen.insert(name.clone()) {
                            continue;
                        }

                        let mut item = CompletionItemSpec::new(
                            name.to_string(),
                            context.range,
                            CompletionItemKind::Value,
                            CompletionResolveData::Let(context.current_file, *let_id),
                        );

                        item.label_description("Local".to_string());

                        items.push(item.build());
                    }
                }
                GraphNode::Forall { .. } | GraphNode::Implicit { .. } => {}
            }
        }

        Ok(())
    }
}

pub(super) fn term_hole(
    context: &CompletionContext<impl crate::AnalyzerHost>,
    token: &SyntaxToken,
) -> Result<Vec<CompletionItem>, AnalyzerError> {
    let engine = context.language.queries();
    let current_file = context.current_file;
    let mut items = Vec::new();
    let Some(expression) = token.parent_ancestors().find_map(cst::Expression::cast) else {
        return Ok(items);
    };
    let Some(id) = context.stabilized.lookup_ptr(&AstPtr::new(&expression)) else {
        return Ok(items);
    };
    let checked = engine.checked(current_file)?;
    let Some(hole) = checked.lookup_term_hole(id) else { return Ok(items) };
    let content = context.positions.content();
    let enclosing = token.parent_ancestors().find_map(cst::ValueEquation::cast);
    let enclosing = enclosing.and_then(|equation| equation.name_token());
    let enclosing = enclosing.map(|name| name.text(content));
    let lets = token.parent_ancestors().filter_map(cst::LetBindingEquation::cast);
    let lets = lets.filter_map(|equation| equation.name_token()).map(|name| name.text(content));
    let enclosing_lets = lets.collect_vec();

    let mut lexical = Vec::new();
    let lowered = engine.lowered(current_file)?;
    if let Some(scope) = lowered.nodes.expression_node(id) {
        ScopeTerms::collect_in_scope(context, scope, NoFilter, &mut lexical)?;
    }
    let search = type_search::hole_search(engine)?;
    let mut shadowed = FxHashSet::default();
    for item in lexical {
        shadowed.insert(item.label.clone());
        if item.kind == Some(CompletionItemKind::Value)
            && enclosing_lets.contains(&item.label.as_str())
        {
            continue;
        }
        let Some(binding) =
            hole.bindings.iter().find(|binding| binding.name == item.label.as_str())
        else {
            continue;
        };
        if search.rank(hole.type_id, binding.type_id, false)?.is_some() {
            items.push(item);
        }
    }

    let files = context.language.source_files();
    for found in type_search::collect(engine, files, &search, hole.type_id, Some(current_file))? {
        let NamedItem::Term(file_id, term_id) = found.item else { continue };
        let indexed = engine.indexed(file_id)?;
        let term = &indexed.items[term_id];
        let Some(name) = &term.name else { continue };
        if shadowed.contains(name.as_str())
            || (file_id == current_file && enclosing == Some(name.as_str()))
        {
            continue;
        }
        if let Some(item) = hole_candidate(context, name, file_id, term_id, &term.kind)? {
            items.push(item);
        }
    }

    for (index, item) in items.iter_mut().enumerate() {
        item.sort_text = Some(format!("{index:08}"));
        item.filter_text = Some(token.text(content).to_string());
    }
    Ok(items)
}

fn hole_candidate(
    context: &CompletionContext<impl crate::AnalyzerHost>,
    name: &SmolStr,
    file_id: FileId,
    term_id: TermItemId,
    kind: &IndexedTermItemKind,
) -> Result<Option<CompletionItem>, AnalyzerError> {
    let term_text = || match kind {
        IndexedTermItemKind::Operator { .. } => format!("({name})"),
        _ => name.to_string(),
    };

    let spelling = if matches!(kind, IndexedTermItemKind::Constructor { .. }) {
        constructor_spelling(context.resolved, context.prim_resolved, name, file_id, term_id)
            .map(|spelling| spelling.to_string())
    } else {
        let target = (file_id, term_id);
        let lookup = |prefix| context.resolved.lookup_term(context.prim_resolved, prefix, name);

        match lookup(None) {
            Some(other) if other != target => return Ok(None),
            Some(_) => Some(term_text()),
            None => {
                let aliases = context.resolved.qualified.keys().map(SmolStr::as_str);
                let alias = aliases.filter(|alias| lookup(Some(alias)) == Some(target)).min();
                alias.map(|alias| format!("{alias}.{}", term_text()))
            }
        }
    };

    let Some(spelling) = spelling else {
        let item = suggested_candidate(Terms, context, name, file_id, term_id)?;
        let Some(mut item) = item.filter(|item| item.additional_text_edits.is_some()) else {
            return Ok(None);
        };

        if let Some(CompletionItemTextEdit::TextEdit(edit)) = &mut item.text_edit {
            edit.new_text = term_text();
        }

        return Ok(Some(item));
    };

    let mut item = CompletionItemSpec::new(
        name.to_string(),
        context.range,
        CompletionItemKind::Value,
        CompletionResolveData::TermItem(file_id, term_id),
    );
    item.edit_text(spelling);

    if file_id == context.current_file {
        item.label_description("Local".to_string());
    } else if let Some(module) = module_name(context, file_id)? {
        item.label_description(module);
    }

    Ok(Some(item.build()))
}

/// Yields type variables visible from the current lexical scope.
pub struct ScopeTypes;

impl CompletionSource for ScopeTypes {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let Some(scope_node) = context.scope_node()? else { return Ok(()) };

        let lowered = context.language.queries().lowered(context.current_file)?;
        let mut seen = FxHashSet::default();

        for (node_id, node) in lowered.graph.traverse(scope_node) {
            match node {
                GraphNode::Forall { bindings, .. } => {
                    let mut bindings = bindings.iter().collect_vec();
                    bindings.sort_by_key(|(left, _)| *left);

                    for (name, binding_id) in bindings {
                        if !filter.matches(name) || !seen.insert(name.clone()) {
                            continue;
                        }

                        let mut item = CompletionItemSpec::new(
                            name.to_string(),
                            context.range,
                            CompletionItemKind::TypeParameter,
                            CompletionResolveData::ForallTypeVariable(
                                context.current_file,
                                *binding_id,
                            ),
                        );

                        item.label_description("Local".to_string());

                        items.push(item.build());
                    }
                }
                GraphNode::Implicit { bindings, .. } => {
                    let mut entries = bindings.iter().collect_vec();
                    entries.sort_by_key(|(left, _)| *left);

                    for (name, type_id) in entries {
                        if implicit_binding_at_cursor(context, type_id) {
                            continue;
                        }

                        if !filter.matches(name) || !seen.insert(SmolStr::from(name)) {
                            continue;
                        }
                        let Some(binding_id) = bindings.get(name) else { continue };

                        let mut item = CompletionItemSpec::new(
                            name.to_string(),
                            context.range,
                            CompletionItemKind::TypeParameter,
                            CompletionResolveData::ImplicitTypeVariable(
                                context.current_file,
                                node_id,
                                binding_id,
                            ),
                        );

                        item.label_description("Local".to_string());

                        items.push(item.build());
                    }
                }
                GraphNode::Binder { .. } | GraphNode::Let { .. } => {}
            }
        }

        Ok(())
    }
}

fn implicit_binding_at_cursor(
    context: &CompletionContext<impl crate::AnalyzerHost>,
    type_id: &[lowering::TypeId],
) -> bool {
    let root = context.parsed.syntax_node();

    type_id.iter().any(|type_id| {
        let Some(ptr) = context.stabilized.syntax_ptr(*type_id) else { return false };
        let Some(node) = ptr.try_to_node(&root) else { return false };

        let range = node.text_range();
        range.start() <= context.offset && context.offset <= range.end()
    })
}

/// The namespace of an item: terms, types, or classes.
trait Namespace: Copy {
    type ItemId: Copy;

    const KIND: CompletionItemKind;

    fn data(file_id: FileId, item_id: Self::ItemId) -> CompletionResolveData;

    fn locals(
        self,
        resolved: &ResolvedModule,
    ) -> impl Iterator<Item = (&SmolStr, FileId, Self::ItemId)>;

    fn exports(
        self,
        resolved: &ResolvedModule,
    ) -> impl Iterator<Item = (&SmolStr, FileId, Self::ItemId)>;

    fn imported(
        self,
        import: &ResolvedImport,
    ) -> impl Iterator<Item = (&SmolStr, FileId, Self::ItemId, ImportKind)>;

    fn has_import(self, context: &CompletionContext<impl crate::AnalyzerHost>, name: &str) -> bool;

    fn import_item(
        self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        module_name: &str,
        name: &str,
        file_id: FileId,
        item_id: Self::ItemId,
    ) -> QueryResult<(Option<String>, Option<Range>)>;
}

#[derive(Clone, Copy)]
pub struct Terms;

#[derive(Clone, Copy)]
pub struct Types;

#[derive(Clone, Copy)]
pub struct Classes;

impl Namespace for Terms {
    type ItemId = TermItemId;

    const KIND: CompletionItemKind = CompletionItemKind::Value;

    fn data(file_id: FileId, item_id: TermItemId) -> CompletionResolveData {
        CompletionResolveData::TermItem(file_id, item_id)
    }

    fn locals(
        self,
        resolved: &ResolvedModule,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TermItemId)> {
        resolved.locals.iter_terms()
    }

    fn exports(
        self,
        resolved: &ResolvedModule,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TermItemId)> {
        resolved.exports.iter_terms()
    }

    fn imported(
        self,
        import: &ResolvedImport,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TermItemId, ImportKind)> {
        import.iter_terms()
    }

    fn has_import(self, context: &CompletionContext<impl crate::AnalyzerHost>, name: &str) -> bool {
        context.has_term_import(None, name)
    }

    fn import_item(
        self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        module_name: &str,
        name: &str,
        file_id: FileId,
        item_id: TermItemId,
    ) -> QueryResult<(Option<String>, Option<Range>)> {
        edit::term_import_item(context, module_name, name, file_id, item_id)
    }
}

impl Namespace for Types {
    type ItemId = TypeItemId;

    const KIND: CompletionItemKind = CompletionItemKind::Struct;

    fn data(file_id: FileId, item_id: TypeItemId) -> CompletionResolveData {
        CompletionResolveData::TypeItem(file_id, item_id)
    }

    fn locals(
        self,
        resolved: &ResolvedModule,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TypeItemId)> {
        resolved.locals.iter_types()
    }

    fn exports(
        self,
        resolved: &ResolvedModule,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TypeItemId)> {
        resolved.exports.iter_types()
    }

    fn imported(
        self,
        import: &ResolvedImport,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TypeItemId, ImportKind)> {
        import.iter_types()
    }

    fn has_import(self, context: &CompletionContext<impl crate::AnalyzerHost>, name: &str) -> bool {
        context.has_type_import(None, name)
    }

    fn import_item(
        self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        module_name: &str,
        name: &str,
        file_id: FileId,
        item_id: TypeItemId,
    ) -> QueryResult<(Option<String>, Option<Range>)> {
        edit::type_import_item(context, module_name, name, file_id, item_id)
    }
}

impl Namespace for Classes {
    type ItemId = TypeItemId;

    const KIND: CompletionItemKind = CompletionItemKind::Struct;

    fn data(file_id: FileId, item_id: TypeItemId) -> CompletionResolveData {
        CompletionResolveData::TypeItem(file_id, item_id)
    }

    fn locals(
        self,
        resolved: &ResolvedModule,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TypeItemId)> {
        resolved.locals.iter_classes()
    }

    fn exports(
        self,
        resolved: &ResolvedModule,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TypeItemId)> {
        resolved.exports.iter_classes()
    }

    fn imported(
        self,
        import: &ResolvedImport,
    ) -> impl Iterator<Item = (&SmolStr, FileId, TypeItemId, ImportKind)> {
        import.iter_classes()
    }

    fn has_import(self, context: &CompletionContext<impl crate::AnalyzerHost>, name: &str) -> bool {
        context.has_class_import(None, name)
    }

    fn import_item(
        self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        module_name: &str,
        name: &str,
        file_id: FileId,
        item_id: TypeItemId,
    ) -> QueryResult<(Option<String>, Option<Range>)> {
        edit::class_import_item(context, module_name, name, file_id, item_id)
    }
}

fn item_spec<N: Namespace>(
    context: &CompletionContext<impl crate::AnalyzerHost>,
    name: &SmolStr,
    file_id: FileId,
    item_id: N::ItemId,
) -> CompletionItemSpec {
    let data = N::data(file_id, item_id);
    CompletionItemSpec::new(name.to_string(), context.range, N::KIND, data)
}

/// Yields items defined in the current module.
pub struct Local<N>(pub N);

impl<N: Namespace> CompletionSource for Local<N> {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let source = self.0.locals(context.resolved);
        let source = source.filter(move |(name, _, _)| filter.matches(name));

        for (name, file_id, item_id) in source {
            let mut item = item_spec::<N>(context, name, file_id, item_id);
            item.label_description("Local".to_string());
            items.push(item.build())
        }

        Ok(())
    }
}

/// Yields items from unqualified imports, or from the imports behind a qualifier.
pub struct Imported<'a, N>(pub N, pub Option<&'a str>);

impl<N: Namespace> CompletionSource for Imported<'_, N> {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let imports = match self.1 {
            None => Either::Left(context.resolved.unqualified.values().flatten()),
            Some(qualifier) => {
                Either::Right(context.resolved.qualified.get(qualifier).into_iter().flatten())
            }
        };

        for import in imports {
            let source = self.0.imported(import).filter(|(name, _, _, kind)| {
                filter.matches(name) && !matches!(kind, ImportKind::Hidden)
            });

            for (name, file_id, item_id, _) in source {
                let description = module_name(context, file_id)?;

                let mut item = item_spec::<N>(context, name, file_id, item_id);

                if let Some(qualifier) = self.1 {
                    item.edit_text(format!("{qualifier}.{name}"));
                }
                if let Some(description) = description {
                    item.label_description(description);
                }

                items.push(item.build())
            }
        }

        Ok(())
    }
}

fn suggested_candidate<N: Namespace>(
    namespace: N,
    context: &CompletionContext<impl crate::AnalyzerHost>,
    name: &SmolStr,
    file_id: FileId,
    item_id: N::ItemId,
) -> Result<Option<CompletionItem>, AnalyzerError> {
    if namespace.has_import(context, name) {
        return Ok(None);
    }

    let Some(module_name) = module_name(context, file_id)? else {
        return Ok(None);
    };

    let mut item = item_spec::<N>(context, name, file_id, item_id);

    let (import_text, import_range) =
        namespace.import_item(context, &module_name, name, file_id, item_id)?;

    let import_edit = match (import_range, import_text) {
        (Some(range), Some(new_text)) => Some(TextEdit { range, new_text }),
        (None, Some(new_text)) => context.insert_import_edit(new_text),
        (_, None) => None,
    };

    item.label_detail(format!(" (import {module_name})"));
    item.label_description(module_name.to_string());
    item.sort_text(format!("{module_name}.{name}"));

    if let Some(import_edit) = import_edit {
        item.additional_text_edits(vec![import_edit]);
    }

    Ok(Some(item.build()))
}

/// Yields suggestions from modules that are not imported.
pub struct Suggested<N>(pub N);

impl<N: Namespace> CompletionSource for Suggested<N> {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let has_prim = context
            .resolved
            .unqualified
            .values()
            .flatten()
            .any(|import| import.file == context.prim_id);

        let file_ids = context.language.source_files().filter(move |&id| {
            let not_self = id != context.current_file;
            let not_prim = id != context.prim_id;
            not_self && (not_prim || has_prim)
        });

        for import_id in file_ids {
            let indexed = context.language.queries().indexed(import_id)?;
            let has_candidates = indexed.names.terms.iter().any(|(name, _)| filter.matches(name))
                || indexed.names.types.iter().any(|(name, _)| filter.matches(name));
            if !has_candidates {
                continue;
            }

            let resolved = context.language.queries().resolved(import_id)?;

            let source = self
                .0
                .exports(&resolved)
                .filter(|(name, file_id, _)| filter.matches(name) && *file_id == import_id);

            for (name, file_id, item_id) in source {
                if let Some(item) = suggested_candidate(self.0, context, name, file_id, item_id)? {
                    items.push(item);
                }
            }
        }

        Ok(())
    }
}

/// Yields items for implicit Prim.
pub struct Prim<N>(pub N);

impl<N: Namespace> CompletionSource for Prim<N> {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let source = self.0.exports(context.prim_resolved);
        let source = source.filter(move |(name, _, _)| filter.matches(name));

        for (name, file_id, item_id) in source {
            let mut item = item_spec::<N>(context, name, file_id, item_id);
            item.label_description("Prim".to_string());
            items.push(item.build())
        }

        Ok(())
    }
}

fn qualified_candidate<N: Namespace>(
    context: &CompletionContext<impl crate::AnalyzerHost>,
    qualifier: &str,
    name: &SmolStr,
    import_id: FileId,
    file_id: FileId,
    item_id: N::ItemId,
) -> Result<Option<CompletionItem>, AnalyzerError> {
    let Some(module_name) = module_name(context, import_id)? else {
        return Ok(None);
    };

    let mut item = item_spec::<N>(context, name, file_id, item_id);

    item.label_detail(format!(" (import {module_name} as {qualifier})"));
    item.label_description(module_name.to_string());

    item.edit_text(format!("{qualifier}.{name}"));
    item.sort_text(format!("{module_name}.{name}"));

    let new_text = format!("import {module_name} as {qualifier}\n");
    if let Some(import_edit) = context.insert_import_edit(new_text) {
        item.additional_text_edits(vec![import_edit]);
    }

    Ok(Some(item.build()))
}

/// Yields suggestions for a qualifier that no import declares.
pub struct QualifiedSuggestions<'a, N>(pub N, pub &'a str);

impl<N: Namespace> CompletionSource for QualifiedSuggestions<'_, N> {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        let prefix = self.1;
        let has_prim = context
            .resolved
            .qualified
            .values()
            .flatten()
            .any(|import| import.file == context.prim_id);

        let file_ids = context.language.source_files().filter(move |&id| {
            let not_self = id != context.current_file;
            let not_prim = id != context.prim_id;
            not_self && (not_prim || has_prim)
        });

        for import_id in file_ids {
            let indexed = context.language.queries().indexed(import_id)?;

            if indexed.name.as_ref().is_some_and(|module_name| {
                let filter = PerfectSegmentFuzzy(module_name);
                !filter.matches(prefix)
            }) {
                continue;
            }

            let resolved = context.language.queries().resolved(import_id)?;

            let source = self.0.exports(&resolved).filter(|(name, _, _)| filter.matches(name));

            for (name, file_id, item_id) in source {
                if let Some(item) =
                    qualified_candidate::<N>(context, prefix, name, import_id, file_id, item_id)?
                {
                    items.push(item);
                }
            }
        }

        Ok(())
    }
}

/// Yields module names in the workspace.
pub struct WorkspaceModules;

impl CompletionSource for WorkspaceModules {
    type T = ();

    fn collect_into<F: Filter>(
        &self,
        context: &CompletionContext<impl crate::AnalyzerHost>,
        filter: F,
        items: &mut Vec<CompletionItem>,
    ) -> Result<Self::T, AnalyzerError> {
        for id in context.language.source_files() {
            let Some(module_name) = module_name(context, id)? else {
                continue;
            };

            if !filter.matches(&module_name) {
                continue;
            }

            let mut item = CompletionItemSpec::new(
                module_name.to_string(),
                context.range,
                CompletionItemKind::Module,
                CompletionResolveData::Import(id),
            );

            item.label_description(module_name.to_string());

            items.push(item.build())
        }

        Ok(())
    }
}
