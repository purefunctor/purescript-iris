//! Module-level references and lazy binding requirements.

use std::cell::OnceCell;

use functional::initializers::cyclic_initializers;
use functional::optimize::for_each_expression_child;
use functional::tree::{
    BinaryOperator, Declaration, DeclarationKind, ExpressionId, ExpressionKind, GlobalId, Module,
};
use itertools::Itertools;
use rustc_hash::FxHashSet;

use super::inline::is_abstraction;

pub(super) fn cyclic_instance_initializers(
    module: &Module,
    values: &[&Declaration],
    lexical_dependencies: &[Vec<usize>],
) -> FxHashSet<GlobalId> {
    if !values.iter().any(|value| matches!(value.global.id, GlobalId::Instance(_))) {
        return FxHashSet::default();
    }
    let initializer_dependencies = values.iter().zip(lexical_dependencies).map(
        |(declaration, dependencies)| match declaration.kind {
            DeclarationKind::Value(expression)
                if !is_abstraction(&module.storage[expression].kind) =>
            {
                dependencies.clone()
            }
            _ => Vec::new(),
        },
    );
    let initializer_dependencies = initializer_dependencies.collect_vec();
    let cyclic_positions = cyclic_initializers(&initializer_dependencies);
    let cyclic_initializers = values
        .iter()
        .zip(cyclic_positions)
        .filter_map(|(declaration, cyclic)| cyclic.then_some(declaration.global.id))
        .collect::<FxHashSet<_>>();

    let mut global_ids = cyclic_initializers.iter();
    let all_initializers_are_instances =
        global_ids.all(|global_id| matches!(global_id, GlobalId::Instance(_)));
    if all_initializers_are_instances { cyclic_initializers } else { FxHashSet::default() }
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
        DeclarationKind::Constructor { .. } | DeclarationKind::Foreign => None,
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
