use std::sync::Arc;

use functional::optimize::{call, for_each_expression_child, is_abstraction, local_uses};
use functional::tree::{
    Declaration, DeclarationKind, ExpressionKind, Global, GlobalId, InlineHint, PatternKind,
    Storage,
};
use rustc_hash::{FxHashMap, FxHashSet};

pub fn optimize(
    storage: &mut Storage,
    declarations: &mut Vec<Declaration>,
    directives: &FxHashMap<GlobalId, InlineHint>,
    foreign_references: &FxHashSet<GlobalId>,
    closures: &FxHashMap<GlobalId, usize>,
) {
    let mut functions = FxHashMap::default();
    let mut aliases = FxHashMap::default();
    let mut helpers = FxHashMap::default();
    let mut pending = Vec::new();

    for declaration in declarations.iter() {
        let DeclarationKind::Value(root) = declaration.kind else { continue };
        let id = declaration.global.id;
        if declaration.exported
            || declaration.recursive_group.is_some()
            || matches!(directives.get(&id), Some(InlineHint::Explicit(_)))
        {
            pending.push(root);
            continue;
        }

        if matches!(id, GlobalId::Generated(..)) {
            if let ExpressionKind::Global { global } = &storage[root].kind
                && foreign_references.contains(&global.id)
            {
                aliases.insert(id, Global::clone(global));
                continue;
            }

            if closures.contains_key(&id) || is_abstraction(storage, root) {
                helpers.insert(id, root);
                continue;
            }
        }

        pending.push(root);
        if !matches!(id, GlobalId::Term(..)) {
            continue;
        }

        let (function, evidence) = match &storage[root].kind {
            ExpressionKind::Abstraction { parameters, body, implicit: true } => {
                (*body, parameters.len())
            }
            _ => (root, 0),
        };
        let ExpressionKind::Abstraction { parameters, implicit: false, .. } =
            &storage[function].kind
        else {
            continue;
        };

        if !parameters.is_empty()
            && parameters.iter().all(|&p| matches!(storage[p].kind, PatternKind::Variable(_)))
        {
            functions.insert(id, (evidence + parameters.len(), evidence, Vec::new()));
        }
    }

    if functions.is_empty() && aliases.is_empty() && helpers.is_empty() {
        return;
    }

    let mut visits = vec![0u8; storage.expression_count()];
    while let Some(id) = pending.pop() {
        let index = id.into_raw().into_u32() as usize;
        let Some(count) = visits.get_mut(index) else {
            unreachable!("invariant violated: expression must have a visit counter")
        };

        if *count == 2 {
            continue;
        }
        *count += 1;

        let kind = &storage[id].kind;
        if let Some((function, arguments, _)) = call(storage, id)
            && let ExpressionKind::Global { global } = &storage[function].kind
            && let Some((arity, evidence, calls)) = functions.get_mut(&global.id)
            && arguments.len() == *arity
            && let Some((dictionaries, values)) = arguments.split_at_checked(*evidence)
            && dictionaries
                .iter()
                .all(|&argument| matches!(storage[argument].kind, ExpressionKind::TrivialEvidence))
        {
            calls.push(id);
            pending.extend(values.iter().copied());
            continue;
        }

        if let ExpressionKind::Global { global } = kind {
            if let Some(target) = aliases.get(&global.id) {
                storage.replace_expression_kind(
                    id,
                    ExpressionKind::Global { global: Global::clone(target) },
                );
                continue;
            }
            functions.remove(&global.id);
            if let Some(root) = helpers.remove(&global.id) {
                pending.push(root);
            }
        }
        for_each_expression_child(kind, |child| pending.push(child));
    }

    declarations.retain(|declaration| {
        let id = declaration.global.id;
        if aliases.contains_key(&id) || helpers.contains_key(&id) {
            return false;
        }

        let Some(&(arity, evidence, ref calls)) = functions.get(&id) else {
            return true;
        };

        let single = calls.len() == 1;
        if (arity < 2 && !single) || calls.is_empty() {
            return true;
        }

        let DeclarationKind::Value(root) = declaration.kind else {
            unreachable!("invariant violated: private function must be a value")
        };

        let function = match &storage[root].kind {
            ExpressionKind::Abstraction { parameters, body, implicit: true } => {
                for &pattern in parameters.iter() {
                    let PatternKind::Variable(parameter) = &storage[pattern].kind else {
                        return true;
                    };
                    if local_uses(storage, *body, parameter.id) != 0 {
                        return true;
                    }
                }
                *body
            }
            _ => root,
        };

        let ExpressionKind::Abstraction { parameters, body, .. } = &storage[function].kind else {
            unreachable!("invariant violated: private function must have an abstraction")
        };

        let parameters = Arc::clone(parameters);
        let body = *body;

        storage.replace_expression_kind(
            root,
            ExpressionKind::UncurriedAbstraction { parameters, body },
        );

        for &site in calls {
            let Some((function, arguments, synthetic)) = call(storage, site) else { continue };
            let Some(values) = arguments.get(evidence..) else {
                unreachable!("invariant violated: saturated call must supply all evidence")
            };

            let kind = ExpressionKind::UncurriedApplication {
                function: if single { root } else { function },
                arguments: Arc::from(values),
                synthetic,
            };
            storage.replace_expression_kind(site, kind);
        }

        !single
    });
}
