use functional::optimize::for_each_expression_child;
use functional::tree::{
    EffectExpression, ExpressionId, ExpressionKind, GlobalId, Guard, Module, PatternId, PatternKind,
};

pub(super) fn visit_references(
    module: &Module,
    expression: ExpressionId,
    eager: bool,
    visit: &mut impl FnMut(GlobalId, bool),
) {
    let kind = &module.storage[expression].kind;
    match kind {
        ExpressionKind::Async(_) => {
            unreachable!("invariant violated: Async program was not lowered to steps")
        }
        ExpressionKind::Global { global } | ExpressionKind::Constructor { global } => {
            visit(global.id, eager);
        }
        ExpressionKind::Abstraction { body, .. }
        | ExpressionKind::UncurriedAbstraction { body, .. } => {
            visit_references(module, *body, false, visit);
        }
        ExpressionKind::Effect { effect: EffectExpression::Bind { action, body, .. } } => {
            visit_references(module, *action, eager, visit);
            visit_references(module, *body, false, visit);
        }
        ExpressionKind::Case { scrutinees, alternatives } => {
            for &scrutinee in scrutinees.iter() {
                visit_references(module, scrutinee, eager, visit);
            }
            for alternative in alternatives.iter() {
                for &pattern in alternative.patterns.iter() {
                    visit_pattern_references(module, pattern, visit);
                }
                visit_references(module, alternative.expression, eager, visit);
            }
        }
        ExpressionKind::Guarded { alternatives } => {
            for alternative in alternatives.iter() {
                for guard in alternative.guards.iter() {
                    match guard {
                        Guard::Boolean(expression) => {
                            visit_references(module, *expression, eager, visit)
                        }
                        Guard::Pattern { expression, pattern } => {
                            visit_references(module, *expression, eager, visit);
                            visit_pattern_references(module, *pattern, visit);
                        }
                    }
                }
                visit_references(module, alternative.expression, eager, visit);
            }
        }
        ExpressionKind::LetPattern { pattern, value, body } => {
            visit_pattern_references(module, *pattern, visit);
            visit_references(module, *value, eager, visit);
            visit_references(module, *body, eager, visit);
        }
        _ => for_each_expression_child(kind, |child| visit_references(module, child, eager, visit)),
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
