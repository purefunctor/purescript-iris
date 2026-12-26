use syntax::{SyntaxKind, TokenSet};

use super::{Checkpoint, NodeMarker, Parser, binders, binding, generic, names, types};

pub fn expression(p: &mut Parser) {
    let kind = p.nth(0);
    if SINGLE_ATOM.contains(kind) && !EXPRESSION_CONTINUATION.contains(p.nth(1)) {
        expression_atom(p, kind);
        return;
    }
    let typed = p.start();
    let operators = p.start();
    let left = p.checkpoint();
    expression_2(p);
    finish_operators(p, operators, left);
    finish_annotation(p, typed);
}

fn finish_annotation(p: &mut Parser, mut m: NodeMarker) {
    if p.eat(SyntaxKind::DOUBLE_COLON) {
        types::type_(p);
        m.end(p, SyntaxKind::ExpressionTyped);
    } else {
        m.cancel(p);
    }
}

fn finish_operators(p: &mut Parser, mut m: NodeMarker, left_operand: Checkpoint) {
    if p.at_in(names::OPERATOR) {
        left_operand.expect(p, "Expected an expression");
        loop {
            let mut n = p.start();
            let mut o = p.start();
            names::operator(p);
            o.end(p, SyntaxKind::TermOperator);
            let right_operand = p.checkpoint();
            expression_2(p);
            right_operand.expect(p, "Expected an expression");
            n.end(p, SyntaxKind::ExpressionOperatorPair);
            if !p.at_in(names::OPERATOR) {
                break;
            }
        }
        m.end(p, SyntaxKind::ExpressionOperatorChain);
    } else {
        left_operand.cancel();
        m.cancel(p);
    }
}

fn expression_2(p: &mut Parser) {
    let m = p.start();
    let left_operand = p.checkpoint();
    expression_3(p);
    finish_infix(p, m, left_operand);
}

fn finish_infix(p: &mut Parser, mut m: NodeMarker, left_operand: Checkpoint) {
    if p.at(SyntaxKind::TICK) {
        left_operand.expect(p, "Expected an expression");
        loop {
            let mut n = p.start();
            tick_expression(p);
            let right_operand = p.checkpoint();
            expression_3(p);
            right_operand.expect(p, "Expected an expression");
            n.end(p, SyntaxKind::ExpressionInfixPair);
            if !p.at(SyntaxKind::TICK) {
                break;
            }
        }
        m.end(p, SyntaxKind::ExpressionInfixChain);
    } else {
        left_operand.cancel();
        m.cancel(p);
    }
}

fn tick_expression(p: &mut Parser) {
    let mut m = p.start();
    p.expect(SyntaxKind::TICK);
    tick_expression_1(p);
    p.expect(SyntaxKind::TICK);
    m.end(p, SyntaxKind::ExpressionTick);
}

fn tick_expression_1(p: &mut Parser) {
    let mut m = p.start();

    let left_operand = p.checkpoint();
    expression_3(p);
    if p.at_in(names::OPERATOR) {
        left_operand.expect(p, "Expected an expression");
        loop {
            let mut n = p.start();
            let mut o = p.start();
            names::operator(p);
            o.end(p, SyntaxKind::TermOperator);
            let right_operand = p.checkpoint();
            expression_3(p);
            right_operand.expect(p, "Expected an expression");
            n.end(p, SyntaxKind::ExpressionOperatorPair);
            if !p.at_in(names::OPERATOR) {
                break;
            }
        }
        m.end(p, SyntaxKind::ExpressionOperatorChain);
    } else {
        left_operand.cancel();
        m.cancel(p);
    }
}

const LAMBDA_BINDERS_END: TokenSet = TokenSet::new(&[SyntaxKind::RIGHT_ARROW]);

enum Prefix {
    Lambda(NodeMarker),
    Let(NodeMarker),
    Else(NodeMarker, NodeMarker),
    Delimited { update: NodeMarker, access: NodeMarker, atom: NodeMarker, array: bool },
}

pub(super) struct NestedExpression {
    application: NodeMarker,
    argument: Option<NodeMarker>,
    prefix: Prefix,
    typed: NodeMarker,
    operators: NodeMarker,
    left: Checkpoint,
    infix: NodeMarker,
    operand: Checkpoint,
    negations: usize,
}

