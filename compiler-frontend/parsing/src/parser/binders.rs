use smallvec::SmallVec;
use syntax::{SyntaxKind, TokenSet};

use super::{Checkpoint, NodeMarker, Parser, generic, names, types};

/// Parses the `binder <-` prefix of binds in do statements and pattern guards.
pub(super) fn binder_left_arrow(p: &mut Parser) -> bool {
    let kind = p.nth(0);
    if names::LOWER.contains(kind) {
        let next = p.nth(1);
        if next == SyntaxKind::LEFT_ARROW {
            binder_atom(p, kind);
            p.consume();
            return true;
        }
        if !matches!(next, SyntaxKind::AT | SyntaxKind::DOUBLE_COLON)
            && !names::OPERATOR.contains(next)
        {
            return false;
        }
    }
    p.optional(|p| {
        binder(p, Step::Typed);
        p.expect(SyntaxKind::LEFT_ARROW);
    })
    .is_some()
}

pub(super) fn binder_1(p: &mut Parser) {
    binder(p, Step::Operators);
}

pub(super) fn binder_atom(p: &mut Parser, kind: SyntaxKind) {
    if names::LOWER.contains(kind) && !p.at_next(SyntaxKind::AT) {
        p.open(SyntaxKind::BinderVariable);
        p.consume();
        p.close(1);
    } else {
        binder(p, Step::Atom);
    }
}

enum Step {
    Typed,
    Annotation(NodeMarker),
    Operators,
    Operator(NodeMarker),
    Pair(Checkpoint),
    Operand,
    Constructor,
    Atom,
    Parenthesis,
    Named,
    Array,
    Record,
    Element,
    Field,
}

fn binder(p: &mut Parser, mut step: Step) {
    let mut stack = SmallVec::<[Step; 32]>::new();
    loop {
        match step {
            Step::Typed | Step::Operators => {
                if matches!(step, Step::Typed) {
                    stack.push(Step::Annotation(p.start()));
                }
                stack.push(Step::Operator(p.start()));
                step = Step::Operand;
                continue;
            }
            Step::Annotation(mut m) => {
                if p.eat(SyntaxKind::DOUBLE_COLON) {
                    types::type_(p);
                    m.end(p, SyntaxKind::BinderTyped);
                } else {
                    m.cancel(p);
                }
            }
            Step::Operator(mut m) => {
                if p.at_in(names::OPERATOR) {
                    if p.index == m.token_index {
                        p.error("Expected a pattern");
                    }
                    m.set_kind(p, SyntaxKind::BinderOperatorChain);
                    stack.push(operator_pair(p));
                    step = Step::Operand;
                    continue;
                }
                m.cancel(p);
            }
            Step::Pair(operand) => {
                operand.expect(p, "Expected a pattern");
                p.close(1);
                if p.at_in(names::OPERATOR) {
                    stack.push(operator_pair(p));
                    step = Step::Operand;
                    continue;
                }
                p.close(1);
            }
            Step::Operand => match p.nth(0) {
                SyntaxKind::MINUS => {
                    let mut m = p.start();
                    p.consume();
                    if p.eat(SyntaxKind::NUMBER) {
                        m.end(p, SyntaxKind::BinderNumber);
                    } else {
                        if !p.eat(SyntaxKind::INTEGER) {
                            p.error("Expected a number literal");
                        }
                        m.end(p, SyntaxKind::BinderInteger);
                    }
                }
                SyntaxKind::UPPER => {
                    p.open(SyntaxKind::BinderConstructor);
                    names::upper(p);
                    step = Step::Constructor;
                    continue;
                }
                _ => {
                    step = Step::Atom;
                    continue;
                }
            },
            Step::Constructor => {
                if p.at_in(BINDER_ATOM_START) {
                    stack.push(Step::Constructor);
                    step = Step::Atom;
                    continue;
                }
                p.close(1);
            }
            Step::Atom => match p.nth(0) {
                SyntaxKind::LEFT_PARENTHESIS => {
                    p.open(SyntaxKind::BinderParenthesized);
                    p.consume();
                    stack.push(Step::Parenthesis);
                    step = Step::Typed;
                    continue;
                }
                SyntaxKind::LEFT_SQUARE => {
                    p.open(SyntaxKind::BinderArray);
                    p.consume();
                    step = Step::Array;
                    continue;
                }
                SyntaxKind::LEFT_CURLY => {
                    p.open(SyntaxKind::BinderRecord);
                    p.consume();
                    step = Step::Record;
                    continue;
                }
                kind if names::LOWER.contains(kind) && p.at_next(SyntaxKind::AT) => {
                    p.open(SyntaxKind::BinderNamed);
                    p.consume();
                    p.consume();
                    stack.push(Step::Named);
                    step = Step::Atom;
                    continue;
                }
                kind => leaf(p, kind),
            },
            Step::Parenthesis => {
                p.expect(SyntaxKind::RIGHT_PARENTHESIS);
                p.close(1);
            }
            Step::Named => p.close(1),
            Step::Array | Step::Element => {
                if matches!(step, Step::Element) {
                    generic::separator(p, SyntaxKind::RIGHT_SQUARE);
                }
                if generic::next_element(p, BINDER_START, BINDER_ATOM_RECOVERY) {
                    stack.push(Step::Element);
                    step = Step::Typed;
                    continue;
                }
                p.close(1);
            }
            Step::Record | Step::Field => {
                if matches!(step, Step::Field) {
                    p.close(1);
                    generic::separator(p, SyntaxKind::RIGHT_CURLY);
                }
                if generic::next_field(p, BINDER_ATOM_RECOVERY) {
                    stack.push(Step::Field);
                    step = Step::Typed;
                    continue;
                }
                p.close(1);
            }
        }
        let Some(next) = stack.pop() else { return };
        step = next;
    }
}

