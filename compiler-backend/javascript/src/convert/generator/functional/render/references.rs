use functional::optimize::for_each_expression_child;
use functional::tree::{
    EffectExpression, ExpressionId, ExpressionKind, GlobalId, Guard, Module, PatternId, PatternKind,
};

pub(super) fn visit_references(
    module: &Module,
    expression: ExpressionId,
    eager: bool,
    visit: &mut impl FnMut(GlobalId, bool),
    layout: &mut impl FnMut(ExpressionId, bool),
) -> bool {
    let kind = &module.storage[expression].kind;
    let inline = match kind {
        ExpressionKind::Async(_) => {
            unreachable!("invariant violated: Async program was not lowered to steps")
        }
        ExpressionKind::Global { global } | ExpressionKind::Constructor { global } => {
            visit(global.id, eager);
            true
        }
        ExpressionKind::Abstraction { parameters, body, .. }
        | ExpressionKind::UncurriedAbstraction { parameters, body } => {
            visit_references(module, *body, false, visit, layout)
                && parameters.iter().all(|&pattern| pattern_can_inline(module, pattern))
        }
        ExpressionKind::Effect { effect: EffectExpression::Bind { action, body, .. } } => {
            visit_references(module, *action, eager, visit, layout);
            visit_references(module, *body, false, visit, layout);
            false
        }
        ExpressionKind::Case { scrutinees, alternatives } => {
            for &scrutinee in scrutinees.iter() {
                visit_references(module, scrutinee, eager, visit, layout);
            }
            for alternative in alternatives.iter() {
                for &pattern in alternative.patterns.iter() {
                    visit_pattern_references(module, pattern, visit);
                }
                visit_references(module, alternative.expression, eager, visit, layout);
            }
            false
        }
        ExpressionKind::Guarded { alternatives } => {
            for alternative in alternatives.iter() {
                for guard in alternative.guards.iter() {
                    match guard {
                        Guard::Boolean(expression) => {
                            visit_references(module, *expression, eager, visit, layout);
                        }
                        Guard::Pattern { expression, pattern } => {
                            visit_references(module, *expression, eager, visit, layout);
                            visit_pattern_references(module, *pattern, visit);
                        }
                    }
                }
                visit_references(module, alternative.expression, eager, visit, layout);
            }
            false
        }
        ExpressionKind::LetPattern { pattern, value, body } => {
            visit_pattern_references(module, *pattern, visit);
            visit_references(module, *value, eager, visit, layout);
            visit_references(module, *body, eager, visit, layout);
            false
        }
        _ => {
            let mut inline = !matches!(
                kind,
                ExpressionKind::RecordUpdate { .. }
                    | ExpressionKind::Let { .. }
                    | ExpressionKind::Effect { .. }
            );
            for_each_expression_child(kind, |child| {
                inline &= visit_references(module, child, eager, visit, layout);
            });
            inline
        }
    };
    layout(expression, inline);
    inline
}

fn pattern_can_inline(module: &Module, pattern: PatternId) -> bool {
    match &module.storage[pattern].kind {
        PatternKind::Variable(_) | PatternKind::Wildcard => true,
        PatternKind::Named { pattern, .. } => pattern_can_inline(module, *pattern),
        _ => false,
    }
}

fn visit_pattern_references(
    module: &Module,
    pattern: PatternId,
    visit: &mut impl FnMut(GlobalId, bool),
) {
    match &module.storage[pattern].kind {
        PatternKind::Variable(_) | PatternKind::Wildcard | PatternKind::Literal(_) => {}
        PatternKind::Named { pattern, .. } => visit_pattern_references(module, *pattern, visit),
        PatternKind::Array(patterns) => {
            for &pattern in patterns.iter() {
                visit_pattern_references(module, pattern, visit);
            }
        }
        PatternKind::Record(fields) => {
            for field in fields.iter() {
                visit_pattern_references(module, field.pattern, visit);
            }
        }
        PatternKind::Constructor { global, arguments } => {
            visit(global.id, false);
            for &pattern in arguments.iter() {
                visit_pattern_references(module, pattern, visit);
            }
        }
    }
}