fn expression_prefix(p: &mut Parser) -> Option<Prefix> {
    match p.nth(0) {
        SyntaxKind::IF => {
            let marker = p.start();
            p.consume();
            let mut condition = p.start();
            expression(p);
            condition.end(p, SyntaxKind::ExpressionIf);
            p.expect(SyntaxKind::THEN);
            let mut consequent = p.start();
            expression(p);
            consequent.end(p, SyntaxKind::ExpressionThen);
            p.expect(SyntaxKind::ELSE);
            Some(Prefix::Else(marker, p.start()))
        }
        SyntaxKind::LET => {
            let marker = p.start();
            p.consume();
            binding::let_binding_statements(p);
            p.expect(SyntaxKind::IN);
            Some(Prefix::Let(marker))
        }
        SyntaxKind::BACKSLASH => {
            let marker = p.start();
            p.consume();
            generic::function_binders(p, LAMBDA_BINDERS_END);
            p.expect(SyntaxKind::RIGHT_ARROW);
            Some(Prefix::Lambda(marker))
        }
        kind @ (SyntaxKind::LEFT_SQUARE | SyntaxKind::LEFT_PARENTHESIS) => {
            let update = p.start();
            let access = p.start();
            let atom = p.start();
            let array = kind == SyntaxKind::LEFT_SQUARE;
            p.consume();
            if array && !p.at_in(EXPRESSION_START) {
                expression_array(p, atom);
                finish_access(p, access);
                finish_update(p, update);
                None
            } else {
                Some(Prefix::Delimited { update, access, atom, array })
            }
        }
        kind => {
            match kind {
                SyntaxKind::CASE => expression_case(p),
                SyntaxKind::DO => expression_do(p),
                SyntaxKind::ADO => expression_ado(p),
                kind if EXPRESSION_ATOM_START.contains(kind) => {
                    if kind == SyntaxKind::LEFT_CURLY
                        || matches!(p.nth(1), SyntaxKind::PERIOD | SyntaxKind::LEFT_CURLY)
                    {
                        let update = p.start();
                        let access = p.start();
                        expression_atom(p, kind);
                        finish_access(p, access);
                        finish_update(p, update);
                    } else {
                        expression_atom(p, kind);
                    }
                }
                _ => (),
            }
            None
        }
    }
}

fn finish_prefix(p: &mut Parser, prefix: Prefix) {
    match prefix {
        Prefix::Lambda(mut m) => m.end(p, SyntaxKind::ExpressionLambda),
        Prefix::Let(mut m) => m.end(p, SyntaxKind::ExpressionLetIn),
        Prefix::Else(mut m, mut alternative) => {
            alternative.end(p, SyntaxKind::ExpressionElse);
            m.end(p, SyntaxKind::ExpressionIfThenElse);
        }
        Prefix::Delimited { update, access, mut atom, array } => {
            if array {
                array_separator(p);
                expression_array(p, atom);
            } else {
                p.expect(SyntaxKind::RIGHT_PARENTHESIS);
                atom.end(p, SyntaxKind::ExpressionParenthesized);
            }
            finish_access(p, access);
            finish_update(p, update);
        }
    }
}

fn expression_3(p: &mut Parser) {
    let start = p.expressions.len();
    'expression: loop {
        let mut negations = 0;
        while p.at(SyntaxKind::MINUS) {
            p.open(SyntaxKind::ExpressionNegate);
            negations += 1;
            p.consume();
        }
        let mut application = p.start();
        let mut argument = None;
        loop {
            if let Some(prefix) = expression_prefix(p) {
                let parent = NestedExpression {
                    application,
                    argument,
                    prefix,
                    typed: p.start(),
                    operators: p.start(),
                    left: p.checkpoint(),
                    infix: p.start(),
                    operand: p.checkpoint(),
                    negations,
                };
                p.expressions.push(parent);
                continue 'expression;
            }
            loop {
                let mut applied = argument.is_some();
                if let Some(mut marker) = argument {
                    marker.end(p, SyntaxKind::ExpressionTermArgument);
                }
                while p.at(SyntaxKind::AT) {
                    let mut marker = p.start();
                    p.consume();
                    types::type_atom(p);
                    marker.end(p, SyntaxKind::ExpressionTypeArgument);
                    applied = true;
                }
                if p.at_in(ARGUMENT_START) {
                    argument = Some(p.start());
                    break;
                }
                if applied {
                    application.end(p, SyntaxKind::ExpressionApplicationChain);
                } else {
                    application.cancel(p);
                }
                p.close(negations);
                if p.expressions.len() == start {
                    return;
                }
                let parent = p.expressions.pop().unwrap();
                finish_infix(p, parent.infix, parent.operand);
                finish_operators(p, parent.operators, parent.left);
                finish_annotation(p, parent.typed);
                finish_prefix(p, parent.prefix);
                application = parent.application;
                argument = parent.argument;
                negations = parent.negations;
            }
        }
    }
}

