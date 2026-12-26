use syntax::{SyntaxKind, TokenSet};

use super::{NodeMarker, Parser, binders, expressions, generic, types};

const BINDING_START: TokenSet = expressions::EXPRESSION_START.union(binders::BINDER_START);

enum Body {
    Pattern,
    Unconditional,
    Guarded(SyntaxKind),
}

enum Step {
    Guard(SyntaxKind),
    Result(NodeMarker, Body),
}

enum Scope {
    Equation,
    Let,
    Where,
}

pub(super) struct Where {
    scope: Scope,
    body: Body,
}

pub(super) struct Pending {
    step: Step,
    scope: Scope,
}

pub(super) fn equation(p: &mut Parser, separator: SyntaxKind) -> Pending {
    Pending { step: equation_body(p, separator), scope: Scope::Equation }
}

pub(super) fn let_binding_statements(p: &mut Parser) -> Option<Pending> {
    let step = start_block(p)?;
    Some(Pending { step, scope: Scope::Let })
}

fn start_block(p: &mut Parser) -> Option<Step> {
    p.open(SyntaxKind::LetBindingStatements);
    p.expect(SyntaxKind::LAYOUT_START);
    next_statement(p)
}

fn next_statement(p: &mut Parser) -> Option<Step> {
    while p.at_in(BINDING_START) {
        let mut m = p.start();
        match p.optional(generic::signature_or_equation_head) {
            Some(true) => {
                types::type_(p);
                m.end(p, SyntaxKind::LetBindingSignature);
                generic::finish_statement(p, "Unexpected tokens in let binding statement");
            }
            Some(false) => {
                m.set_kind(p, SyntaxKind::LetBindingEquation);
                return Some(equation_body(p, SyntaxKind::EQUAL));
            }
            None => {
                m.set_kind(p, SyntaxKind::LetBindingPattern);
                binders::binder_1(p);
                p.expect(SyntaxKind::EQUAL);
                return Some(Step::Result(p.start(), Body::Pattern));
            }
        }
    }
    p.expect(SyntaxKind::LAYOUT_END);
    p.close(1);
    None
}

#[inline(always)]
fn equation_body(p: &mut Parser, separator: SyntaxKind) -> Step {
    if p.at(SyntaxKind::PIPE) {
        p.open(SyntaxKind::Conditionals);
        p.open(SyntaxKind::PatternGuarded);
        p.consume();
        pattern_guards(p, separator)
    } else {
        p.open(SyntaxKind::Unconditional);
        p.expect(separator);
        Step::Result(p.start(), Body::Unconditional)
    }
}

fn pattern_guards(p: &mut Parser, separator: SyntaxKind) -> Step {
    while !p.at(separator) && !p.at_eof() {
        if p.at_in(BINDING_START) {
            let mut m = p.start();
            let kind = if binders::binder_left_arrow(p) {
                SyntaxKind::PatternGuardBinder
            } else {
                SyntaxKind::PatternGuardExpression
            };
            m.set_kind(p, kind);
            return Step::Guard(separator);
        }
        if p.at(SyntaxKind::LAYOUT_SEPARATOR) || p.at(SyntaxKind::LAYOUT_END) {
            break;
        }
        p.error_recover("Unexpected token in pattern guards");
    }
    p.expect(separator);
    Step::Result(p.start(), Body::Guarded(separator))
}

#[inline(always)]
pub(super) fn resume(p: &mut Parser, mut pending: Pending) -> Option<Pending> {
    let mut body = match pending.step {
        Step::Guard(separator) => {
            p.close(1);
            generic::separator(p, separator);
            pending.step = pattern_guards(p, separator);
            return Some(pending);
        }
        Step::Result(mut m, body) => {
            if p.eat(SyntaxKind::WHERE) {
                m.set_kind(p, SyntaxKind::WhereExpression);
                if let Some(step) = start_block(p) {
                    p.wheres.push(Where { scope: pending.scope, body });
                    pending.scope = Scope::Where;
                    pending.step = step;
                    return Some(pending);
                }
                p.close(1);
            } else {
                m.end_non_empty(p, SyntaxKind::WhereExpression);
            }
            body
        }
    };
    loop {
        match body {
            Body::Pattern => (),
            Body::Unconditional => p.close(1),
            Body::Guarded(separator) => {
                p.close(1);
                if p.at(SyntaxKind::PIPE) {
                    p.open(SyntaxKind::PatternGuarded);
                    p.consume();
                    pending.step = pattern_guards(p, separator);
                    return Some(pending);
                }
                p.close(1);
            }
        }
        if matches!(pending.scope, Scope::Equation) {
            return None;
        }
        p.close(1);
        generic::finish_statement(p, "Unexpected tokens in let binding statement");
        if let Some(step) = next_statement(p) {
            pending.step = step;
            return Some(pending);
        }
        if matches!(pending.scope, Scope::Let) {
            return None;
        }
        let parent = p.wheres.pop().unwrap();
        pending.scope = parent.scope;
        body = parent.body;
        p.close(1);
    }
}
