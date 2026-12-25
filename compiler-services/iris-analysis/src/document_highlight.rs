use std::iter;

use building_types::QueryProxy;
use files::FileId;
use indexing::{
    ImportItemId, ImportKind, IndexedTermItemKind, IndexedTypeItemKind, TermItemId, TypeItemId,
};
use lowering::{
    BinderId, BinderKind, ExpressionId, ExpressionKind, LetBindingNameGroupId, RecordPunId,
    TermOperatorId, TermVariableResolution, TypeId, TypeKind, TypeOperatorId,
    TypeVariableBindingId, TypeVariableResolution,
};
use lsp_types::*;
use stabilizing::AstId;
use syntax::ast::AstNode;
use syntax::{SyntaxNode, SyntaxNodePtr};

use crate::nominal::NamedItem;
use crate::position::{PositionEncoding, Utf8Range};
use crate::references::ReferenceSyntax;
use crate::{AnalyzerContext, AnalyzerError, common, locate, position};

pub fn implementation(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    uri: Uri,
    position: Position,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let current_file = {
        let uri = uri.as_str();
        context.file_id(uri).ok_or(AnalyzerError::NonFatal)?
    };

    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let position = positions.protocol_position_to_utf8(position).ok_or(AnalyzerError::NonFatal)?;

    let located = locate::locate(context.queries(), current_file, &positions, position)?;
    match located {
        locate::Located::ImportItem(import_id) => {
            highlight_import(context, current_file, import_id)
        }
        locate::Located::Binder(binder_id) => highlight_binder(context, current_file, binder_id),
        locate::Located::Expression(expression_id) => {
            highlight_expression(context, current_file, expression_id)
        }
        locate::Located::Type(type_id) => highlight_type(context, current_file, type_id),
        locate::Located::TermItem(term_id) => {
            highlight_file_term(context, current_file, current_file, term_id)
        }
        locate::Located::TypeItem(type_id) => {
            highlight_file_type(context, current_file, current_file, type_id)
        }
        locate::Located::InstanceItem(item_id) => {
            let indexed = context.queries().indexed(current_file)?;
            let mut highlights = Vec::new();
            push_name_highlight(
                context,
                current_file,
                &mut highlights,
                Some(indexed.items[item_id].id),
                position::instance_declaration_name_range,
            )?;
            Ok(finish_highlights(highlights))
        }
        locate::Located::DeriveItem(item_id) => {
            let indexed = context.queries().indexed(current_file)?;
            let mut highlights = Vec::new();
            push_name_highlight(
                context,
                current_file,
                &mut highlights,
                Some(indexed.items[item_id].id),
                position::declaration_name_range,
            )?;
            Ok(finish_highlights(highlights))
        }
        locate::Located::LetBinding(let_binding_id) => {
            highlight_let(context, current_file, let_binding_id)
        }
        locate::Located::BinderPun(pun_id) => highlight_binder_pun(context, current_file, pun_id),
        locate::Located::ExpressionPun(pun_id) => {
            highlight_expression_pun(context, current_file, pun_id)
        }
        locate::Located::TermOperator(operator_id) => {
            highlight_term_operator(context, current_file, operator_id)
        }
        locate::Located::TypeOperator(operator_id) => {
            highlight_type_operator(context, current_file, operator_id)
        }
        locate::Located::TermReference(file_id, term_id) => {
            highlight_file_term(context, current_file, file_id, term_id)
        }
        locate::Located::TypeReference(file_id, type_id) => {
            highlight_file_type(context, current_file, file_id, type_id)
        }
        locate::Located::InstanceHead(file_id, type_id) => {
            highlight_file_type(context, current_file, file_id, type_id)
        }
        locate::Located::TypeVariableBinding(binding_id) => {
            highlight_type_variable(context, current_file, binding_id)
        }
        locate::Located::ModuleName(_)
        | locate::Located::InstanceMember(_, _)
        | locate::Located::RecordAccessLabel(_)
        | locate::Located::RecordField(_)
        | locate::Located::RecordUpdate(_)
        | locate::Located::DoStatement(_)
        | locate::Located::Nothing => Ok(None),
    }
}

