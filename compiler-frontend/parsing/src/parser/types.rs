use syntax::{SyntaxKind, TokenSet};

use super::{Parser, names};

pub(super) fn type_(p: &mut Parser) {
    let mut annotations = 0;
    loop {
        let mut m = p.start();
        type_chain(p);
        if !p.eat(SyntaxKind::DOUBLE_COLON) {
            m.cancel(p);
            break;
        }
        m.set_kind(p, SyntaxKind::TypeKinded);
        annotations += 1;
    }
    p.close(annotations);
}

fn type_chain(p: &mut Parser) {
    let mut pending = 0;
    loop {
        let kind = p.nth(0);
        if kind == SyntaxKind::FORALL {
            p.open(SyntaxKind::TypeForall);
            p.consume();
            type_variable_bindings(p);
            p.expect(SyntaxKind::PERIOD);
        } else {
            let mut m = p.start();
            if (kind == SyntaxKind::UPPER || names::LOWER.contains(kind))
                && !TYPE_ATOM_START.union(names::OPERATOR).contains(p.nth(1))
            {
                type_atom(p);
            } else {
                type_3(p);
            }
            match p.nth(0) {
                SyntaxKind::RIGHT_ARROW => m.set_kind(p, SyntaxKind::TypeArrow),
                SyntaxKind::RIGHT_THICK_ARROW => m.set_kind(p, SyntaxKind::TypeConstrained),
                _ => {
                    m.cancel(p);
                    break;
                }
            }
            p.consume();
        }
        pending += 1;
    }
    p.close(pending);
}

pub(super) fn type_3(p: &mut Parser) {
    let mut m = p.start();

    let left_operand = p.checkpoint();
    type_4(p);
    if p.at_in(names::OPERATOR) {
        left_operand.expect(p, "Expected a type");
        loop {
            let mut n = p.start();
            let mut o = p.start();
            names::operator(p);
            o.end(p, SyntaxKind::TypeOperator);
            let right_operand = p.checkpoint();
            type_4(p);
            right_operand.expect(p, "Expected a type");
            n.end(p, SyntaxKind::TypeOperatorPair);
            if !p.at_in(names::OPERATOR) {
                break;
            }
        }
        m.end(p, SyntaxKind::TypeOperatorChain);
    } else {
        left_operand.cancel();
        m.cancel(p);
    }
}

fn type_4(p: &mut Parser) {
    if p.at(SyntaxKind::MINUS) {
        let mut m = p.start();
        p.consume();
        p.expect(SyntaxKind::INTEGER);
        m.end(p, SyntaxKind::TypeInteger);
    } else {
        type_5(p);
    }
}

pub(super) fn type_5(p: &mut Parser) {
    let mut m = p.start();
    let mut i = 0;

    type_atom(p);
    while p.at_in(TYPE_ATOM_START) {
        type_atom(p);
        i += 1;
    }

    if i > 0 {
        m.end(p, SyntaxKind::TypeApplicationChain);
    } else {
        m.cancel(p);
    }
}

