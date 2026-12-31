//! Module-level references and lazy binding requirements.

use std::cell::OnceCell;

use building_types::QueryResult;
use functional::initializers::{cyclic_initializers, initializer_postorder};
use functional::optimize::for_each_expression_child;
use functional::tree::{
    BinaryOperator, DeclarationKind, ExpressionId, ExpressionKind, Global, GlobalId, Module,
    RecordUpdate,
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

    let cyclic = cyclic_initializers(&initializer_dependencies);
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

    let mut unavailable = initializer_positions.keys().copied().collect();
    'instances: for position in initializer_postorder(&initializer_dependencies) {
        let Some(&(declaration, root)) = initializers.get(position) else {
            unreachable!("invariant violated: postorder must refer to an initializer")
        };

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

    pub fn discarded_values(&self) -> FxHashSet<ExpressionId> {
        let storage = &self.module.storage;
        let reachable = self.reachable.get_or_init(|| reachable_expressions(self.module));
        let mut definitions = FxHashMap::default();
        for &id in reachable {
            if let ExpressionKind::Let { bindings, .. } = &storage[id].kind {
                for binding in bindings.iter() {
                    definitions.insert(binding.parameter.id, binding.expression);
                }
            }
        }

        let mut pending = Vec::new();
        for declaration in self.module.declarations.iter() {
            if let DeclarationKind::Value(root) = declaration.kind {
                pending.push(root);
            }
        }

        let mut discarded = reachable.clone();
        'values: while let Some(id) = pending.pop() {
            if !discarded.remove(&id) {
                continue;
            }

            match &storage[id].kind {
                ExpressionKind::Let { body, .. } => pending.push(*body),
                ExpressionKind::Local { parameter } => {
                    if let Some(&definition) = definitions.get(&parameter.id) {
                        pending.push(definition);
                    }
                }
                ExpressionKind::Project { record, field } => {
                    let mut source = *record;
                    while let ExpressionKind::RecordUpdate { record, updates } =
                        &storage[source].kind
                    {
                        for update in updates.iter().rev() {
                            let (label, value) = match update {
                                RecordUpdate::Leaf { field, expression }
                                | RecordUpdate::Write { field, expression } => (field, *expression),
                                RecordUpdate::Branch { .. } => continue,
                            };
                            if label.identity == field.identity {
                                pending.push(value);
                                continue 'values;
                            }
                        }
                        source = *record;
                    }

                    if let ExpressionKind::Record { fields } = &storage[source].kind {
                        let selected = fields.iter().rfind(|f| f.field.identity == field.identity);
                        if let Some(entry) = selected {
                            pending.push(entry.expression);
                        }
                    } else {
                        pending.push(source);
                    }
                }
                kind => for_each_expression_child(kind, |child| pending.push(child)),
            }
        }

        discarded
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
