use files::FileId;
use indexing::TermItemId;
use lowering::{
    ExpressionArgument, ExpressionId, ExpressionKind, LoweredModule, TermVariableResolution,
};
use resolving::ResolvedModule;
use stabilizing::StabilizedModule;
use syntax::ast::AstNode;
use syntax::{SyntaxKind, SyntaxNode, TextRange, TextSize, cst};

use crate::extract::AnnotationSyntaxRange;
use crate::refactor::{
    FileRefactorPlan, RefactorPlan, SkipReason, SkippedEntry, SourceEdit, module_errors,
};
use crate::{AnalyzerError, AnalyzerQueries};

const STYLEX_MODULE: &str = "Iris.StyleX";
const CLASS_NAME: &str = "className";

#[derive(Clone, Copy)]
struct StyleXTerms {
    file_id: FileId,
    props: TermItemId,
    class_name: TermItemId,
}

#[derive(Clone, Copy)]
struct PropsClassName {
    access: ExpressionId,
    application: ExpressionId,
    function: ExpressionId,
}

struct ModuleRewrite<'a> {
    file_id: FileId,
    content: &'a str,
    root: SyntaxNode,
    stabilized: &'a StabilizedModule,
    lowered: &'a LoweredModule,
    resolved: &'a ResolvedModule,
    prim: &'a ResolvedModule,
    terms: StyleXTerms,
}

pub fn rewrite_stylex_class_names<Queries>(
    engine: &Queries,
    files: impl IntoIterator<Item = FileId>,
) -> Result<RefactorPlan, AnalyzerError>
where
    Queries: AnalyzerQueries
        + iris_diagnostics::ExternalQueries
        + foreign_javascript::ForeignQueries
        + javascript::ModuleQueries,
{
    let mut plan = RefactorPlan::default();
    let Some(terms) = stylex_terms(engine)? else {
        return Ok(plan);
    };

    for file_id in files {
        if let Some(skipped) = module_errors(engine, file_id)? {
            plan.skipped.push(skipped);
            continue;
        }

        let (file_plan, skipped) = rewrite_module(engine, terms, file_id)?;
        if let Some(file_plan) = file_plan {
            plan.files.push(file_plan);
        }
        plan.skipped.extend(skipped);
    }
    Ok(plan)
}

fn stylex_terms(engine: &impl AnalyzerQueries) -> Result<Option<StyleXTerms>, AnalyzerError> {
    let Some(file_id) = engine.module_file(STYLEX_MODULE) else {
        return Ok(None);
    };

    let resolved = engine.resolved(file_id)?;
    let props = resolved.exports.lookup_term("props");
    let class_name = resolved.exports.lookup_term(CLASS_NAME);
    let (Some((_, props)), Some((_, class_name))) = (props, class_name) else {
        return Ok(None);
    };

    Ok(Some(StyleXTerms { file_id, props, class_name }))
}

fn rewrite_module(
    engine: &impl AnalyzerQueries,
    terms: StyleXTerms,
    file_id: FileId,
) -> Result<(Option<FileRefactorPlan>, Vec<SkippedEntry>), AnalyzerError> {
    let content = engine.content(file_id)?;
    let (parsed, _) = engine.parsed(file_id)?;
    let stabilized = engine.stabilized(file_id)?;
    let lowered = engine.lowered(file_id)?;
    let resolved = engine.resolved(file_id)?;
    let prim = engine.resolved(engine.prim_id())?;

    let module = ModuleRewrite {
        file_id,
        content: &content,
        root: parsed.syntax_node(),
        stabilized: &stabilized,
        lowered: &lowered,
        resolved: &resolved,
        prim: &prim,
        terms,
    };

    let calls = lowered
        .tree
        .iter_expression()
        .filter_map(|(access, kind)| props_class_name(&lowered, terms, access, kind));
    let calls = calls.collect::<Vec<_>>();

    let mut edits = Vec::new();
    let mut skipped = Vec::new();
    let mut calls_rewritten = 0;
    for call in calls {
        match module.rewrite(call) {
            Ok(call_edits) => {
                edits.extend(call_edits);
                calls_rewritten += 1;
            }
            Err(entry) => skipped.push(entry),
        }
    }

    edits.sort_by_key(|edit| (edit.start_byte, edit.end_byte));
    skipped.sort_by_key(|entry| entry.offset);

    if calls_rewritten == 0 {
        return Ok((None, skipped));
    }

    let file_plan = FileRefactorPlan {
        file_id,
        edits,
        signatures_added: 0,
        calls_rewritten,
        imports_added: 0,
        imports_updated: 0,
    };
    Ok((Some(file_plan), skipped))
}