fn highlight_import(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    import_id: ImportItemId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let target = common::import_item_target(context.queries(), current_file, import_id)?;

    let mut highlights = match target {
        NamedItem::Term(file_id, term_id) => {
            highlight_file_term(context, current_file, file_id, term_id)?
        }
        NamedItem::Type(file_id, type_id) => {
            highlight_file_type(context, current_file, file_id, type_id)?
        }
    }
    .unwrap_or_default();

    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let root = parsed.syntax_node();
    let stabilized = context.queries().stabilized(current_file)?;

    let ptr = stabilized.ast_ptr(import_id).ok_or(AnalyzerError::NonFatal)?;
    let node = ptr.try_to_node(&root).ok_or(AnalyzerError::NonFatal)?;

    highlights.extend(
        position::import_item_name_range(&positions, node)
            .and_then(|range| document_highlight(&content, context.position_encoding(), range)),
    );

    Ok(finish_highlights(highlights))
}

fn highlight_binder(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    binder_id: BinderId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let stabilized = context.queries().stabilized(current_file)?;
    let lowered = context.queries().lowered(current_file)?;

    let kind = lowered.tree.get_binder_kind(binder_id).ok_or(AnalyzerError::NonFatal)?;

    if let BinderKind::Constructor { resolution: Some((file_id, term_id)), .. } = kind {
        return highlight_file_term(context, current_file, *file_id, *term_id);
    }

    let root = parsed.syntax_node();
    let ptr = stabilized.syntax_ptr(binder_id).ok_or(AnalyzerError::NonFatal)?;

    let mut highlights: Vec<DocumentHighlight> = Vec::new();

    highlights.extend(
        position::binder_name_range(&positions, &root, &ptr)
            .or_else(|| locate::syntax_range(&positions, &root, &ptr))
            .and_then(|range| document_highlight(&content, context.position_encoding(), range)),
    );

    for (expr_id, expr_kind) in lowered.tree.iter_expression() {
        if let ExpressionKind::Variable {
            resolution: Some(TermVariableResolution::Binder(id)), ..
        } = expr_kind
            && *id == binder_id
        {
            highlights.extend(
                locate::id_range(&positions, &parsed, &stabilized, expr_id).and_then(|range| {
                    document_highlight(&content, context.position_encoding(), range)
                }),
            );
        }
    }

    for (pun_id, resolution) in lowered.tree.iter_expression_pun() {
        if let TermVariableResolution::Binder(id) = resolution
            && id == binder_id
        {
            highlights.extend(locate::id_range(&positions, &parsed, &stabilized, pun_id).and_then(
                |range| document_highlight(&content, context.position_encoding(), range),
            ));
        }
    }

    Ok(finish_highlights(highlights))
}

fn highlight_expression(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    expression_id: ExpressionId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;
    let kind = lowered.tree.get_expression_kind(expression_id).ok_or(AnalyzerError::NonFatal)?;

    match kind {
        ExpressionKind::Constructor { resolution: Some((file_id, term_id)) }
        | ExpressionKind::OperatorName { resolution: Some((file_id, term_id)) } => {
            highlight_file_term(context, current_file, *file_id, *term_id)
        }
        ExpressionKind::Variable { resolution: Some(resolution), .. } => match resolution {
            TermVariableResolution::Binder(binder_id) => {
                highlight_binder(context, current_file, *binder_id)
            }
            TermVariableResolution::Let(let_binding_id) => {
                highlight_let(context, current_file, *let_binding_id)
            }
            TermVariableResolution::Reference(file_id, term_id) => {
                highlight_file_term(context, current_file, *file_id, *term_id)
            }
            TermVariableResolution::RecordPun(pun_id) => {
                highlight_binder_pun(context, current_file, *pun_id)
            }
        },
        _ => Ok(None),
    }
}

fn highlight_type(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    type_id: TypeId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;
    let kind = lowered.tree.get_type_kind(type_id).ok_or(AnalyzerError::NonFatal)?;

    match kind {
        TypeKind::Constructor { resolution: Some((file_id, type_id)) }
        | TypeKind::Operator { resolution: Some((file_id, type_id)) } => {
            highlight_file_type(context, current_file, *file_id, *type_id)
        }
        TypeKind::Variable {
            resolution: Some(TypeVariableResolution::Forall(binding_id)), ..
        } => highlight_type_variable(context, current_file, *binding_id),
        _ => Ok(None),
    }
}

