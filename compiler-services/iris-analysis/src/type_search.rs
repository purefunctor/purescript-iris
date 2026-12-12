use std::collections::BTreeSet;

use checking::TypeId;
pub use checking::search::Rank;
use checking::search::Search;
use files::FileId;
use parsing::ParsedModule;
use syntax::ast::AstNode;
use syntax::{SyntaxKind, WalkEvent, cst};

use crate::nominal::NamedItem;
use crate::{AnalyzerError, AnalyzerQueries};

pub struct SearchMatch {
    pub name: String,
    pub item: NamedItem,
    pub rank: Rank,
}

const HEADER: &str = "module IrisSearch where\n";

fn parse(source: &str) -> Result<ParsedModule, AnalyzerError> {
    let lexed = lexing::lex(source);
    let (parsed, errors) = parsing::parse(&lexed, &lexing::layout(&lexed));
    if let Some(error) = errors.first() {
        return Err(AnalyzerError::InvalidType(error.message.to_string()));
    }
    Ok(parsed)
}

pub fn search(
    engine: &impl AnalyzerQueries,
    files: impl Iterator<Item = FileId>,
    signature: &str,
) -> Result<Vec<SearchMatch>, AnalyzerError> {
    let files = files.collect::<Vec<_>>();
    let signature = signature.trim();
    let query = query_source(engine, &files, signature)?;
    let mut search = Search::new(engine, &query, &parse(&query)?)?;
    let expected = search.signature()?.ok_or_else(|| {
        AnalyzerError::InvalidType(format!("Cannot resolve or kind-check '{signature}'"))
    })?;
    collect(engine, files.into_iter(), &search, expected, None)
}

fn query_source(
    engine: &impl AnalyzerQueries,
    files: &[FileId],
    signature: &str,
) -> Result<String, AnalyzerError> {
    let source = format!("{HEADER}foreign import query :: {signature}");
    let parsed = parse(&source)?;
    let statements = parsed.cst().statements();
    if statements.iter().flat_map(|statements| statements.children()).count() != 1 {
        return Err(AnalyzerError::InvalidType("Expected one type signature".into()));
    }

    let mut variables = Vec::new();
    let mut qualified = BTreeSet::new();
    let mut names = BTreeSet::new();
    for event in parsed.syntax_node().preorder() {
        let WalkEvent::Enter(node) = event else { continue };
        if matches!(node.kind(), SyntaxKind::TypeWildcard | SyntaxKind::TypeHole) {
            return Err(AnalyzerError::InvalidType("Use a type variable instead of a hole".into()));
        }
        if let Some(variable) = cst::TypeVariable::cast(node.clone()).and_then(|v| v.name_token()) {
            let name = variable.text(&source);
            let bound = node.ancestors().filter_map(cst::TypeForall::cast).any(|forall| {
                forall
                    .children()
                    .filter_map(|binder| binder.name())
                    .any(|binder| binder.text(&source) == name)
            });
            if !bound && !variables.contains(&name) {
                variables.push(name);
            }
        }
        let Some(name) = cst::QualifiedName::cast(node) else { continue };
        if let Some(prefix) = name.qualifier().and_then(|qualifier| qualifier.text()) {
            qualified.insert(prefix.text(&source).trim_end_matches('.'));
        } else if let Some(token) =
            name.upper().or_else(|| name.operator()).or_else(|| name.operator_name())
        {
            names.insert(token.text(&source).trim_matches(['(', ')']));
        }
    }

    let mut query = HEADER.to_string();
    for module in qualified {
        if module != "Prim" {
            query.push_str(&format!("import {module} as {module}\n"));
        }
    }
    let prim = engine.resolved(engine.prim_id())?;
    let mut imports = BTreeSet::new();
    for name in names {
        if prim.exports.lookup_type(name).is_some() || prim.exports.lookup_class(name).is_some() {
            continue;
        }
        let mut found = None;
        for &file in files {
            let resolved = engine.resolved(file)?;
            let exports = &resolved.exports;
            let Some(item) = exports.lookup_type(name).or_else(|| exports.lookup_class(name))
            else {
                continue;
            };
            if found.is_some_and(|previous| previous != item) {
                return Err(AnalyzerError::InvalidType(format!(
                    "Ambiguous name '{name}'. Qualify it with its module."
                )));
            }
            found = Some(item);
        }
        let Some((file, _)) = found else {
            return Err(AnalyzerError::InvalidType(format!("Unknown type or class '{name}'")));
        };
        if let Some(module) = &engine.indexed(file)?.name {
            imports.insert(module.clone());
        }
    }
    for module in imports {
        query.push_str(&format!("import {module}\n"));
    }
    query.push_str("foreign import query :: ");
    if !variables.is_empty() {
        query.push_str(&format!("forall {}. ", variables.join(" ")));
    }
    query.push_str(signature);
    Ok(query)
}

pub(crate) fn hole_search<Q: AnalyzerQueries>(engine: &Q) -> Result<Search<'_, Q>, AnalyzerError> {
    Ok(Search::new(engine, HEADER, &parse(HEADER)?)?)
}

pub(crate) fn collect<Q: AnalyzerQueries>(
    engine: &Q,
    files: impl Iterator<Item = FileId>,
    search: &Search<Q>,
    expected: TypeId,
    current: Option<FileId>,
) -> Result<Vec<SearchMatch>, AnalyzerError> {
    let mut results = Vec::new();
    for file in files {
        let indexed = engine.indexed(file)?;
        let Some(module) = &indexed.name else { continue };
        let resolved = engine.resolved(file)?;
        let checked = engine.checked(file)?;
        for (name, origin, term) in resolved.locals.iter_terms() {
            if current != Some(file) && resolved.exports.lookup_term(name) != Some((origin, term)) {
                continue;
            }
            let Some(candidate) = checked.lookup_term_item_type(term) else { continue };
            let Some(rank) = search.rank(expected, candidate, current.is_none())? else { continue };
            results.push(SearchMatch {
                name: format!("{module}.{name}"),
                item: NamedItem::Term(origin, term),
                rank,
            });
        }
    }
    results.sort_by(|left, right| (left.rank, &left.name).cmp(&(right.rank, &right.name)));
    Ok(results)
}
