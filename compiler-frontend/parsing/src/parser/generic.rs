use syntax::{SyntaxKind, TokenSet};

use super::{Parser, binders, binding, expressions, names, types};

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
        let mut next = Some(binding::equation(p, SyntaxKind::EQUAL));
        while let Some(pending) = next {
            expressions::expression(p);
            next = binding::resume(p, pending);
        }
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

pub(super) fn finish_statement(p: &mut Parser, message: &'static str) {
    const END: TokenSet = TokenSet::new(&[
        SyntaxKind::LAYOUT_SEPARATOR,
        SyntaxKind::LAYOUT_END,
        SyntaxKind::END_OF_FILE,
    ]);
    if !p.at_in(END) {
        p.open(SyntaxKind::ERROR);
        p.error(message);
        while !p.at_in(END) {
            p.consume();
        }
        p.close(1);
    }
    if !p.at(SyntaxKind::LAYOUT_END) {
        p.expect(SyntaxKind::LAYOUT_SEPARATOR);
    }
}
