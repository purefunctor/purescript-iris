use functional::optimize::for_each_expression_child;
use functional::tree::{
    EffExpression, EffectExpression, ExpressionId, ExpressionKind, Guard, LocalId, Module,
    PatternId, PatternKind,
};
use rustc_hash::FxHashSet;

pub(crate) fn free_locals(
    module: &Module,
    expression: ExpressionId,
    excluded: &[ExpressionId],
) -> Vec<LocalId> {
    let mut used = FxHashSet::default();
    let mut bound = FxHashSet::default();
    let mut pending = vec![expression];
    while let Some(expression) = pending.pop() {
        if excluded.contains(&expression) {
            continue;
        }

        let kind = &module.storage[expression].kind;
        match kind {
            ExpressionKind::Local { parameter } => {
                used.insert(parameter.id);
            }
            ExpressionKind::Abstraction { parameters, .. }
            | ExpressionKind::UncurriedAbstraction { parameters, .. } => {
                for &pattern in parameters.iter() {
                    pattern_locals(module, pattern, &mut bound);
                }
            }
            ExpressionKind::Case { alternatives, .. } => {
                for alternative in alternatives.iter() {
                    for &pattern in alternative.patterns.iter() {
                        pattern_locals(module, pattern, &mut bound);
                    }
                }
            }
            ExpressionKind::Guarded { alternatives } => {
                for alternative in alternatives.iter() {
                    for guard in alternative.guards.iter() {
                        if let Guard::Pattern { pattern, .. } = guard {
                            pattern_locals(module, *pattern, &mut bound);
                        }
                    }
                }
            }
            ExpressionKind::Let { bindings, .. } => {
                for binding in bindings.iter() {
                    bound.insert(binding.parameter.id);
                }
            }
            ExpressionKind::LetPattern { pattern, .. } => {
                pattern_locals(module, *pattern, &mut bound);
            }
            ExpressionKind::Effect { effect: EffectExpression::Bind { parameter, .. } } => {
                bound.insert(parameter.id);
            }
            ExpressionKind::Eff(EffExpression::Program { environment, .. }) => {
                bound.insert(environment.id);
            }
            ExpressionKind::Eff(EffExpression::Catch { parameter, .. }) => {
                bound.insert(parameter.id);
            }
            _ => {}
        }
        for_each_expression_child(kind, |child| pending.push(child));
    }
    let mut free = used.into_iter().filter(|local| !bound.contains(local)).collect::<Vec<_>>();
    free.sort();
    free
}

pub(crate) fn pattern_locals(module: &Module, pattern: PatternId, locals: &mut FxHashSet<LocalId>) {
    let mut pending = vec![pattern];
    while let Some(pattern) = pending.pop() {
        match &module.storage[pattern].kind {
            PatternKind::Variable(parameter) => {
                locals.insert(parameter.id);
            }
            PatternKind::Named { parameter, pattern } => {
                locals.insert(parameter.id);
                pending.push(*pattern);
            }
            PatternKind::Wildcard | PatternKind::Literal(_) => {}
            PatternKind::Array(patterns) | PatternKind::Constructor { arguments: patterns, .. } => {
                pending.extend(patterns.iter().copied());
            }
            PatternKind::Record(fields) => {
                pending.extend(fields.iter().map(|field| field.pattern));
            }
        }
    }
}
