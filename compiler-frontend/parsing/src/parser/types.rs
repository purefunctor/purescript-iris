use smallvec::SmallVec;
use syntax::{SyntaxKind, TokenSet};

use super::{Checkpoint, Event, NodeMarker, Parser, names};

pub(super) fn type_(p: &mut Parser) {
    type_chain(p, Step::Type);
}

pub(super) fn type_3(p: &mut Parser) {
    type_chain(p, Step::Operators);
}

pub(super) fn type_5(p: &mut Parser) {
    type_chain(p, Step::Application);
}

pub(super) fn type_atom(p: &mut Parser) {
    let kind = p.nth(0);
    if matches!(kind, SyntaxKind::LEFT_PARENTHESIS | SyntaxKind::LEFT_CURLY) {
        type_chain(p, Step::Atom);
    } else {
        leaf(p, kind);
    }
}

enum Step {
    Type,
    Annotation(NodeMarker, usize),
    Arrows(usize),
    Arrow(NodeMarker, usize),
    Binding(usize, bool),
    Operators,
    Operator(NodeMarker),
    Pair(Checkpoint),
    Operand,
    Application,
    Function(NodeMarker),
    Argument,
    Atom,
    Parenthesis,
    Row(SyntaxKind),
    Item(SyntaxKind),
    Tail(SyntaxKind),
}

fn type_chain(p: &mut Parser, mut step: Step) {
    let mut stack = SmallVec::<[Step; 32]>::new();
    'parse: loop {
        match step {
            Step::Type => {
                let kind = p.nth(0);
                if (kind == SyntaxKind::UPPER || names::LOWER.contains(kind))
                    && !TYPE_CONTINUATION.contains(p.nth(1))
                {
                    leaf(p, kind);
                } else {
                    stack.push(Step::Annotation(p.start(), 0));
                    step = Step::Arrows(0);
                    continue;
                }
            }
            Step::Annotation(mut m, count) => {
                if p.eat(SyntaxKind::DOUBLE_COLON) {
                    m.set_kind(p, SyntaxKind::TypeKinded);
                    stack.push(Step::Annotation(p.start(), count + 1));
                    step = Step::Arrows(0);
                    continue;
                }
                m.cancel(p);
                p.close(count);
            }
            Step::Arrows(mut pending) => loop {
                let kind = p.nth(0);
                if kind == SyntaxKind::FORALL {
                    p.open(SyntaxKind::TypeForall);
                    p.consume();
                    pending += 1;
                    if let Some(closing) = type_variable_bindings(p) {
                        stack.push(Step::Binding(pending, closing));
                        step = Step::Type;
                        continue 'parse;
                    }
                    p.expect(SyntaxKind::PERIOD);
                    continue;
                }
                let arrow = p.start();
                if (kind == SyntaxKind::UPPER || names::LOWER.contains(kind))
                    && !TYPE_ATOM_START.union(names::OPERATOR).contains(p.nth(1))
                {
                    leaf(p, kind);
                } else {
                    let mut operator = p.start();
                    if let Some(resume) = operand(p, kind) {
                        stack.push(Step::Arrow(arrow, pending));
                        stack.push(Step::Operator(operator));
                        stack.push(resume);
                        step = Step::Atom;
                        continue 'parse;
                    }
                    if p.at_in(names::OPERATOR) {
                        stack.push(Step::Arrow(arrow, pending));
                        step = Step::Operator(operator);
                        continue 'parse;
                    }
                    operator.cancel(p);
                }
                if !finish_arrow(p, arrow) {
                    p.close(pending);
                    break;
                }
                pending += 1;
            },
            Step::Arrow(m, pending) => {
                if finish_arrow(p, m) {
                    step = Step::Arrows(pending + 1);
                    continue 'parse;
                }
                p.close(pending);
            }
            Step::Binding(pending, closing) => {
                if closing {
                    p.expect(SyntaxKind::RIGHT_PARENTHESIS);
                }
                p.close(1);
                if let Some(closing) = type_variable_bindings(p) {
                    stack.push(Step::Binding(pending, closing));
                    step = Step::Type;
                } else {
                    p.expect(SyntaxKind::PERIOD);
                    step = Step::Arrows(pending);
                }
                continue;
            }
            Step::Operators => {
                stack.push(Step::Operator(p.start()));
                step = Step::Operand;
                continue;
            }
            Step::Operand | Step::Application => {
                let kind = p.nth(0);
                let next = if matches!(step, Step::Application) {
                    application(p, kind)
                } else {
                    operand(p, kind)
                };
                if let Some(resume) = next {
                    stack.push(resume);
                    step = Step::Atom;
                    continue;
                }
            }
            Step::Operator(mut m) => {
                if p.at_in(names::OPERATOR) {
                    if m.token_index == p.index {
                        p.error("Expected a type");
                    }
                    m.set_kind(p, SyntaxKind::TypeOperatorChain);
                    stack.push(operator_pair(p));
                    step = Step::Operand;
                    continue;
                }
                m.cancel(p);
            }
            Step::Pair(operand) => {
                operand.expect(p, "Expected a type");
                p.close(1);
                if p.at_in(names::OPERATOR) {
                    stack.push(operator_pair(p));
                    step = Step::Operand;
                    continue;
                }
                p.close(1);
            }
            Step::Function(mut m) => {
                if p.at_in(TYPE_ATOM_START) {
                    m.set_kind(p, SyntaxKind::TypeApplicationChain);
                    step = Step::Argument;
                    continue;
                }
                m.cancel(p);
            }
            Step::Argument => {
                if arguments(p) {
                    stack.push(Step::Argument);
                    step = Step::Atom;
                    continue;
                }
            }
            Step::Atom => {
                if p.at(SyntaxKind::LEFT_CURLY) {
                    p.open(SyntaxKind::TypeRecord);
                    p.consume();
                    step = Step::Row(SyntaxKind::RIGHT_CURLY);
                } else if is_type_row(p) {
                    p.open(SyntaxKind::TypeRow);
                    p.consume();
                    step = Step::Row(SyntaxKind::RIGHT_PARENTHESIS);
                } else {
                    if is_kinded_type_variable(p) {
                        p.open(SyntaxKind::TypeKinded);
                        p.consume();
                        p.open(SyntaxKind::TypeParenthesized);
                        p.consume();
                        type_variable(p);
                        p.expect(SyntaxKind::RIGHT_PARENTHESIS);
                        p.close(1);
                        p.expect(SyntaxKind::DOUBLE_COLON);
                    } else {
                        p.open(SyntaxKind::TypeParenthesized);
                        p.consume();
                    }
                    stack.push(Step::Parenthesis);
                    step = Step::Type;
                }
                continue;
            }
            Step::Parenthesis => {
                p.expect(SyntaxKind::RIGHT_PARENTHESIS);
                p.close(1);
            }
            Step::Row(end) | Step::Item(end) => {
                if matches!(step, Step::Item(_)) {
                    p.close(1);
                    let kind = p.nth(0);
                    if kind == SyntaxKind::COMMA && (p.at_next(SyntaxKind::PIPE) || p.at_next(end))
                    {
                        p.error_recover("Unexpected trailing comma");
                    } else if kind != SyntaxKind::PIPE && kind != end {
                        p.expect(SyntaxKind::COMMA);
                    }
                }
                if let Some(next) = row_item(p, end) {
                    stack.push(next);
                    step = Step::Type;
                    continue;
                }
                p.expect(end);
                p.close(1);
            }
            Step::Tail(end) => {
                p.close(1);
                p.expect(end);
                p.close(1);
            }
        }
        let Some(next) = stack.pop() else { return };
        step = next;
    }
}