fn highlight_type_variable(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    binding_id: TypeVariableBindingId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let stabilized = context.queries().stabilized(current_file)?;
    let lowered = context.queries().lowered(current_file)?;

    let mut highlights = Vec::new();
    push_name_highlight(
        context,
        current_file,
        &mut highlights,
        Some(binding_id),
        position::type_variable_binding_name_range,
    )?;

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

        highlights
            .extend(locate::id_range(&positions, &parsed, &stabilized, type_id).and_then(
                |range| document_highlight(&content, context.position_encoding(), range),
            ));
    }

    Ok(finish_highlights(highlights))
}

fn highlight_file_term(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    file_id: FileId,
    term_id: TermItemId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let root = parsed.syntax_node();
    let stabilized = context.queries().stabilized(current_file)?;
    let lowered = context.queries().lowered(current_file)?;
    let indexed = context.queries().indexed(current_file)?;
    let resolved = context.queries().resolved(current_file)?;

    let mut highlights = Vec::new();

    let references = lowered.references.of_term(file_id, term_id).iter();
    highlights.extend(references.filter_map(|reference| {
        let range = reference.text_range(&root, &stabilized)?;
        let range = positions.text_range_to_protocol(range)?;
        Some(DocumentHighlight { range, kind: None })
    }));

    let unqualified = resolved.unqualified.values();
    let qualified = resolved.qualified.values();

    for imports in iter::chain(unqualified, qualified) {
        for import in imports {
            for (name, f_id, t_id, kind) in import.iter_terms() {
                if kind != ImportKind::Hidden
                    && (f_id, t_id) == (file_id, term_id)
                    && let Some(indexed_import) = indexed.imports.get(&import.id)
                    && let Some(import_item_id) = indexed_import.terms.get(name)
                {
                    highlights.extend(stabilized.ast_ptr(*import_item_id).and_then(|ptr| {
                        let node = ptr.try_to_node(&root)?;
                        let range = position::import_item_name_range(&positions, node)?;
                        document_highlight(&content, context.position_encoding(), range)
                    }));
                }
            }
        }
    }

    if file_id == current_file
        && let Some(definition_highlights) = term_item_highlights(context, current_file, term_id)?
    {
        highlights.extend(definition_highlights);
    }

    Ok(finish_highlights(highlights))
}

fn highlight_file_type(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    file_id: FileId,
    type_id: TypeItemId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let root = parsed.syntax_node();
    let stabilized = context.queries().stabilized(current_file)?;
    let lowered = context.queries().lowered(current_file)?;
    let indexed = context.queries().indexed(current_file)?;
    let resolved = context.queries().resolved(current_file)?;

    let mut highlights = Vec::new();

    let references = lowered.references.of_type(file_id, type_id).iter();
    highlights.extend(references.filter_map(|reference| {
        let range = reference.text_range(&root, &stabilized)?;
        let range = positions.text_range_to_protocol(range)?;
        Some(DocumentHighlight { range, kind: None })
    }));

    for imports in resolved.unqualified.values().chain(resolved.qualified.values()) {
        for import in imports {
            for (name, f_id, t_id, kind) in import.iter_types().chain(import.iter_classes()) {
                if kind != ImportKind::Hidden
                    && (f_id, t_id) == (file_id, type_id)
                    && let Some(indexed_import) = indexed.imports.get(&import.id)
                    && let Some((import_item_id, _)) = indexed_import.types.get(name)
                {
                    highlights.extend(stabilized.ast_ptr(*import_item_id).and_then(|ptr| {
                        let node = ptr.try_to_node(&root)?;
                        let range = position::import_item_name_range(&positions, node)?;
                        document_highlight(&content, context.position_encoding(), range)
                    }));
                }
            }
        }
    }

    if file_id == current_file
        && let Some(definition_highlights) = type_item_highlights(context, current_file, type_id)?
    {
        highlights.extend(definition_highlights);
    }

    Ok(finish_highlights(highlights))
}

fn highlight_term_operator(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    operator_id: TermOperatorId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;
    let (file_id, term_id) =
        lowered.tree.get_term_operator(operator_id).ok_or(AnalyzerError::NonFatal)?;
    highlight_file_term(context, current_file, file_id, term_id)
}

fn highlight_type_operator(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    operator_id: TypeOperatorId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;
    let (file_id, type_id) =
        lowered.tree.get_type_operator(operator_id).ok_or(AnalyzerError::NonFatal)?;
    highlight_file_type(context, current_file, file_id, type_id)
}