fn expression_case(p: &mut Parser) {
    let mut m = p.start();
    p.consume();
    case_trunk(p);
    p.expect(SyntaxKind::OF);
    case_branches(p);
    m.end(p, SyntaxKind::ExpressionCaseOf);
}

fn case_trunk(p: &mut Parser) {
    let mut m = p.start();
    while !p.at(SyntaxKind::OF) && !p.at_eof() {
        if p.at_in(EXPRESSION_START) {
            expression(p);
            if p.at(SyntaxKind::COMMA) && p.at_next(SyntaxKind::OF) {
                p.error_recover("Unexpected trailing comma");
            } else if !p.at(SyntaxKind::OF) {
                p.expect(SyntaxKind::COMMA);
            }
        } else {
            if p.at_in(EXPRESSION_ATOM_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in 'case' expression");
        }
    }
    m.end(p, SyntaxKind::CaseTrunk);
}

fn case_branches(p: &mut Parser) {
    let mut m = p.start();
    let recover_until_end = |p: &mut Parser, m: &'static str| {
        let mut e = None;
        while !p.at(SyntaxKind::LAYOUT_SEPARATOR) && !p.at(SyntaxKind::LAYOUT_END) && !p.at_eof() {
            if e.is_none() {
                e = Some(p.start());
                p.error(m);
            }
            p.consume();
        }
        if let Some(mut e) = e {
            e.end(p, SyntaxKind::ERROR);
        }
    };
    p.expect(SyntaxKind::LAYOUT_START);
    while !p.at(SyntaxKind::LAYOUT_END) && !p.at_eof() {
        case_branch(p);
        recover_until_end(p, "Unexpected tokens in case branch");
        if !p.at(SyntaxKind::LAYOUT_END) {
            p.expect(SyntaxKind::LAYOUT_SEPARATOR);
        }
    }
    p.expect(SyntaxKind::LAYOUT_END);
    m.end(p, SyntaxKind::CaseBranches);
}

fn case_branch(p: &mut Parser) {
    let mut m = p.start();
    case_branch_binders(p);
    generic::unconditional_or_conditionals(p, SyntaxKind::RIGHT_ARROW);
    m.end(p, SyntaxKind::CaseBranch);
}

const BINDERS_LIST_RECOVERY: TokenSet =
    TokenSet::new(&[SyntaxKind::LAYOUT_SEPARATOR, SyntaxKind::LAYOUT_END]);

fn case_branch_binders(p: &mut Parser) {
    let mut m = p.start();
    while !p.at(SyntaxKind::RIGHT_ARROW) && !p.at(SyntaxKind::PIPE) && !p.at_eof() {
        if p.at_in(binders::BINDER_START) {
            binders::binder_1(p);
            if p.at(SyntaxKind::COMMA)
                && (p.at_next(SyntaxKind::RIGHT_ARROW) || p.at_next(SyntaxKind::PIPE))
            {
                p.error_recover("Unexpected trailing comma");
            } else if !p.at(SyntaxKind::RIGHT_ARROW) && !p.at(SyntaxKind::PIPE) {
                p.expect(SyntaxKind::COMMA);
            }
        } else {
            if p.at_in(BINDERS_LIST_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in branch patterns");
        }
    }
    m.end(p, SyntaxKind::CaseBranchBinders);
}

const DO_STATEMENT_START: TokenSet =
    TokenSet::new(&[SyntaxKind::LET]).union(EXPRESSION_START).union(binders::BINDER_START);

fn expression_do(p: &mut Parser) {
    let mut m = p.start();
    p.consume();
    do_statements(p);
    m.end(p, SyntaxKind::ExpressionDo);
}

fn do_statements(p: &mut Parser) {
    let mut m = p.start();
    let recover_until_end = |p: &mut Parser, m: &'static str| {
        let mut e = None;
        while !p.at(SyntaxKind::LAYOUT_SEPARATOR) && !p.at(SyntaxKind::LAYOUT_END) && !p.at_eof() {
            if e.is_none() {
                e = Some(p.start());
                p.error(m);
            }
            p.consume();
        }
        if let Some(mut e) = e {
            e.end(p, SyntaxKind::ERROR);
        }
    };
    p.expect(SyntaxKind::LAYOUT_START);
    while p.at_in(DO_STATEMENT_START) {
        do_statement(p);
        recover_until_end(p, "Unexpected tokens in do statement");
        if !p.at(SyntaxKind::LAYOUT_END) {
            p.expect(SyntaxKind::LAYOUT_SEPARATOR);
        }
    }
    p.expect(SyntaxKind::LAYOUT_END);
    m.end(p, SyntaxKind::DoStatements);
}

