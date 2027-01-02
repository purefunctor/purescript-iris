//! Module-level references and lazy binding requirements.

use std::cell::OnceCell;

use building_types::QueryResult;
use functional::initializers::{initializer_components, initializer_postorder};
use functional::optimize::for_each_expression_child;
use functional::tree::{
    BinaryOperator, DeclarationKind, ExpressionId, ExpressionKind, Global, GlobalId, Module,
};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::convert::generator::render::global_file;
use crate::convert::generator::render::inline::is_abstraction;
use crate::convert::generator::render::partial::{Unavailable, inert};
use crate::convert::generator::render::references::GlobalTraversal;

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

pub fn instance_initializers<Q>(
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
    for ((_, expression), dependencies) in initializers.iter().zip(&mut initializer_dependencies) {
        traversal.visit(module, *expression, true, |global| {
            if let Some(&dependency) = initializer_positions.get(&global.id) {
                dependencies.push(dependency);
            }
        });
        dependencies.sort_unstable();
        dependencies.dedup();
    }

    let mut cyclic_instances = Vec::new();
    for component in initializer_components(&initializer_dependencies) {
        let depends_on_itself = component.first().is_some_and(|&position| {
            let dependencies = initializer_dependencies.get(position);
            dependencies.is_some_and(|dependencies| dependencies.contains(&position))
        });
        if component.len() == 1 && !depends_on_itself {
            continue;
        }

        let members = component.iter().filter_map(|&position| initializers.get(position));
        let members = members.map(|(declaration, _)| declaration.global.id).collect_vec();
        if members.iter().all(|id| matches!(id, GlobalId::Instance(_))) {
            cyclic_instances.extend(members);
        }
    }

    let entries = initializers.iter().zip(&mut initializer_dependencies);
    for ((declaration, expression), dependencies) in entries {
        dependencies.clear();
        if matches!(declaration.global.id, GlobalId::Instance(_)) {
            traversal.visit(module, *expression, false, |global| {
                if let Some(&dependency) = initializer_positions.get(&global.id) {
                    dependencies.push(dependency);
                }
            });
        }
    }

    let initial = initializer_positions.keys().copied().collect::<FxHashSet<_>>();
    let mut pending = initial.clone();
    for position in initializer_postorder(&initializer_dependencies) {
        let Some(&(declaration, root)) = initializers.get(position) else {
            unreachable!("invariant violated: postorder must refer to an initializer")
        };

        let id = declaration.global.id;
        if !matches!(id, GlobalId::Instance(_))
            || !matches!(module.storage[root].kind, ExpressionKind::Record { .. })
        {
            continue;
        }

        let unavailable = Unavailable { direct: &pending, through_call: &initial };
        if inert(queries, module, unavailable, partials, &[], root)? {
            direct.insert(id);
            pending.remove(&id);
        }
    }

    let lazy_instances = cyclic_instances.into_iter().filter(|id| !direct.contains(id));
    lazy.extend(lazy_instances);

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

    pub fn direct_calls(&self) -> impl Iterator<Item = GlobalId> {
        let storage = &self.module.storage;
        let reachable = self.reachable.get_or_init(|| reachable_expressions(self.module));
        reachable.iter().filter_map(|&id| {
            let ExpressionKind::Application { function, .. } = storage[id].kind else {
                return None;
            };
            let ExpressionKind::Global { global } = &storage[function].kind else {
                return None;
            };
            Some(global.id)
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
