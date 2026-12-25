use functional::optimize::for_each_expression_child;
use functional::tree::{
    EffectExpression, ExpressionId, ExpressionKind, Global, Guard, Module, PatternId, PatternKind,
};

enum Node {
    Expression(ExpressionId),
    Pattern(PatternId),
}

#[derive(Default)]
pub(super) struct GlobalTraversal {
    pending: Vec<Node>,
}

impl GlobalTraversal {
    pub(super) fn visit(
        &mut self,
        module: &Module,
        expression: ExpressionId,
        descend_abstractions: bool,
        mut visit: impl FnMut(&Global),
    ) {
        let pending = &mut self.pending;
        pending.push(Node::Expression(expression));
        while let Some(node) = pending.pop() {
            let start = pending.len();
            match node {
                Node::Pattern(pattern) => match &module.storage[pattern].kind {
                    PatternKind::Variable(_) | PatternKind::Wildcard | PatternKind::Literal(_) => {}
                    PatternKind::Named { pattern, .. } => pending.push(Node::Pattern(*pattern)),
                    PatternKind::Array(patterns) => {
                        pending.extend(patterns.iter().copied().map(Node::Pattern));
                    }
                    PatternKind::Record(fields) => {
                        pending.extend(fields.iter().map(|field| Node::Pattern(field.pattern)));
                    }
                    PatternKind::Constructor { global, arguments } => {
                        visit(global);
                        pending.extend(arguments.iter().copied().map(Node::Pattern));
                    }
                },
                Node::Expression(expression) => match &module.storage[expression].kind {
                    ExpressionKind::Eff(_) => {
                        unreachable!("invariant violated: Eff program was not lowered to steps")
                    }
                    ExpressionKind::Constructor { global } | ExpressionKind::Global { global } => {
                        visit(global);
                    }
                    ExpressionKind::Abstraction { .. }
                    | ExpressionKind::UncurriedAbstraction { .. }
                        if !descend_abstractions => {}
                    ExpressionKind::Effect { effect: EffectExpression::Bind { action, .. } }
                        if !descend_abstractions =>
                    {
                        pending.push(Node::Expression(*action));
                    }
                    ExpressionKind::Case { scrutinees, alternatives } if descend_abstractions => {
                        pending.extend(scrutinees.iter().copied().map(Node::Expression));
                        for alternative in alternatives.iter() {
                            pending.extend(alternative.patterns.iter().copied().map(Node::Pattern));
                            pending.push(Node::Expression(alternative.expression));
                        }
                    }
                    ExpressionKind::Guarded { alternatives } if descend_abstractions => {
                        for alternative in alternatives.iter() {
                            for guard in alternative.guards.iter() {
                                match guard {
                                    Guard::Boolean(expression) => {
                                        pending.push(Node::Expression(*expression))
                                    }
                                    Guard::Pattern { expression, pattern } => {
                                        pending.push(Node::Expression(*expression));
                                        pending.push(Node::Pattern(*pattern));
                                    }
                                }
                            }
                            pending.push(Node::Expression(alternative.expression));
                        }
                    }
                    ExpressionKind::LetPattern { pattern, value, body } if descend_abstractions => {
                        pending.push(Node::Pattern(*pattern));
                        pending.push(Node::Expression(*value));
                        pending.push(Node::Expression(*body));
                    }
                    kind => for_each_expression_child(kind, |child| {
                        pending.push(Node::Expression(child))
                    }),
                },
            }
            pending[start..].reverse();
        }
    }
}
