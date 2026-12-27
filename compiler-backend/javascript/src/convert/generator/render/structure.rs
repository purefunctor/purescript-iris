//! Module-level references and lazy binding requirements.

use std::cell::OnceCell;
use std::collections::BTreeMap;

use building_types::QueryResult;
use functional::initializers::{cyclic_initializers, initializer_postorder};
use functional::optimize::for_each_expression_child;
use functional::tree::{
    BinaryOperator, DeclarationKind, ExpressionId, ExpressionKind, FieldIdentity, Global, GlobalId,
    Module,
};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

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

pub(super) fn instance_initializers<Q>(
    queries: &Q,
    module: &Module,
    partials: &mut FxHashSet<ExpressionId>,
) -> QueryResult<(FxHashSet<GlobalId>, FxHashSet<GlobalId>)>
where
    Q: crate::ExternalQueries,
{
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

    let mut lazy = FxHashSet::default();
    let mut direct = FxHashSet::default();
    if !initializers.iter().any(|(d, _)| matches!(d.global.id, GlobalId::Instance(_))) {
        return Ok((lazy, direct));
    }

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

    let cyclic = cyclic_initializers(&initializer_dependencies);
    for (position, (declaration, expression)) in initializers.iter().enumerate() {
        let dependencies = &mut initializer_dependencies[position];
        dependencies.clear();
        if matches!(declaration.global.id, GlobalId::Instance(_)) {
            traversal.visit(module, *expression, false, |global| {
                if let Some(&dependency) = initializer_positions.get(&global.id) {
                    dependencies.push(dependency);
                }
            });
        }
    }

    let mut unavailable = initializer_positions.keys().copied().collect();
    'instances: for position in initializer_postorder(&initializer_dependencies) {
        let (declaration, root) = initializers[position];
        let id = declaration.global.id;
        if !matches!(id, GlobalId::Instance(_)) {
            continue;
        }

        let ExpressionKind::Record { fields } = &module.storage[root].kind else { continue };
        for field in fields.iter() {
            if !super::partial::inert(queries, module, &unavailable, partials, field.expression)? {
                continue 'instances;
            }
        }

        direct.insert(id);
        unavailable.remove(&id);
    }

    for ((declaration, _), cyclic) in initializers.into_iter().zip(cyclic) {
        let id = declaration.global.id;
        if !cyclic || direct.contains(&id) {
            continue;
        }
        if !matches!(id, GlobalId::Instance(_)) {
            lazy.clear();
            break;
        }
        lazy.insert(id);
    }

    Ok((lazy, direct))
}

pub(super) struct ReachableExpressions<'m> {
    module: &'m Module,
    reachable: OnceCell<FxHashSet<ExpressionId>>,
}

impl<'m> ReachableExpressions<'m> {
    pub(super) fn new(module: &'m Module) -> ReachableExpressions<'m> {
        ReachableExpressions { module, reachable: OnceCell::new() }
    }

    pub(super) fn repeated_constructors(&self) -> impl Iterator<Item = (&'m str, usize)> {
        let storage = &self.module.storage;
        let mut counts = BTreeMap::new();
        for (id, expression) in storage.expressions() {
            let ExpressionKind::Construct { constructor, arguments } = &expression.kind else {
                continue;
            };
            if arguments.is_empty() {
                continue;
            }

            let reachable = self.reachable.get_or_init(|| reachable_expressions(self.module));
            if reachable.contains(&id) {
                let name = storage.constructor_global(*constructor).item_name.as_str();
                *counts.entry((name, arguments.len())).or_insert(0) += 1;
            }
        }

        counts.into_iter().filter_map(|(key, count)| (count >= 4).then_some(key))
    }

    pub(super) fn repeated_records(
        &self,
    ) -> impl Iterator<Item = (Vec<&'m SmolStr>, Vec<ExpressionId>)> {
        let storage = &self.module.storage;
        let mut groups = BTreeMap::new();
        for (id, expression) in storage.expressions() {
            let ExpressionKind::Record { fields } = &expression.kind else { continue };
            if fields.is_empty()
                || fields.len() > 12
                || fields.iter().any(|field| {
                    !matches!(field.field.identity, FieldIdentity::Label(_))
                        || is_abstraction(&storage[field.expression].kind)
                })
            {
                continue;
            }

            let reachable = self.reachable.get_or_init(|| reachable_expressions(self.module));
            if reachable.contains(&id) {
                let labels = fields.iter().map(|field| &field.field.name).collect_vec();
                groups.entry(labels).or_insert_with(Vec::new).push(id);
            }
        }

        groups.into_iter().filter(|(labels, sites)| {
            let width = labels.iter().map(|name| name.len() + 1).sum::<usize>();
            let overhead = 20 + 4 * labels.len() + 2 * sites.len();
            sites.len() >= 4 && (sites.len() - 1) * width > overhead
        })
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
