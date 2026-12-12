use files::FileId;
use line_index::LineIndex;
use lsp_types::{Diagnostic, Uri};

use crate::code_action::bundles;
use crate::position::PositionConverter;
use crate::{AnalyzerContext, AnalyzerError, AnalyzerHost, common};

pub struct CollectedDiagnostics {
    pub uri: Uri,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn implementation<Host>(
    context: &AnalyzerContext<Host>,
    file_id: FileId,
) -> Result<CollectedDiagnostics, AnalyzerError>
where
    Host: AnalyzerHost,
    Host::Queries: iris_diagnostics::ExternalQueries
        + foreign_javascript::ForeignQueries
        + javascript::ModuleQueries,
{
    let queries = context.queries();
    let mut collected = iris_diagnostics::collect_diagnostics(queries, &[file_id])?;
    let collected = collected.pop().expect("one source file should produce one collection");
    let uri = common::file_uri(context, file_id)?;
    let position_encoding = context.position_encoding().into();
    let line_index = LineIndex::new(&collected.content);
    let diagnostics = collected.diagnostics().iter().filter_map(|diagnostic| {
        iris_diagnostics::to_lsp_diagnostic(diagnostic, &line_index, &uri, &position_encoding)
    });

    let mut diagnostics: Vec<_> = diagnostics.collect();
    if context.is_editable(file_id) {
        let positions = PositionConverter::with_line_index(
            &collected.content,
            &line_index,
            context.position_encoding(),
        );
        for suggestion in bundles::suggestions(queries, file_id, &positions)? {
            diagnostics.push(suggestion.diagnostic);
        }
    }
    Ok(CollectedDiagnostics { uri, diagnostics })
}