fn do_statement(p: &mut Parser) {
    if p.at(SyntaxKind::LET) {
        do_statement_let(p);
    } else if p.speculate(binders::binder_left_arrow) {
        do_statement_bind(p);
    } else {
        do_statement_discard(p);
    }
}

fn do_statement_let(p: &mut Parser) {
    let mut m = p.start();
    p.expect(SyntaxKind::LET);
    binding::let_binding_statements(p);
    m.end(p, SyntaxKind::DoStatementLet);
}

fn do_statement_bind(p: &mut Parser) {
    let mut m = p.start();
    binders::binder_left_arrow(p);
    expression(p);
    m.end(p, SyntaxKind::DoStatementBind);
}

fn do_statement_discard(p: &mut Parser) {
    let mut m = p.start();
    expression(p);
    m.end(p, SyntaxKind::DoStatementDiscard);
}

fn expression_ado(p: &mut Parser) {
    let mut m = p.start();
    p.consume();
    do_statements(p);
    p.expect(SyntaxKind::IN);
    expression(p);
    m.end(p, SyntaxKind::ExpressionAdo);
}

fn finish_update(p: &mut Parser, mut m: NodeMarker) {
    if is_record_update(p) {
        record_updates(p);
        m.end(p, SyntaxKind::ExpressionRecordUpdate);
    } else {
        m.cancel(p);
    }
}

fn is_record_update(p: &Parser) -> bool {
    p.nth_at(0, SyntaxKind::LEFT_CURLY)
        && p.nth_at_in(1, names::RECORD_LABEL)
        && (p.nth_at(2, SyntaxKind::EQUAL) || p.nth_at(2, SyntaxKind::LEFT_CURLY))
}