#[inline(always)]
fn finish_arrow(p: &mut Parser, mut m: NodeMarker) -> bool {
    match p.nth(0) {
        SyntaxKind::RIGHT_ARROW => m.set_kind(p, SyntaxKind::TypeArrow),
        SyntaxKind::RIGHT_THICK_ARROW => m.set_kind(p, SyntaxKind::TypeConstrained),
        _ => {
            m.cancel(p);
            return false;
        }
    }
    p.consume();
    true
}

#[inline(always)]
fn operand(p: &mut Parser, kind: SyntaxKind) -> Option<Step> {
    if kind == SyntaxKind::MINUS {
        leaf(p, kind);
        None
    } else {
        application(p, kind)
    }
}

#[inline(always)]
fn application(p: &mut Parser, kind: SyntaxKind) -> Option<Step> {
    if matches!(kind, SyntaxKind::LEFT_PARENTHESIS | SyntaxKind::LEFT_CURLY) {
        return Some(Step::Function(p.start()));
    }
    let mut m = p.start();
    leaf(p, kind);
    if !p.at_in(TYPE_ATOM_START) {
        m.cancel(p);
        return None;
    }
    m.set_kind(p, SyntaxKind::TypeApplicationChain);
    arguments(p).then_some(Step::Argument)
}

#[inline(always)]
fn arguments(p: &mut Parser) -> bool {
    let mut kind = p.nth(0);
    while TYPE_ATOM_START.contains(kind) {
        if matches!(kind, SyntaxKind::LEFT_PARENTHESIS | SyntaxKind::LEFT_CURLY) {
            return true;
        }
        leaf(p, kind);
        kind = p.nth(0);
    }
    p.close(1);
    false
}

fn operator_pair(p: &mut Parser) -> Step {
    p.open(SyntaxKind::TypeOperatorPair);
    p.open(SyntaxKind::TypeOperator);
    names::operator(p);
    p.close(1);
    Step::Pair(p.checkpoint())
}

