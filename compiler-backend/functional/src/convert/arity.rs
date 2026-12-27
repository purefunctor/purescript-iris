use std::sync::Arc;

use rustc_hash::{FxHashMap, FxHashSet};

use crate::optimize::for_each_expression_child;
use crate::tree::{Declaration, DeclarationKind, ExpressionKind, GlobalId, PatternKind, Storage};

use super::inline::call;

pub(super) fn optimize(
    storage: &mut Storage,
    declarations: &mut Vec<Declaration>,
    directives: &FxHashMap<GlobalId, usize>,
    foreign_references: &FxHashSet<GlobalId>,
) {
    let mut functions = FxHashMap::default();
    let mut aliases = FxHashMap::default();
    let mut pending = Vec::new();
    for declaration in &*declarations {
        let DeclarationKind::Value(root) = declaration.kind else { continue };
        pending.push(root);

        let id = declaration.global.id;
        if declaration.exported
            || declaration.recursive_group.is_some()
            || directives.contains_key(&id)
        {
            continue;
        }

        if matches!(id, GlobalId::Generated(..))
            && let ExpressionKind::Global { global } = &storage[root].kind
            && foreign_references.contains(&global.id)
        {
            aliases.insert(id, global.clone());
            continue;
        }

        if !matches!(id, GlobalId::Term(..)) {
            continue;
        }

        let ExpressionKind::Abstraction { parameters, implicit: false, .. } = &storage[root].kind
        else {
            continue;
        };
        if !parameters.is_empty()
            && parameters.iter().all(|&p| matches!(storage[p].kind, PatternKind::Variable(_)))
        {
            functions.insert(id, (parameters.len(), Vec::new()));
        }
    }
    if functions.is_empty() && aliases.is_empty() {
        return;
    }

    let mut visits = vec![0u8; storage.expression_count()];
    while let Some(id) = pending.pop() {
        let count = &mut visits[id.into_raw().into_u32() as usize];
        if *count == 2 {
            continue;
        }
        *count += 1;

        let kind = &storage[id].kind;
        if let Some((function, arguments, _)) = call(storage, id)
            && let ExpressionKind::Global { global } = &storage[function].kind
            && let Some((arity, calls)) = functions.get_mut(&global.id)
            && arguments.len() == *arity
        {
            calls.push(id);
            pending.extend(arguments.iter().copied());
            continue;
        }

        if let ExpressionKind::Global { global } = kind {
            if let Some(target) = aliases.get(&global.id) {
                storage
                    .replace_expression_kind(id, ExpressionKind::Global { global: target.clone() });
                continue;
            }
            functions.remove(&global.id);
        }
        for_each_expression_child(kind, |child| pending.push(child));
    }

    declarations.retain(|declaration| {
        if aliases.contains_key(&declaration.global.id) {
            return false;
        }

        let Some((arity, calls)) = functions.get(&declaration.global.id) else { return true };
        let single = calls.len() == 1;
        if (*arity < 2 && !single) || calls.is_empty() {
            return true;
        }

        let DeclarationKind::Value(root) = declaration.kind else { unreachable!() };
        let ExpressionKind::Abstraction { parameters, body, .. } = &storage[root].kind else {
            unreachable!()
        };
        let parameters = Arc::clone(parameters);
        let body = *body;

        storage.replace_expression_kind(
            root,
            ExpressionKind::UncurriedAbstraction { parameters, body },
        );
        for &site in calls {
            let Some((function, arguments, synthetic)) = call(storage, site) else { continue };
            let kind = ExpressionKind::UncurriedApplication {
                function: if single { root } else { function },
                arguments: arguments.into_owned().into(),
                synthetic,
            };
            storage.replace_expression_kind(site, kind);
        }
        !single
    });
}