fn props_class_name(
    lowered: &LoweredModule,
    terms: StyleXTerms,
    access: ExpressionId,
    kind: &ExpressionKind,
) -> Option<PropsClassName> {
    let ExpressionKind::RecordAccess { record: Some(record), labels: Some(labels) } = kind else {
        return None;
    };
    let [label] = labels.as_ref() else {
        return None;
    };
    if label.name != CLASS_NAME {
        return None;
    }

    let ExpressionKind::Parenthesized { parenthesized: Some(application) } =
        lowered.tree.get_expression_kind(*record)?
    else {
        return None;
    };
    let ExpressionKind::Application { function: Some(function), arguments } =
        lowered.tree.get_expression_kind(*application)?
    else {
        return None;
    };
    let [ExpressionArgument::Term(Some(_))] = arguments.as_ref() else {
        return None;
    };

    let ExpressionKind::Variable {
        resolution: Some(TermVariableResolution::Reference(file_id, term_id)),
    } = lowered.tree.get_expression_kind(*function)?
    else {
        return None;
    };
    if (*file_id, *term_id) != (terms.file_id, terms.props) {
        return None;
    }

    Some(PropsClassName { access, application: *application, function: *function })
}

impl ModuleRewrite<'_> {
    fn rewrite(&self, call: PropsClassName) -> Result<Vec<SourceEdit>, SkippedEntry> {
        let access = self.node(call.access);
        let application = self.node(call.application);
        let function = self.node(call.function);

        let access_range = self.syntax_range(&access);
        let application_range = self.syntax_range(&application);
        let function_range = self.syntax_range(&function);

        let skip = |reason, detail| SkippedEntry {
            file_id: self.file_id,
            offset: usize::from(access_range.start()),
            name: self.text(function_range).to_string(),
            reason,
            detail,
        };

        let name = cst::ExpressionVariable::cast(function)
            .and_then(|variable| variable.name())
            .expect("invariant violated: a resolved variable has no name");
        let name_token = name.lower().expect("invariant violated: a term variable has no name");
        let qualifier = name.qualifier().and_then(|qualifier| qualifier.text());
        let qualifier = qualifier.map(|token| token.text(self.content).trim_end_matches('.'));

        if !self.class_name_in_scope(call.access, qualifier) {
            let spelling = match qualifier {
                Some(qualifier) => format!("{qualifier}.{CLASS_NAME}"),
                None => CLASS_NAME.to_string(),
            };
            return Err(skip(SkipReason::NotInScope, Some(spelling)));
        }

        let opening = TextRange::new(access_range.start(), application_range.start());
        let closing = TextRange::new(application_range.end(), access_range.end());
        let application_text = self.text(application_range);
        let opening_is_bare =
            self.text(opening).strip_prefix('(').is_some_and(|rest| rest.trim().is_empty())
                && !application_text.starts_with("--")
                && !application_text.starts_with("{-");
        let closing_text =
            self.text(closing).chars().filter(|character| !character.is_whitespace());
        let closing_is_bare = closing_text.eq(").className".chars());
        if !opening_is_bare || !closing_is_bare {
            return Err(skip(SkipReason::EnclosedComment, None));
        }

        let multiline = application_text.contains('\n');
        let has_layout = application.tokens().any(|token| token.kind() == SyntaxKind::LAYOUT_START);
        if multiline && has_layout {
            return Err(skip(SkipReason::MultilineLayout, None));
        }

        let keep_parentheses = access.parent().is_some_and(|parent| {
            matches!(
                parent.kind(),
                SyntaxKind::ExpressionTermArgument
                    | SyntaxKind::ExpressionApplicationChain
                    | SyntaxKind::ExpressionRecordAccess
                    | SyntaxKind::ExpressionRecordUpdate
                    | SyntaxKind::ExpressionNegate
            )
        });

        let mut edits = Vec::with_capacity(3);
        if !keep_parentheses {
            edits.push(edit(opening, ""));
        }
        edits.push(edit(self.trim_start(name_token.text_range()), CLASS_NAME));
        edits.push(edit(closing, if keep_parentheses { ")" } else { "" }));
        Ok(edits)
    }

    fn class_name_in_scope(&self, access: ExpressionId, qualifier: Option<&str>) -> bool {
        if qualifier.is_none() {
            let scope = self.lowered.nodes.expression_node(access);
            let shadowed = scope
                .is_some_and(|node| self.lowered.graph.resolve_term(node, CLASS_NAME).is_some());
            if shadowed {
                return false;
            }
        }

        let resolution = self.resolved.lookup_term(self.prim, qualifier, CLASS_NAME);
        resolution == Some((self.terms.file_id, self.terms.class_name))
    }

    fn node(&self, id: ExpressionId) -> SyntaxNode {
        self.stabilized
            .syntax_ptr(id)
            .and_then(|pointer| pointer.try_to_node(&self.root))
            .expect("invariant violated: a lowered expression has no syntax node")
    }

    fn syntax_range(&self, node: &SyntaxNode) -> TextRange {
        let range = AnnotationSyntaxRange::from_node(node)
            .syntax
            .expect("invariant violated: an expression syntax node has no children");
        self.trim_start(range)
    }

    fn trim_start(&self, range: TextRange) -> TextRange {
        let text = self.text(range);
        let whitespace = text.len() - text.trim_start().len();
        let start = range.start() + TextSize::from(whitespace as u32);
        TextRange::new(start, range.end())
    }

    fn text(&self, range: TextRange) -> &str {
        &self.content[usize::from(range.start())..usize::from(range.end())]
    }
}

fn edit(range: TextRange, new_text: &str) -> SourceEdit {
    SourceEdit {
        start_byte: usize::from(range.start()),
        end_byte: usize::from(range.end()),
        new_text: new_text.to_string(),
    }
}
