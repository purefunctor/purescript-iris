//! Module-level references and lazy binding requirements.

use std::cell::OnceCell;

use functional::initializers::cyclic_initializers;
use functional::optimize::for_each_expression_child;
use functional::tree::{
    BinaryOperator, Declaration, DeclarationKind, ExpressionId, ExpressionKind, Global, GlobalId,
    Module,
};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

use super::global_file;
use super::inline::is_abstraction;
use super::references::GlobalTraversal;

pub(super) fn collect_module_references(module: &Module) -> Vec<Global> {
    let mut seen = FxHashSet::default();
    let mut globals = Vec::new();
    let mut traversal = GlobalTraversal::default();
    for declaration in module.declarations.iter() {
        let DeclarationKind::Value(expression) = declaration.kind else {
            continue;
        };
        traversal.visit(module, expression, true, |global| {
            if global_file(global.id) != module.file_id && seen.insert(global.id) {
                globals.push(global.clone());
            }
        });
    }
    globals
}

pub(super) fn delayed_instance(module: &Module, declaration: &Declaration) -> bool {
    if !matches!(declaration.global.id, GlobalId::Instance(_)) {
        return false;
    }

    let DeclarationKind::Value(root) = declaration.kind else { return false };
    let ExpressionKind::Record { fields } = &module.storage[root].kind else { return false };

    fields.iter().all(|field| {
        let kind = &module.storage[field.expression].kind;
        is_abstraction(kind) || matches!(kind, ExpressionKind::Literal { .. })
    })
}

pub(super) fn cyclic_instance_initializers(module: &Module) -> FxHashSet<GlobalId> {
    let initializers =
        module.declarations.iter().filter_map(|declaration| match declaration.kind {
            DeclarationKind::Value(expression)
                if !is_abstraction(&module.storage[expression].kind) =>
            {
                Some((declaration, expression))
            }
            DeclarationKind::Value(_)
            | DeclarationKind::Constructor { .. }
            | DeclarationKind::Foreign { .. } => None,
        });
    let initializers = initializers.collect_vec();

    let initializer_positions = initializers
        .iter()
        .enumerate()
        .map(|(position, (declaration, _))| (declaration.global.id, position));
    let initializer_positions = initializer_positions.collect::<FxHashMap<_, _>>();

    let mut initializer_dependencies = vec![Vec::new(); initializers.len()];
    let mut traversal = GlobalTraversal::default();
    for (position, (_, expression)) in initializers.iter().enumerate() {
        traversal.visit(module, *expression, true, |global| {
            if let Some(&dependency) = initializer_positions.get(&global.id) {
                initializer_dependencies[position].push(dependency);
            }
        });
        initializer_dependencies[position].sort_unstable();
        initializer_dependencies[position].dedup();
    }

    let cyclic_positions = cyclic_initializers(&initializer_dependencies);
    let mut lazy = FxHashSet::default();
    for ((declaration, _), cyclic) in initializers.into_iter().zip(cyclic_positions) {
        if !cyclic || delayed_instance(module, declaration) {
            continue;
        }
        if !matches!(declaration.global.id, GlobalId::Instance(_)) {
            return FxHashSet::default();
        }
        lazy.insert(declaration.global.id);
    }
    lazy
}

pub(super) struct ReachableExpressions<'m> {
    module: &'m Module,
    reachable: OnceCell<FxHashSet<ExpressionId>>,
}

impl<'m> ReachableExpressions<'m> {
    pub(super) fn new(module: &'m Module) -> ReachableExpressions<'m> {
        ReachableExpressions { module, reachable: OnceCell::new() }
    }

    pub(super) fn any(&self, mut predicate: impl FnMut(&ExpressionKind) -> bool) -> bool {
        let candidates = self.module.storage.expressions();
        let candidates = candidates.filter(|(_, expression)| predicate(&expression.kind));
        let mut candidates = candidates.map(|(expression, _)| expression).peekable();
        if candidates.peek().is_none() {
            return false;
        }

        let reachable = self.reachable.get_or_init(|| reachable_expressions(self.module));
        candidates.any(|expression| reachable.contains(&expression))
    }
}

fn reachable_expressions(module: &Module) -> FxHashSet<ExpressionId> {
    let roots = module.declarations.iter().filter_map(|declaration| match declaration.kind {
        DeclarationKind::Value(expression) => Some(expression),
        DeclarationKind::Constructor { .. } | DeclarationKind::Foreign { .. } => None,
    });

    let mut pending = roots.collect_vec();
    let mut reachable = FxHashSet::default();
    while let Some(expression) = pending.pop() {
        if reachable.insert(expression) {
            for_each_expression_child(&module.storage[expression].kind, |child| {
                pending.push(child);
            });
        }
    }
    reachable
}

pub(super) fn has_local_lazy_initializers(
    module: &Module,
    reachable: &ReachableExpressions<'_>,
) -> bool {
    reachable.any(|kind| {
        matches!(
            kind,
            ExpressionKind::Let { recursive: true, bindings, .. }
                if !bindings
                    .iter()
                    .all(|binding| is_abstraction(&module.storage[binding.expression].kind))
        )
    })
}

pub(super) fn has_runtime_operators(reachable: &ReachableExpressions<'_>) -> bool {
    reachable.any(|kind| {
        matches!(
            kind,
            ExpressionKind::Binary {
                operator: BinaryOperator::IntegerDivide | BinaryOperator::IntegerModulo,
                ..
            }
        )
    })
}