fn record_updates(p: &mut Parser) {
    let mut m = p.start();
    p.expect(SyntaxKind::LEFT_CURLY);
    while !p.at(SyntaxKind::RIGHT_CURLY) && !p.at_eof() {
        if p.at_in(names::RECORD_LABEL) {
            record_update(p);
            if p.at(SyntaxKind::COMMA) && p.at_next(SyntaxKind::RIGHT_CURLY) {
                p.error_recover("Unexpected trailing comma");
            } else if !p.at(SyntaxKind::RIGHT_CURLY) {
                p.expect(SyntaxKind::COMMA);
            }
        } else {
            if p.at_in(EXPRESSION_ATOM_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in record update");
        }
    }
    p.expect(SyntaxKind::RIGHT_CURLY);
    m.end(p, SyntaxKind::RecordUpdates);
}

fn record_update(p: &mut Parser) {
    let mut m = p.start();
    names::label(p);
    if p.eat(SyntaxKind::EQUAL) {
        expression(p);
        m.end(p, SyntaxKind::RecordUpdateLeaf);
    } else if p.at(SyntaxKind::LEFT_CURLY) {
        record_updates(p);
        m.end(p, SyntaxKind::RecordUpdateBranch);
    } else {
        m.cancel(p);
    }
}

fn finish_access(p: &mut Parser, mut m: NodeMarker) {
    let mut i = 0;
    while p.at(SyntaxKind::PERIOD) {
        let mut label = p.start();
        p.expect(SyntaxKind::PERIOD);
        names::label(p);
        label.end(p, SyntaxKind::RecordAccessLabel);
        i += 1;
    }

    if i > 0 {
        m.end(p, SyntaxKind::ExpressionRecordAccess);
    } else {
        m.cancel(p);
    }
}

fn expression_atom(p: &mut Parser, kind: SyntaxKind) {
    if names::LOWER.contains(kind) {
        p.open(SyntaxKind::ExpressionVariable);
        names::lower(p);
    } else if kind == SyntaxKind::UPPER {
        p.open(SyntaxKind::ExpressionConstructor);
        names::upper(p);
    } else if names::OPERATOR_NAME.contains(kind) {
        p.open(SyntaxKind::ExpressionOperatorName);
        names::operator_name(p);
    } else {
        let node = match kind {
            SyntaxKind::UNDERSCORE => SyntaxKind::ExpressionSection,
            SyntaxKind::HOLE => SyntaxKind::ExpressionHole,
            SyntaxKind::STRING | SyntaxKind::RAW_STRING => SyntaxKind::ExpressionString,
            SyntaxKind::CHAR => SyntaxKind::ExpressionChar,
            SyntaxKind::TRUE => SyntaxKind::ExpressionTrue,
            SyntaxKind::FALSE => SyntaxKind::ExpressionFalse,
            SyntaxKind::INTEGER => SyntaxKind::ExpressionInteger,
            SyntaxKind::NUMBER => SyntaxKind::ExpressionNumber,
            SyntaxKind::LEFT_CURLY => return expression_record(p),
            _ => unreachable!(),
        };
        p.open(node);
        p.consume();
    }
    p.close(1);
}

fn array_separator(p: &mut Parser) {
    if p.at(SyntaxKind::COMMA) && p.at_next(SyntaxKind::RIGHT_SQUARE) {
        p.error_recover("Unexpected trailing comma");
    } else if !p.at(SyntaxKind::RIGHT_SQUARE) {
        p.expect(SyntaxKind::COMMA);
    }
}

fn expression_array(p: &mut Parser, mut m: NodeMarker) {
    while !p.at(SyntaxKind::RIGHT_SQUARE) && !p.at_eof() {
        if p.at_in(EXPRESSION_START) {
            expression(p);
            array_separator(p);
        } else {
            if p.at_in(EXPRESSION_ATOM_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in array");
        }
    }
    p.expect(SyntaxKind::RIGHT_SQUARE);
    m.end(p, SyntaxKind::ExpressionArray);
}

fn expression_record(p: &mut Parser) {
    let mut m = p.start();
    p.consume();
    while !p.at(SyntaxKind::RIGHT_CURLY) && !p.at_eof() {
        if p.at_in(names::RECORD_LABEL) {
            generic::record_item(p, expression);
            if p.at(SyntaxKind::COMMA) && p.at_next(SyntaxKind::RIGHT_CURLY) {
                p.error_recover("Unexpected trailing comma");
            } else if !p.at(SyntaxKind::RIGHT_CURLY) {
                p.expect(SyntaxKind::COMMA);
            }
        } else {
            if p.at_in(EXPRESSION_ATOM_RECOVERY) {
                break;
            }
            p.error_recover("Unexpected token in record");
        }
    }
    p.expect(SyntaxKind::RIGHT_CURLY);
    m.end(p, SyntaxKind::ExpressionRecord);
}

const SINGLE_ATOM: TokenSet = TokenSet::new(&[
    SyntaxKind::UPPER,
    SyntaxKind::UNDERSCORE,
    SyntaxKind::HOLE,
    SyntaxKind::STRING,
    SyntaxKind::RAW_STRING,
    SyntaxKind::CHAR,
    SyntaxKind::TRUE,
    SyntaxKind::FALSE,
    SyntaxKind::INTEGER,
    SyntaxKind::NUMBER,
])
.union(names::LOWER)
.union(names::OPERATOR_NAME);

const EXPRESSION_ATOM_START: TokenSet =
    TokenSet::new(&[SyntaxKind::LEFT_SQUARE, SyntaxKind::LEFT_CURLY, SyntaxKind::LEFT_PARENTHESIS])
        .union(SINGLE_ATOM);

const ARGUMENT_START: TokenSet = TokenSet::new(&[
    SyntaxKind::IF,
    SyntaxKind::LET,
    SyntaxKind::BACKSLASH,
    SyntaxKind::CASE,
    SyntaxKind::DO,
    SyntaxKind::ADO,
])
.union(EXPRESSION_ATOM_START);

const EXPRESSION_CONTINUATION: TokenSet = TokenSet::new(&[
    SyntaxKind::AT,
    SyntaxKind::PERIOD,
    SyntaxKind::TICK,
    SyntaxKind::DOUBLE_COLON,
])
.union(ARGUMENT_START)
.union(names::OPERATOR);

pub(super) const EXPRESSION_START: TokenSet =
    ARGUMENT_START.union(TokenSet::new(&[SyntaxKind::MINUS]));

const EXPRESSION_ATOM_RECOVERY: TokenSet =
    TokenSet::new(&[SyntaxKind::LAYOUT_SEPARATOR, SyntaxKind::LAYOUT_END]);