fn highlight_let(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    let_binding_id: LetBindingNameGroupId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let stabilized = context.queries().stabilized(current_file)?;
    let lowered = context.queries().lowered(current_file)?;

    let root = parsed.syntax_node();
    let binding = lowered.tree.get_let_binding_group(let_binding_id);

    let mut highlights: Vec<DocumentHighlight> = Vec::new();

    if let Some(signature) = binding.signature {
        let ptr = stabilized.syntax_ptr(signature).ok_or(AnalyzerError::NonFatal)?;
        highlights.extend(
            position::let_binding_signature_name_range(&positions, &root, &ptr)
                .or_else(|| locate::syntax_range(&positions, &root, &ptr))
                .and_then(|range| document_highlight(&content, context.position_encoding(), range)),
        );
    }

    for &equation in binding.equations.iter() {
        let ptr = stabilized.syntax_ptr(equation).ok_or(AnalyzerError::NonFatal)?;
        highlights.extend(
            position::let_binding_equation_name_range(&positions, &root, &ptr)
                .or_else(|| locate::syntax_range(&positions, &root, &ptr))
                .and_then(|range| document_highlight(&content, context.position_encoding(), range)),
        );
    }

    for (expr_id, expr_kind) in lowered.tree.iter_expression() {
        if let ExpressionKind::Variable {
            resolution: Some(TermVariableResolution::Let(id)), ..
        } = expr_kind
            && *id == let_binding_id
        {
            highlights.extend(
                locate::id_range(&positions, &parsed, &stabilized, expr_id).and_then(|range| {
                    document_highlight(&content, context.position_encoding(), range)
                }),
            );
        }
    }

    for (pun_id, resolution) in lowered.tree.iter_expression_pun() {
        if let TermVariableResolution::Let(id) = resolution
            && id == let_binding_id
        {
            highlights.extend(locate::id_range(&positions, &parsed, &stabilized, pun_id).and_then(
                |range| document_highlight(&content, context.position_encoding(), range),
            ));
        }
    }

    Ok(finish_highlights(highlights))
}

fn highlight_binder_pun(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    pun_id: RecordPunId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let stabilized = context.queries().stabilized(current_file)?;
    let lowered = context.queries().lowered(current_file)?;

    let mut highlights = Vec::new();

    highlights.extend(
        locate::id_range(&positions, &parsed, &stabilized, pun_id)
            .and_then(|range| document_highlight(&content, context.position_encoding(), range)),
    );

    for (expression_id, expression_kind) in lowered.tree.iter_expression() {
        if let ExpressionKind::Variable {
            resolution: Some(TermVariableResolution::RecordPun(candidate_id)),
        } = expression_kind
            && *candidate_id == pun_id
        {
            highlights.extend(
                locate::id_range(&positions, &parsed, &stabilized, expression_id).and_then(
                    |range| document_highlight(&content, context.position_encoding(), range),
                ),
            );
        }
    }

    for (expression_pun_id, resolution) in lowered.tree.iter_expression_pun() {
        if let TermVariableResolution::RecordPun(candidate_id) = resolution
            && candidate_id == pun_id
        {
            highlights.extend(
                locate::id_range(&positions, &parsed, &stabilized, expression_pun_id).and_then(
                    |range| document_highlight(&content, context.position_encoding(), range),
                ),
            );
        }
    }

    Ok(finish_highlights(highlights))
}

fn highlight_expression_pun(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    pun_id: RecordPunId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let lowered = context.queries().lowered(current_file)?;
    match lowered.tree.get_expression_pun(pun_id).ok_or(AnalyzerError::NonFatal)? {
        TermVariableResolution::Binder(binder_id) => {
            highlight_binder(context, current_file, binder_id)
        }
        TermVariableResolution::Let(let_binding_id) => {
            highlight_let(context, current_file, let_binding_id)
        }
        TermVariableResolution::RecordPun(pun_id) => {
            highlight_binder_pun(context, current_file, pun_id)
        }
        TermVariableResolution::Reference(file_id, term_id) => {
            highlight_file_term(context, current_file, file_id, term_id)
        }
    }
}

