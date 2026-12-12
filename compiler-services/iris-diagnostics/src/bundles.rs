use std::collections::HashSet;
use std::sync::Arc;

use building_types::{QueryProxy, QueryResult};
use checking::core::pretty::PrettyQueries;
use checking::core::{Type, TypeId as CheckedTypeId};
use files::FileId;
use indexing::{ImportKind, TypeItemId};
use lowering::{TypeId, TypeKind, TypeVariableResolution};
use resolving::{ResolvedModule, ScopeSpelling, TypeNamespace};
use stabilizing::StabilizedModule;
use syntax::TextRange;

use crate::{Diagnostic, Severity, Span, context};

pub struct BundleSuggestion {
    pub diagnostic: Diagnostic,
    pub replacement: String,
    pub import: Option<(FileId, TypeItemId)>,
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

pub fn bundle_suggestions<Q>(
    queries: &Q,
    file: FileId,
    content: &str,
) -> QueryResult<Vec<BundleSuggestion>>
where
    Q: PrettyQueries
        + QueryProxy<
            Stabilized = Arc<StabilizedModule>,
            Resolved = Arc<ResolvedModule>,
            Checked = Arc<checking::CheckedModule>,
        >,
{
    let mut suggestions = Vec::new();
    if !content.contains("Has") {
        return Ok(suggestions);
    }
    let effect = &queries.checked_core()?.iris_effect;
    let has = (effect.file_id, effect.has);
    let operator = (effect.file_id, effect.bundle_operator);
    let resolved = queries.resolved(file)?;
    let (parsed, _) = queries.parsed(file)?;
    let root = parsed.syntax_node();
    let stabilized = queries.stabilized(file)?;
    let tree = &queries.lowered(file)?.tree;
    let checked = queries.checked(file)?;
    let range = |id| {
        let node = stabilized.syntax_ptr(id)?.try_to_node(&root)?;
        context::significant_ranges(&node)
    };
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

    let prim = queries.resolved(queries.prim_id())?;
    let spelling =
        resolved.spell_type_item(&prim, operator.0, operator.1, "&", TypeNamespace::Type);
    let (separator, import) = match spelling {
        ScopeSpelling::Unqualified(_) => (" & ".to_owned(), None),
        ScopeSpelling::Qualified { qualifier, .. } => (format!(" {qualifier}.& "), None),
        ScopeSpelling::NotInScope => {
            if resolved.lookup_type(&prim, None, "&").is_some() {
                return Ok(suggestions);
            }
            (" & ".to_owned(), Some(operator))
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
        let mut seen = HashSet::new();
        if !run.iter().all(|item| valid_member(queries, item.member_type, effect.bundle, &mut seen))
        {
            continue;
        }
        let members = run.iter().map(|constraint| constraint.member).collect::<Vec<_>>();
        let replacement = format!("{} ({}) {}", first.class, members.join(&separator), first.row);
        let mut diagnostic = Diagnostic::new(
            Severity::Warning,
            "BundleHasConstraints",
            format!("Combine these constraints as `{replacement}`."),
            Span::new(span.start().into(), span.end().into()),
            "diagnostics",
        );
        if import.is_some() {
            diagnostic = diagnostic.with_hint("Import `type (&)` from `Iris.Effect`.");
        }
        suggestions.push(BundleSuggestion { diagnostic, replacement, import });
    }
    Ok(suggestions)
}

fn valid_member(
    queries: &impl PrettyQueries,
    member: CheckedTypeId,
    bundle: CheckedTypeId,
    seen: &mut HashSet<CheckedTypeId>,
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
            Type::Constructor(..) if id == bundle => {
                return arguments.len() == 2
                    && arguments.into_iter().all(|id| valid_member(queries, id, bundle, seen));
            }
            Type::Constructor(..) => return seen.insert(member),
            _ => return false,
        }
    }
}