fn operator_pair(p: &mut Parser) -> Step {
    p.open(SyntaxKind::BinderOperatorPair);
    p.open(SyntaxKind::TermOperator);
    names::operator(p);
    p.close(1);
    Step::Pair(p.checkpoint())
}

fn leaf(p: &mut Parser, kind: SyntaxKind) {
    let node = match kind {
        kind if names::LOWER.contains(kind) => SyntaxKind::BinderVariable,
        SyntaxKind::UPPER => SyntaxKind::BinderConstructor,
        SyntaxKind::UNDERSCORE => SyntaxKind::BinderWildcard,
        SyntaxKind::STRING | SyntaxKind::RAW_STRING => SyntaxKind::BinderString,
        SyntaxKind::CHAR => SyntaxKind::BinderChar,
        SyntaxKind::TRUE => SyntaxKind::BinderTrue,
        SyntaxKind::FALSE => SyntaxKind::BinderFalse,
        SyntaxKind::INTEGER => SyntaxKind::BinderInteger,
        SyntaxKind::NUMBER => SyntaxKind::BinderNumber,
        _ => return,
    };
    p.open(node);
    if kind == SyntaxKind::UPPER {
        names::upper(p);
    } else {
        p.consume();
    }
    p.close(1);
}

pub(super) const BINDER_ATOM_START: TokenSet = TokenSet::new(&[
    SyntaxKind::UPPER,
    SyntaxKind::UNDERSCORE,
    SyntaxKind::STRING,
    SyntaxKind::RAW_STRING,
    SyntaxKind::CHAR,
    SyntaxKind::TRUE,
    SyntaxKind::FALSE,
    SyntaxKind::INTEGER,
    SyntaxKind::NUMBER,
    SyntaxKind::LEFT_SQUARE,
    SyntaxKind::LEFT_CURLY,
    SyntaxKind::LEFT_PARENTHESIS,
])
.union(names::LOWER);

pub(super) const BINDER_START: TokenSet =
    BINDER_ATOM_START.union(TokenSet::new(&[SyntaxKind::MINUS]));

const BINDER_ATOM_RECOVERY: TokenSet = TokenSet::new(&[
    SyntaxKind::EQUAL,
    SyntaxKind::PIPE,
    SyntaxKind::RIGHT_ARROW,
    SyntaxKind::LAYOUT_SEPARATOR,
    SyntaxKind::LAYOUT_END,
]);
