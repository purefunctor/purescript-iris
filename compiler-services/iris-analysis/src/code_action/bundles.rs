use building_types::QueryProxy;
use lsp_types::{CodeAction, CodeActionKind, CodeActionResponse, Range, TextEdit};
use syntax::TextRange;

use crate::code_action::{CodeActionRequest, workspace_edit};
use crate::refactor::imports::{self, Importability};
use crate::{AnalyzerError, AnalyzerHost};

pub(super) fn collect(
    request: &CodeActionRequest<impl AnalyzerHost>,
    range: Range,
    actions: &mut Vec<CodeActionResponse>,
) -> Result<(), AnalyzerError> {
    if !request.kinds.includes(&CodeActionKind::QuickFix)
        || !request.language.is_editable(request.file)
    {
        return Ok(());
    }
    let queries = request.language.queries();
    let file = request.file;
    let content = request.positions.content();
    let encoding = request.language.position_encoding().into();
    for suggestion in iris_diagnostics::bundle_suggestions(queries, file, content)? {
        let index = queries.line_index(file)?;
        let Some(diagnostic) = iris_diagnostics::to_lsp_diagnostic(
            &suggestion.diagnostic,
            &index,
            request.uri,
            &encoding,
        ) else {
            continue;
        };
        if range.start > diagnostic.range.end || diagnostic.range.start > range.end {
            continue;
        }
        let mut edits =
            vec![TextEdit { range: diagnostic.range, new_text: suggestion.replacement }];
        if let Some(operator) = suggestion.import {
            let Importability::Importable(item) =
                imports::check_importable(queries, operator.0, operator.1)?
            else {
                continue;
            };
            let (parsed, _) = queries.parsed(file)?;
            let root = parsed.syntax_node();
            let stabilized = queries.stabilized(file)?;
            let resolved = queries.resolved(file)?;
            let prim = queries.resolved(queries.prim_id())?;
            let plan =
                imports::plan_imports(content, &root, &stabilized, &resolved, &prim, &[item]);
            if plan.spellings.get(&operator).is_none_or(|name| name != "&") {
                continue;
            }
            let Some(edit) = plan.edits.into_iter().next() else { continue };
            let Ok(offset) = syntax::TextSize::try_from(edit.start_byte) else { continue };
            let Some(range) = request.positions.text_range_to_protocol(TextRange::empty(offset))
            else {
                continue;
            };
            edits.push(TextEdit { range, new_text: edit.new_text });
        }
        actions.push(CodeActionResponse::CodeAction(CodeAction {
            title: "Bundle Has constraints".to_owned(),
            kind: Some(CodeActionKind::QuickFix),
            diagnostics: Some(vec![diagnostic]),
            edit: Some(workspace_edit(request.uri, edits)),
            ..CodeAction::default()
        }));
    }
    Ok(())
}
