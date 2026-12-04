use syntax::{SyntaxKind, TokenSet};

pub(super) use syntax::names::{KEYWORD, LOWER, OPERATOR, OPERATOR_NAME, RECORD_LABEL, ROLE};

use super::{Event, Parser, ParserError};

const UPPER: TokenSet = TokenSet::new(&[SyntaxKind::UPPER]);

fn name(p: &mut Parser, set: TokenSet, event: Event, error: ParserError) {
    let module = matches!(event, Event::ModuleName);
    if !p.eat_event(set, event) {
        p.nodes += 1;
        p.errors.push(error);
        p.output.push(if module { Event::MissingModuleName } else { Event::MissingQualifiedName });
    }
}

pub(super) fn module_name(p: &mut Parser) {
    name(p, UPPER, Event::ModuleName, ParserError::Expected(SyntaxKind::UPPER));
}

pub(super) fn lower(p: &mut Parser) {
    name(p, LOWER, Event::LowerName, ParserError::Message("Expected a lowercase identifier"));
}

pub(super) fn upper(p: &mut Parser) {
    name(p, UPPER, Event::UpperName, ParserError::Expected(SyntaxKind::UPPER));
}

pub(super) fn operator(p: &mut Parser) {
    name(p, OPERATOR, Event::Operator, ParserError::Message("Expected an operator"));
}

pub(super) fn operator_name(p: &mut Parser) {
    name(
        p,
        OPERATOR_NAME,
        Event::OperatorName,
        ParserError::Message("Expected a parenthesised operator"),
    );
}

pub(super) fn label(p: &mut Parser) {
    let mut m = p.start();
    p.expect_in(RECORD_LABEL, SyntaxKind::TEXT, "Expected a record label");
    m.end(p, SyntaxKind::LabelName);
}