#[inline(always)]
fn leaf(p: &mut Parser, kind: SyntaxKind) {
    match kind {
        kind if names::LOWER.contains(kind) => return type_variable(p),
        SyntaxKind::UPPER => {
            p.open(SyntaxKind::TypeConstructor);
            p.advance(Event::QualifiedName { kind: SyntaxKind::UPPER });
        }
        kind if names::OPERATOR_NAME.contains(kind) => {
            p.open(SyntaxKind::TypeOperatorName);
            names::operator_name(p);
        }
        SyntaxKind::MINUS | SyntaxKind::INTEGER => {
            p.open(SyntaxKind::TypeInteger);
            p.eat(SyntaxKind::MINUS);
            p.expect(SyntaxKind::INTEGER);
        }
        SyntaxKind::STRING | SyntaxKind::RAW_STRING => {
            p.open(SyntaxKind::TypeString);
            p.consume();
        }
        SyntaxKind::HOLE => {
            p.open(SyntaxKind::TypeHole);
            p.consume();
        }
        SyntaxKind::UNDERSCORE => {
            p.open(SyntaxKind::TypeWildcard);
            p.consume();
        }
        _ => return,
    }
    p.close(1);
}

#[inline(always)]
pub(super) fn type_variable(p: &mut Parser) {
    p.open(SyntaxKind::TypeVariable);
    p.advance(Event::Token { kind: SyntaxKind::LOWER });
    p.close(1);
}

pub(super) const TYPE_ATOM_START: TokenSet = TokenSet::new(&[
    SyntaxKind::UPPER,
    SyntaxKind::STRING,
    SyntaxKind::RAW_STRING,
    SyntaxKind::MINUS,
    SyntaxKind::INTEGER,
    SyntaxKind::OPERATOR_NAME,
    SyntaxKind::LEFT_PARENTHESIS,
    SyntaxKind::LEFT_CURLY,
    SyntaxKind::UNDERSCORE,
])
.union(names::LOWER);

const TYPE_CONTINUATION: TokenSet = TYPE_ATOM_START.union(names::OPERATOR).union(TokenSet::new(&[
    SyntaxKind::RIGHT_ARROW,
    SyntaxKind::RIGHT_THICK_ARROW,
    SyntaxKind::DOUBLE_COLON,
]));

const TYPE_VARIABLE_BINDING_START: TokenSet =
    TokenSet::new(&[SyntaxKind::AT, SyntaxKind::LEFT_PARENTHESIS]).union(names::LOWER);

const TYPE_VARIABLE_BINDING_RECOVERY: TokenSet =
    TokenSet::new(&[SyntaxKind::LAYOUT_SEPARATOR, SyntaxKind::LAYOUT_END]);

fn type_variable_bindings(p: &mut Parser) -> Option<bool> {
    loop {
        let kind = p.nth(0);
        if matches!(kind, SyntaxKind::PERIOD | SyntaxKind::END_OF_FILE)
            || TYPE_VARIABLE_BINDING_RECOVERY.contains(kind)
        {
            return None;
        }
        if !TYPE_VARIABLE_BINDING_START.contains(kind) {
            p.error_recover("Unexpected token in variable bindings");
            continue;
        }
        p.open(SyntaxKind::TypeVariableBinding);
        let closing = p.eat(SyntaxKind::LEFT_PARENTHESIS);
        p.eat(SyntaxKind::AT);
        p.expect_in(names::LOWER, SyntaxKind::LOWER, "Expected a lowercase identifier");
        if p.eat(SyntaxKind::DOUBLE_COLON) {
            return Some(closing);
        }
        if closing {
            p.expect(SyntaxKind::DOUBLE_COLON);
            p.expect(SyntaxKind::RIGHT_PARENTHESIS);
        }
        p.close(1);
    }
}

fn is_type_row(p: &Parser) -> bool {
    let next = p.nth(1);
    matches!(next, SyntaxKind::RIGHT_PARENTHESIS | SyntaxKind::PIPE)
        || (names::RECORD_LABEL.contains(next) && p.nth_at(2, SyntaxKind::DOUBLE_COLON))
}

fn is_kinded_type_variable(p: &Parser) -> bool {
    p.nth_at(1, SyntaxKind::LEFT_PARENTHESIS)
        && p.nth_at_in(2, names::LOWER)
        && p.nth_at(3, SyntaxKind::RIGHT_PARENTHESIS)
        && p.nth_at(4, SyntaxKind::DOUBLE_COLON)
}

const TYPE_ROW_RECOVERY: TokenSet = TokenSet::new(&[
    SyntaxKind::RIGHT_PARENTHESIS,
    SyntaxKind::LAYOUT_SEPARATOR,
    SyntaxKind::LAYOUT_END,
    SyntaxKind::END_OF_FILE,
]);

fn row_item(p: &mut Parser, end: SyntaxKind) -> Option<Step> {
    loop {
        let kind = p.nth(0);
        if names::RECORD_LABEL.contains(kind) {
            p.open(SyntaxKind::TypeRowItem);
            names::label(p);
            p.expect(SyntaxKind::DOUBLE_COLON);
            return Some(Step::Item(end));
        }
        if kind == SyntaxKind::PIPE {
            p.open(SyntaxKind::TypeRowTail);
            p.consume();
            return Some(Step::Tail(end));
        }
        if kind == end || TYPE_ROW_RECOVERY.contains(kind) {
            return None;
        }
        if end == SyntaxKind::RIGHT_CURLY {
            p.error_recover("Unexpected token in record");
        } else {
            p.error_recover("Unexpected token in row");
        }
    }
}