fn term_item_highlights(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    term_id: TermItemId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let indexed = context.queries().indexed(current_file)?;

    let mut highlights = Vec::new();

    macro_rules! push_name_highlights {
        ($range:expr; $($id:expr),+ $(,)?) => {
            $(
                push_name_highlight(
                    context,
                    current_file,
                    &mut highlights,
                    $id,
                    $range,
                )?;
            )+
        };
    }

    match &indexed.items[term_id].kind {
        IndexedTermItemKind::ClassMember { id, .. } => {
            push_name_highlights!(position::class_member_name_range; Some(*id));
        }
        IndexedTermItemKind::Constructor { id, .. } => {
            push_name_highlights!(position::data_constructor_name_range; Some(*id));
        }
        IndexedTermItemKind::Foreign { id } => {
            push_name_highlights!(position::declaration_name_range; Some(*id));
        }
        IndexedTermItemKind::Operator { id } => {
            push_name_highlights!(position::infix_operator_range; Some(*id));
        }
        IndexedTermItemKind::Value { signature, equations } => {
            push_name_highlights!(position::declaration_name_range; *signature);

            for &equation in equations {
                push_name_highlights!(position::declaration_name_range; Some(equation));
            }
        }
    }

    Ok(finish_highlights(highlights))
}

fn type_item_highlights(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    type_id: TypeItemId,
) -> Result<Option<Vec<DocumentHighlight>>, AnalyzerError> {
    let indexed = context.queries().indexed(current_file)?;

    let mut highlights = Vec::new();

    macro_rules! push_name_highlights {
        ($range:expr; $($id:expr),+ $(,)?) => {
            $(
                push_name_highlight(
                    context,
                    current_file,
                    &mut highlights,
                    $id,
                    $range,
                )?;
            )+
        };
    }

    match indexed.items[type_id].kind {
        IndexedTypeItemKind::Data { signature, equation, role, .. } => {
            push_name_highlights!(position::declaration_name_range; signature, equation, role);
        }
        IndexedTypeItemKind::Newtype { signature, equation, role, .. } => {
            push_name_highlights!(position::declaration_name_range; signature, equation, role);
        }
        IndexedTypeItemKind::Synonym { signature, equation } => {
            push_name_highlights!(position::declaration_name_range; signature, equation);
        }
        IndexedTypeItemKind::Class { signature, declaration, .. } => {
            push_name_highlights!(position::declaration_name_range; signature, declaration);
        }
        IndexedTypeItemKind::Foreign { id, role } => {
            push_name_highlights!(position::declaration_name_range; Some(id), role);
        }
        IndexedTypeItemKind::Operator { id } => {
            push_name_highlights!(position::infix_operator_range; Some(id));
        }
    }

    Ok(finish_highlights(highlights))
}

fn push_name_highlight<T>(
    context: &AnalyzerContext<impl crate::AnalyzerHost>,
    current_file: FileId,
    highlights: &mut Vec<DocumentHighlight>,
    id: Option<AstId<T>>,
    range: fn(&position::PositionConverter<'_>, &SyntaxNode, &SyntaxNodePtr) -> Option<Utf8Range>,
) -> Result<(), AnalyzerError>
where
    T: AstNode,
{
    let content = context.queries().content(current_file)?;
    let positions = position::PositionConverter::new(&content, context.position_encoding());
    let (parsed, _) = context.queries().parsed(current_file)?;
    let root = parsed.syntax_node();
    let stabilized = context.queries().stabilized(current_file)?;

    highlights.extend(id.and_then(|id| {
        let ptr = stabilized.syntax_ptr(id)?;
        let range = range(&positions, &root, &ptr)?;
        document_highlight(&content, context.position_encoding(), range)
    }));

    Ok(())
}

fn document_highlight(
    content: &str,
    encoding: PositionEncoding,
    range: Utf8Range,
) -> Option<DocumentHighlight> {
    let positions = position::PositionConverter::new(content, encoding);
    let range = positions.utf8_range_to_protocol(range)?;
    Some(DocumentHighlight { range, kind: None })
}

fn finish_highlights(mut highlights: Vec<DocumentHighlight>) -> Option<Vec<DocumentHighlight>> {
    highlights.sort_by_key(|DocumentHighlight { range, .. }| {
        (range.start.line, range.start.character, range.end.line, range.end.character)
    });
    highlights.dedup_by(|left, right| left.range == right.range);

    let has_highlights = !highlights.is_empty();
    has_highlights.then_some(highlights)
}