pub(super) fn type_atom(p: &mut Parser) {
    match p.nth(0) {
        kind if names::LOWER.contains(kind) => return type_variable(p),
        SyntaxKind::LEFT_PARENTHESIS => return type_parenthesis(p),
        SyntaxKind::LEFT_CURLY => return type_record(p),
        SyntaxKind::UPPER => {
            p.open(SyntaxKind::TypeConstructor);
            names::upper(p);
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

pub(super) fn type_variable(p: &mut Parser) {
    p.open(SyntaxKind::TypeVariable);
    p.eat_in(names::LOWER, SyntaxKind::LOWER);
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

const TYPE_VARIABLE_BINDING_START: TokenSet =
    TokenSet::new(&[SyntaxKind::AT, SyntaxKind::LEFT_PARENTHESIS]).union(names::LOWER);

const TYPE_VARIABLE_BINDING_RECOVERY: TokenSet =
    TokenSet::new(&[SyntaxKind::LAYOUT_SEPARATOR, SyntaxKind::LAYOUT_END]);

fn type_variable_bindings(p: &mut Parser) {
    while !p.at(SyntaxKind::PERIOD) && !p.at_eof() {
        if p.at_in(TYPE_VARIABLE_BINDING_START) {
            type_variable_binding(p);
        } else {
            if p.at_in(TYPE_VARIABLE_BINDING_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in variable bindings");
        }
    }
}

fn type_variable_binding(p: &mut Parser) {
    let mut m = p.start();

    let closing = p.eat(SyntaxKind::LEFT_PARENTHESIS);

    p.eat(SyntaxKind::AT);
    p.expect_in(names::LOWER, SyntaxKind::LOWER, "Expected a lowercase identifier");

    if p.eat(SyntaxKind::DOUBLE_COLON) {
        type_(p);
    } else if closing {
        p.expect(SyntaxKind::DOUBLE_COLON);
    }

    if closing {
        p.expect(SyntaxKind::RIGHT_PARENTHESIS);
    }

    m.end(p, SyntaxKind::TypeVariableBinding);
}

fn type_parenthesis(p: &mut Parser) {
    if is_type_row(p) {
        type_row(p);
    } else if is_kinded_type_variable(p) {
        type_kinded_variable(p);
    } else {
        type_parenthesized(p);
    }
}

fn is_type_row(p: &Parser) -> bool {
    p.nth_at(1, SyntaxKind::RIGHT_PARENTHESIS)
        || p.nth_at(1, SyntaxKind::PIPE)
        || (p.nth_at_in(1, names::RECORD_LABEL) && p.nth_at(2, SyntaxKind::DOUBLE_COLON))
}

fn is_kinded_type_variable(p: &Parser) -> bool {
    p.nth_at(1, SyntaxKind::LEFT_PARENTHESIS)
        && p.nth_at_in(2, names::LOWER)
        && p.nth_at(3, SyntaxKind::RIGHT_PARENTHESIS)
        && p.nth_at(4, SyntaxKind::DOUBLE_COLON)
}

fn type_kinded_variable(p: &mut Parser) {
    let mut m = p.start();
    p.expect(SyntaxKind::LEFT_PARENTHESIS);
    let mut n = p.start();
    p.expect(SyntaxKind::LEFT_PARENTHESIS);
    let mut o = p.start();
    p.expect_in(names::LOWER, SyntaxKind::LOWER, "Expected a lowercase identifier");
    o.end(p, SyntaxKind::TypeVariable);
    p.expect(SyntaxKind::RIGHT_PARENTHESIS);
    n.end(p, SyntaxKind::TypeParenthesized);
    p.expect(SyntaxKind::DOUBLE_COLON);
    type_(p);
    p.expect(SyntaxKind::RIGHT_PARENTHESIS);
    m.end(p, SyntaxKind::TypeKinded);
}

fn type_parenthesized(p: &mut Parser) {
    let mut m = p.start();
    p.expect(SyntaxKind::LEFT_PARENTHESIS);
    type_(p);
    p.expect(SyntaxKind::RIGHT_PARENTHESIS);
    m.end(p, SyntaxKind::TypeParenthesized);
}

fn type_row(p: &mut Parser) {
    let mut m = p.start();

    p.expect(SyntaxKind::LEFT_PARENTHESIS);
    while !p.at(SyntaxKind::PIPE) && !p.at(SyntaxKind::RIGHT_PARENTHESIS) && !p.at_eof() {
        if p.at_in(names::RECORD_LABEL) {
            row_item(p);
            let ending = p.at_next(SyntaxKind::PIPE) || p.at_next(SyntaxKind::RIGHT_PARENTHESIS);
            if p.at(SyntaxKind::COMMA) && ending {
                p.error_recover("Unexpected trailing comma");
            } else if !p.at(SyntaxKind::PIPE) && !p.at(SyntaxKind::RIGHT_PARENTHESIS) {
                p.expect(SyntaxKind::COMMA);
            }
        } else {
            if p.at_in(TYPE_ROW_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in row");
        }
    }

    if p.at(SyntaxKind::PIPE) {
        row_tail(p);
    }

    p.expect(SyntaxKind::RIGHT_PARENTHESIS);
    m.end(p, SyntaxKind::TypeRow);
}

const TYPE_ROW_RECOVERY: TokenSet = TokenSet::new(&[
    SyntaxKind::PIPE,
    SyntaxKind::RIGHT_PARENTHESIS,
    SyntaxKind::LAYOUT_SEPARATOR,
    SyntaxKind::LAYOUT_END,
]);

fn row_item(p: &mut Parser) {
    let mut m = p.start();

    names::label(p);
    p.expect(SyntaxKind::DOUBLE_COLON);
    type_(p);

    m.end(p, SyntaxKind::TypeRowItem);
}

fn row_tail(p: &mut Parser) {
    let mut m = p.start();

    p.expect(SyntaxKind::PIPE);
    type_(p);

    m.end(p, SyntaxKind::TypeRowTail);
}

fn type_record(p: &mut Parser) {
    let mut m = p.start();

    p.expect(SyntaxKind::LEFT_CURLY);

    while !p.at(SyntaxKind::PIPE) && !p.at(SyntaxKind::RIGHT_CURLY) && !p.at_eof() {
        if p.at_in(names::RECORD_LABEL) {
            row_item(p);
            let ending = p.at_next(SyntaxKind::PIPE) || p.at_next(SyntaxKind::RIGHT_CURLY);
            if p.at(SyntaxKind::COMMA) && ending {
                p.error_recover("Unexpected trailing comma");
            } else if !p.at(SyntaxKind::PIPE) && !p.at(SyntaxKind::RIGHT_CURLY) {
                p.expect(SyntaxKind::COMMA);
            }
        } else {
            if p.at_in(TYPE_ROW_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in record");
        }
    }

    if p.at(SyntaxKind::PIPE) {
        row_tail(p);
    }

    p.expect(SyntaxKind::RIGHT_CURLY);
    m.end(p, SyntaxKind::TypeRecord);
}
