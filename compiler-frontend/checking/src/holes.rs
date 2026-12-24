use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use indexing::TermItemId;
use resolving::{ResolvedModule, UniqueLookup};
use rustc_hash::FxHashSet;
use smol_str::{SmolStr, format_smolstr};

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::matching;
use crate::core::constraint::matching::{MatchPattern, MatchType};
use crate::core::{TypeId, toolkit};
use crate::state::CheckState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoleBinding {
    pub name: SmolStr,
    pub type_id: TypeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermHole {
    pub type_id: TypeId,
    pub bindings: Arc<[HoleBinding]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeHole {
    pub type_id: TypeId,
    pub kind_id: TypeId,
    pub bindings: Arc<[HoleBinding]>,
}

pub fn constructor_spelling(
    resolved: &ResolvedModule,
    prim: &ResolvedModule,
    name: &SmolStr,
    file_id: FileId,
    term_id: TermItemId,
) -> Option<SmolStr> {
    let target = UniqueLookup::Unique(file_id, term_id);
    let lookup = |prefix| resolved.lookup_constructor(prim, prefix, name);
    if lookup(None) == target {
        return Some(SmolStr::clone(name));
    }

    let aliases = resolved.qualified.keys().map(SmolStr::as_str);
    let valid = aliases.filter(|alias| lookup(Some(alias)) == target);
    let alias = valid.min_by_key(|alias| (alias.chars().count(), *alias))?;
    Some(format_smolstr!("{alias}.{name}"))
}

pub fn refine_bindings<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    expected: TypeId,
    mut bindings: Vec<HoleBinding>,
) -> QueryResult<Arc<[HoleBinding]>>
where
    Q: ExternalQueries,
{
    bindings.sort_by(|left, right| left.name.cmp(&right.name));
    let expected = toolkit::without_constraints(state, context, expected)?;

    let mut relevant = Vec::new();
    for binding in &bindings {
        if binding_matches(state, context, binding.type_id, expected)? {
            relevant.push(HoleBinding::clone(binding));
        }
    }

    let selected = if relevant.is_empty() { bindings } else { relevant };
    Ok(Arc::from(selected))
}

fn binding_matches<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    candidate: TypeId,
    expected: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let inspected = toolkit::inspect_quantified(state, context, candidate)?;
    let candidate = toolkit::without_constraints(state, context, inspected.quantified)?;

    let pattern = inspected.binders.iter().map(|binder| binder.name);
    let pattern = pattern.collect::<FxHashSet<_>>();
    let pattern = MatchPattern::Quantified(&pattern);

    let matched = matching::types_match(state, context, pattern, expected, candidate)?;
    let MatchType::Match { bindings } = matched else { return Ok(false) };

    Ok(matching::verify_substitution(state, context, bindings)?.is_match())
}
