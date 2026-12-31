use syntax::{SyntaxKind, TokenSet};

pub(super) use syntax::names::{KEYWORD, LOWER, OPERATOR, OPERATOR_NAME, RECORD_LABEL, ROLE};

use crate::parser::{Event, Parser, ParserError};

pub(super) fn module_name(p: &mut Parser) {
    p.output.push(Event::StartName { kind: SyntaxKind::ModuleName });
    p.expect(SyntaxKind::UPPER);
    p.output.push(Event::Finish);
}

pub(super) fn lower(p: &mut Parser) {
    p.expect_name(
        LOWER,
        SyntaxKind::LOWER,
        ParserError::Message("Expected a lowercase identifier"),
    );
}

pub(super) fn upper(p: &mut Parser) {
    p.expect_name(
        TokenSet::new(&[SyntaxKind::UPPER]),
        SyntaxKind::UPPER,
        ParserError::Expected(SyntaxKind::UPPER),
    );
}

pub(super) fn operator(p: &mut Parser) {
    p.expect_name(OPERATOR, SyntaxKind::OPERATOR, ParserError::Message("Expected an operator"));
}

pub(super) fn operator_name(p: &mut Parser) {
    p.expect_name(
        OPERATOR_NAME,
        SyntaxKind::OPERATOR_NAME,
        ParserError::Message("Expected a parenthesised operator"),
    );
}

pub(super) fn label(p: &mut Parser) {
    let mut m = p.start();
    p.expect_in(RECORD_LABEL, SyntaxKind::TEXT, "Expected a record label");
    m.end(p, SyntaxKind::LabelName);
}
