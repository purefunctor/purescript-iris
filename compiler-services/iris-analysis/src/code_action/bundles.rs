use checking::core::{Type, TypeId as CheckedTypeId};
use files::FileId;
use indexing::{ImportKind, TypeItemId};
use lowering::{TypeId, TypeKind, TypeVariableResolution};
use lsp_types::{Code, Diagnostic, DiagnosticSeverity, Message, TextEdit};
use resolving::{ScopeSpelling, TypeNamespace};
use rustc_hash::FxHashSet;
use syntax::TextRange;

use crate::position::PositionConverter;
use crate::refactor::imports::{self, Importability};
use crate::{AnalyzerError, AnalyzerQueries, locate};

pub(crate) struct Suggestion {
    pub diagnostic: Diagnostic,
    pub edits: Vec<TextEdit>,
}

struct Constraint<'a> {
    id: TypeId,
    next: TypeId,
    range: TextRange,
    class: &'a str,
    member: &'a str,
    member_type: CheckedTypeId,
    row: &'a str,
    binding: TypeVariableResolution,
}

pub(crate) fn suggestions(
    queries: &impl AnalyzerQueries,
    file: FileId,
    positions: &PositionConverter<'_>,
) -> Result<Vec<Suggestion>, AnalyzerError> {
    let content = positions.content();
    let mut suggestions = Vec::new();
    if !content.contains("Has") {
        return Ok(suggestions);
    }
    let Some(effect) = queries.module_file("Iris.Effect") else { return Ok(suggestions) };
    let exports = &queries.resolved(effect)?.exports;
    let Some(has) = exports.lookup_class("Has") else { return Ok(suggestions) };
    let Some(operator) = exports.lookup_type("&") else { return Ok(suggestions) };
    let Some(bundle) = exports.lookup_type("Bundle") else { return Ok(suggestions) };
    let resolved = queries.resolved(file)?;
    let prim = queries.resolved(queries.prim_id())?;
    let (parsed, _) = queries.parsed(file)?;
    let root = parsed.syntax_node();
    let stabilized = queries.stabilized(file)?;
    let tree = &queries.lowered(file)?.tree;
    let checked = queries.checked(file)?;
    let range = |id| locate::id_text_range(&root, &stabilized, id);
    let constraints = tree.iter_type().filter_map(|(id, kind)| {
        let TypeKind::Constrained { constraint: Some(constraint), constrained: Some(next) } = *kind
        else {
            return None;
        };
        let TypeKind::ApplicationChain { function: Some(head), arguments } =
            tree.get_type_kind(constraint)?
        else {
            return None;
        };
        let TypeKind::Constructor { resolution: Some(class) } = tree.get_type_kind(*head)? else {
            return None;
        };
        let &[member, row] = arguments.as_ref() else { return None };
        if *class != has {
            return None;
        }
        let TypeKind::Variable { resolution: Some(binding), .. } = tree.get_type_kind(row)? else {
            return None;
        };
        let head = range(*head)?;
        let class = &content[head];
        let conflicts = |import: &resolving::ResolvedImport| {
            matches!(import.lookup_class("Has"), Some((file, item, kind))
                if kind != ImportKind::Hidden && (file, item) != has)
        };
        let ambiguous = match class.rsplit_once('.') {
            Some((alias, _)) => resolved.qualified.get(alias)?.iter().any(conflicts),
            None => resolved.unqualified.values().flatten().any(conflicts),
        };
        if ambiguous {
            return None;
        }
        let row = range(row)?;
        Some(Constraint {
            id,
            next,
            range: head.cover(row),
            class,
            member: &content[range(member)?],
            member_type: *checked.node_types.types.get(member)?,
            row: &content[row],
            binding: *binding,
        })
    });
    let mut constraints: Vec<_> = constraints.collect();
    if constraints.len() < 2 {
        return Ok(suggestions);
    }
    constraints.sort_unstable_by_key(|constraint| constraint.range.start());

    let mut import = None;
    let spelling =
        resolved.spell_type_item(&prim, operator.0, operator.1, "&", TypeNamespace::Type);
    let separator = match spelling {
        ScopeSpelling::Unqualified(_) => " & ".to_owned(),
        ScopeSpelling::Qualified { qualifier, .. } => format!(" {qualifier}.& "),
        ScopeSpelling::NotInScope => {
            if resolved.lookup_type(&prim, None, "&").is_some() {
                return Ok(suggestions);
            }
            let Importability::Importable(item) =
                imports::check_importable(queries, operator.0, operator.1)?
            else {
                return Ok(suggestions);
            };
            let plan =
                imports::plan_imports(content, &root, &stabilized, &resolved, &prim, &[item]);
            if plan.spellings.get(&operator).is_none_or(|name| name != "&") {
                return Ok(suggestions);
            }
            let Some(edit) = plan.edits.into_iter().next() else { return Ok(suggestions) };
            let Ok(offset) = syntax::TextSize::try_from(edit.start_byte) else {
                return Ok(suggestions);
            };
            let Some(range) = positions.text_range_to_protocol(TextRange::empty(offset)) else {
                return Ok(suggestions);
            };
            import = Some(TextEdit { range, new_text: edit.new_text });
            " & ".to_owned()
        }
    };

    for run in
        constraints.chunk_by(|left, right| left.next == right.id && left.binding == right.binding)
    {
        if run.len() < 2 {
            continue;
        }
        let first = &run[0];
        let span = first.range.cover(run[run.len() - 1].range);
        if content[span].contains("--") || content[span].contains("{-") {
            continue;
        }
        let mut seen = FxHashSet::default();
        if !run.iter().all(|item| valid_member(queries, item.member_type, bundle, &mut seen)) {
            continue;
        }
        let Some(range) = positions.text_range_to_protocol(span) else { continue };
        let members = run.iter().map(|constraint| constraint.member).collect::<Vec<_>>();
        let new_text = format!("{} ({}) {}", first.class, members.join(&separator), first.row);
        let diagnostic = Diagnostic {
            range,
            severity: Some(DiagnosticSeverity::Hint),
            source: Some("analyzer".to_owned()),
            code: Some(Code::String("BundleHasConstraints".to_owned())),
            message: Message::String(format!("Combine these constraints as `{new_text}`.")),
            ..Diagnostic::default()
        };
        let mut edits = vec![TextEdit { range, new_text }];
        edits.extend(import.clone());
        suggestions.push(Suggestion { diagnostic, edits });
    }
    Ok(suggestions)
}

fn valid_member(
    queries: &impl AnalyzerQueries,
    member: CheckedTypeId,
    bundle: (FileId, TypeItemId),
    seen: &mut FxHashSet<CheckedTypeId>,
) -> bool {
    let mut id = member;
    let mut arguments = Vec::new();
    loop {
        match *queries.lookup_type(id) {
            Type::Application(function, argument) => {
                arguments.push(argument);
                id = function;
            }
            Type::KindApplication(function, _) => id = function,
            Type::Constructor(file, item) if (file, item) == bundle => {
                return arguments.len() == 2
                    && arguments.into_iter().all(|id| valid_member(queries, id, bundle, seen));
            }
            Type::Constructor(..) => return seen.insert(member),
            _ => return false,
        }
    }
}
