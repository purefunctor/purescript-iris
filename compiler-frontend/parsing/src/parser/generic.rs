use syntax::{SyntaxKind, TokenSet};

use super::{NodeMarker, Parser, binders, binding, expressions, names, types};

pub(super) fn separator(p: &mut Parser, end: SyntaxKind) {
    if p.at(SyntaxKind::COMMA) && p.at_next(end) {
        p.error_recover("Unexpected trailing comma");
    } else if !p.at(end) {
        p.expect(SyntaxKind::COMMA);
    }
}

pub(super) fn next_element(p: &mut Parser, start: TokenSet, recovery: TokenSet) -> bool {
    loop {
        let kind = p.nth(0);
        if start.contains(kind) {
            return true;
        }
        if matches!(kind, SyntaxKind::RIGHT_SQUARE | SyntaxKind::END_OF_FILE)
            || recovery.contains(kind)
        {
            p.expect(SyntaxKind::RIGHT_SQUARE);
            return false;
        }
        p.error_recover("Unexpected token in array");
    }
}

pub(super) fn next_field(p: &mut Parser, recovery: TokenSet) -> bool {
    loop {
        let kind = p.nth(0);
        if matches!(kind, SyntaxKind::RIGHT_CURLY | SyntaxKind::END_OF_FILE)
            || recovery.contains(kind)
        {
            p.expect(SyntaxKind::RIGHT_CURLY);
            return false;
        }
        if !names::RECORD_LABEL.contains(kind) {
            p.error_recover("Unexpected token in record");
            continue;
        }
        let mut m = p.start();
        if !p.at_next(SyntaxKind::COLON) {
            if matches!(kind, SyntaxKind::STRING | SyntaxKind::RAW_STRING) {
                p.error("String literals cannot be used in record puns");
            } else if names::KEYWORD.contains(kind) {
                p.error("Reserved keywords cannot be used in record puns");
            }
        }
        names::label(p);
        if !matches!(p.nth(0), SyntaxKind::COMMA | SyntaxKind::RIGHT_CURLY) {
            p.expect(SyntaxKind::COLON);
            m.set_kind(p, SyntaxKind::RecordField);
            return true;
        }
        m.end(p, SyntaxKind::RecordPun);
        separator(p, SyntaxKind::RIGHT_CURLY);
    }
}

const EQUATION_BINDERS_END: TokenSet = TokenSet::new(&[SyntaxKind::EQUAL, SyntaxKind::PIPE]);

pub(super) fn signature_or_equation(p: &mut Parser, s: SyntaxKind, e: SyntaxKind) {
    let mut m = p.start();
    if signature_or_equation_head(p) {
        types::type_(p);
        m.end(p, s);
    } else {
        unconditional_or_conditionals(p, SyntaxKind::EQUAL);
        m.end(p, e);
    }
}

/// Parses the name and binders that begin [`signature_or_equation`],
/// returning whether it continues as a signature.
pub(super) fn signature_or_equation_head(p: &mut Parser) -> bool {
    p.expect_in(names::LOWER, SyntaxKind::LOWER, "Expected a lowercase identifier");
    if p.eat(SyntaxKind::DOUBLE_COLON) {
        return true;
    }
    function_binders(p, EQUATION_BINDERS_END);
    false
}

const FUNCTION_BINDERS_RECOVERY: TokenSet =
    TokenSet::new(&[SyntaxKind::LAYOUT_SEPARATOR, SyntaxKind::LAYOUT_END, SyntaxKind::END_OF_FILE]);

pub(super) fn function_binders(p: &mut Parser, s: TokenSet) {
    let end = s.union(FUNCTION_BINDERS_RECOVERY);
    let mut kind = p.nth(0);
    if end.contains(kind) {
        return;
    }
    p.open(SyntaxKind::FunctionBinders);
    loop {
        if binders::BINDER_ATOM_START.contains(kind) {
            binders::binder_atom(p, kind);
        } else {
            p.error_recover("Unexpected token in function patterns");
        }
        kind = p.nth(0);
        if end.contains(kind) {
            break;
        }
    }
    p.close(1);
}

pub(super) fn unconditional_or_conditionals(p: &mut Parser, s: SyntaxKind) {
    let mut m = p.start();
    if p.at(SyntaxKind::PIPE) {
        conditionals(p, s);
        m.end(p, SyntaxKind::Conditionals);
    } else {
        p.expect(s);
        where_expression(p);
        m.end(p, SyntaxKind::Unconditional);
    }
}

pub(super) fn where_expression(p: &mut Parser) {
    let m = p.start();
    expressions::expression(p);
    finish_where(p, m);
}

pub(super) fn finish_where(p: &mut Parser, mut m: NodeMarker) {
    if p.eat(SyntaxKind::WHERE) {
        binding::let_binding_statements(p);
    }
    m.end_non_empty(p, SyntaxKind::WhereExpression);
}

fn conditionals(p: &mut Parser, s: SyntaxKind) {
    while p.at(SyntaxKind::PIPE) {
        pattern_guarded(p, s);
    }
}

fn pattern_guarded(p: &mut Parser, s: SyntaxKind) {
    let mut m = p.start();
    p.expect(SyntaxKind::PIPE);
    pattern_guards(p, s);
    p.expect(s);
    where_expression(p);
    m.end(p, SyntaxKind::PatternGuarded);
}

fn pattern_guards(p: &mut Parser, s: SyntaxKind) {
    while !p.at(s) && !p.at_eof() {
        if p.at_in(PATTERN_GUARD_START) {
            pattern_guard(p);
            if p.at(SyntaxKind::COMMA) && p.at_next(s) {
                p.error_recover("Unexpected trailing comma");
            } else if !p.at(s) {
                p.expect(SyntaxKind::COMMA);
            }
        } else {
            if p.at(s) || p.at_in(PATTERN_GUARD_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in pattern guards");
        }
    }
}

const PATTERN_GUARD_START: TokenSet = binders::BINDER_START.union(expressions::EXPRESSION_START);

const PATTERN_GUARD_RECOVERY: TokenSet =
    TokenSet::new(&[SyntaxKind::LAYOUT_SEPARATOR, SyntaxKind::LAYOUT_END]);

fn pattern_guard(p: &mut Parser) {
    let mut m = p.start();
    let kind = if p.optional(binders::binder_left_arrow).is_some() {
        SyntaxKind::PatternGuardBinder
    } else {
        SyntaxKind::PatternGuardExpression
    };
    expressions::expression(p);
    m.end(p, kind);
}
