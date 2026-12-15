use std::sync::Arc;

use building_types::QueryResult;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::{TypeId, toolkit};
use crate::error::{CheckingError, ConstraintErrorKind};
use crate::evidence::{Evidence, EvidenceState, EvidenceVarId};
use crate::state::CheckState;
use crate::tree::{
    CheckedTree, DeclarationAbstraction, ExpressionId, ExpressionKind, TermDeclarationKind,
};

pub fn validate_sites(
    state: &mut CheckState,
    context: &CheckContext<impl ExternalQueries>,
) -> QueryResult<()> {
    if state.unique_sites.is_empty() {
        return Ok(());
    }

    let sites = collect_sites(state);
    let mut reported = FxHashSet::default();

    for (variable, crumbs) in std::mem::take(&mut state.unique_sites) {
        let kind = if let Some(&(signature, parameterized)) = sites.get(&variable) {
            let result = toolkit::inspect_quantified(state, context, signature)?.quantified;
            if !parameterized && toolkit::function_parts(state, context, result)?.is_none() {
                continue;
            }

            ConstraintErrorKind::ParameterizedUnique
        } else {
            ConstraintErrorKind::InvalidUniqueSite
        };

        if reported.insert((std::mem::discriminant(&kind), Arc::clone(&crumbs))) {
            state.checked.errors.push(CheckingError { kind: kind.into(), crumbs });
        }
    }

    Ok(())
}

fn collect_sites(state: &CheckState) -> FxHashMap<EvidenceVarId, (TypeId, bool)> {
    let tree = &state.checked.tree;
    let synthesized: FxHashSet<_> = state.unique_sites.iter().map(|(id, _)| *id).collect();
    let mut sites = FxHashMap::default();

    for (_, declaration) in tree.iter_terms() {
        let TermDeclarationKind::Value(value) = &tree[declaration].kind else { continue };
        let [equation] = &*value.equations else { continue };
        let [alternative] = &*equation.guarded_expression.alternatives else { continue };

        if !alternative.pattern_guards.is_empty() {
            continue;
        }

        let expression = alternative.where_expression.expression;
        let Some(variable) = single_key_argument(tree, expression, &synthesized) else { continue };

        let constrained = value
            .abstractions
            .iter()
            .any(|item| matches!(item, DeclarationAbstraction::Evidence { .. }));
        let parameterized = !equation.binders.is_empty() || constrained;

        sites.insert(variable, (tree[declaration].type_id, parameterized));
    }

    let evidence = &state.checked.evidence;
    for (_, entry) in evidence.variables() {
        if let EvidenceState::Solved(proof) = entry.state
            && let Evidence::Variable(representative) = evidence[proof]
        {
            sites.remove(&representative);
        }
    }

    sites
}

fn single_key_argument(
    tree: &CheckedTree,
    mut expression: ExpressionId,
    synthesized: &FxHashSet<EvidenceVarId>,
) -> Option<EvidenceVarId> {
    let mut site = None;

    loop {
        match tree[expression].kind {
            ExpressionKind::TermApplication { function, .. } => expression = function,
            ExpressionKind::EvidenceApplication { function, evidence, .. } => {
                if synthesized.contains(&evidence) && site.replace(evidence).is_some() {
                    return None;
                }

                expression = function;
            }
            _ => return site,
        }
    }
}
