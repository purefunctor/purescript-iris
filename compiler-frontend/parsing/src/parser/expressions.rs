use syntax::{SyntaxKind, TokenSet};

use super::{Checkpoint, Event, NodeMarker, Parser, binders, binding, generic, names, types};

pub fn expression(p: &mut Parser) {
    let kind = p.nth(0);
    if SINGLE_ATOM.contains(kind) && !EXPRESSION_CONTINUATION.contains(p.nth(1)) {
        expression_atom(p, kind);
        return;
    }
    expression_chain(p);
}

enum Chain {
    Left(NodeMarker),
    Right(Checkpoint),
}

#[inline(always)]
fn finish_operand(p: &mut Parser, chain: Chain, kind: SyntaxKind, more: bool) {
    match chain {
        Chain::Left(mut marker) => {
            if more {
                if p.index == marker.token_index {
                    p.error("Expected an expression");
                }
                marker.set_kind(p, kind);
            } else {
                marker.cancel(p);
            }
        }
        Chain::Right(operand) => {
            operand.expect(p, "Expected an expression");
            p.close(if more { 1 } else { 2 });
        }
    }
}

enum Infix {
    Operand(Chain),
    Tick(Chain),
}

struct Expression {
    typed: NodeMarker,
    operators: Chain,
    infix: Infix,
}

fn start_expression(p: &mut Parser) -> Expression {
    Expression {
        typed: p.start(),
        operators: Chain::Left(p.start()),
        infix: Infix::Operand(Chain::Left(p.start())),
    }
}

const LAMBDA_BINDERS_END: TokenSet = TokenSet::new(&[SyntaxKind::RIGHT_ARROW]);

enum Prefix {
    Body,
    Condition,
    Then,
    Else,
    Scrutinee,
    Branch(binding::Pending),
    Let(binding::Pending),
    DoLet { pending: binding::Pending, ado: bool },
    Statement { ado: bool },
    Update { depth: usize },
    Delimited { update: NodeMarker, access: NodeMarker, kind: SyntaxKind },
}

pub(super) struct NestedExpression {
    expression: Expression,
    application: NodeMarker,
    argument: bool,
    prefix: Prefix,
    negations: usize,
}

#[inline(always)]
fn expression_prefix(p: &mut Parser, kind: SyntaxKind) -> Option<Prefix> {
    match kind {
        SyntaxKind::IF => {
            p.open(SyntaxKind::ExpressionIfThenElse);
            p.consume();
            p.open(SyntaxKind::ExpressionIf);
            Some(Prefix::Condition)
        }
        SyntaxKind::LET => {
            p.open(SyntaxKind::ExpressionLetIn);
            p.consume();
            if let Some(pending) = binding::let_binding_statements(p) {
                return Some(Prefix::Let(pending));
            }
            p.expect(SyntaxKind::IN);
            Some(Prefix::Body)
        }
        SyntaxKind::BACKSLASH => {
            p.open(SyntaxKind::ExpressionLambda);
            p.consume();
            generic::function_binders(p, LAMBDA_BINDERS_END);
            p.expect(SyntaxKind::RIGHT_ARROW);
            Some(Prefix::Body)
        }
        SyntaxKind::CASE => {
            p.open(SyntaxKind::ExpressionCaseOf);
            p.consume();
            p.open(SyntaxKind::CaseTrunk);
            case_trunk(p)
        }
        SyntaxKind::DO | SyntaxKind::ADO => {
            let ado = kind == SyntaxKind::ADO;
            p.open(if ado { SyntaxKind::ExpressionAdo } else { SyntaxKind::ExpressionDo });
            p.consume();
            p.open(SyntaxKind::DoStatements);
            p.expect(SyntaxKind::LAYOUT_START);
            do_statements(p, ado)
        }
        SyntaxKind::LEFT_SQUARE | SyntaxKind::LEFT_PARENTHESIS | SyntaxKind::LEFT_CURLY => {
            let update = p.start();
            let access = p.start();
            p.open(match kind {
                SyntaxKind::LEFT_SQUARE => SyntaxKind::ExpressionArray,
                SyntaxKind::LEFT_CURLY => SyntaxKind::ExpressionRecord,
                _ => SyntaxKind::ExpressionParenthesized,
            });
            p.consume();
            delimited(p, update, access, kind)
        }
        kind if SINGLE_ATOM.contains(kind) => {
            if matches!(p.nth(1), SyntaxKind::PERIOD | SyntaxKind::LEFT_CURLY) {
                let update = p.start();
                let access = p.start();
                expression_atom(p, kind);
                finish_access(p, access);
                finish_update(p, update)
            } else {
                expression_atom(p, kind);
                None
            }
        }
        _ => None,
    }
}

fn delimited(
    p: &mut Parser,
    update: NodeMarker,
    access: NodeMarker,
    kind: SyntaxKind,
) -> Option<Prefix> {
    let more = match kind {
        SyntaxKind::LEFT_SQUARE => {
            generic::next_element(p, EXPRESSION_START, EXPRESSION_ATOM_RECOVERY)
        }
        SyntaxKind::LEFT_CURLY => generic::next_field(p, EXPRESSION_ATOM_RECOVERY),
        _ => true,
    };
    if more {
        return Some(Prefix::Delimited { update, access, kind });
    }
    p.close(1);
    finish_access(p, access);
    finish_update(p, update)
}

fn finish_prefix(p: &mut Parser, prefix: Prefix) -> Option<Prefix> {
    match prefix {
        Prefix::Body => p.close(1),
        Prefix::Condition => {
            p.close(1);
            p.expect(SyntaxKind::THEN);
            p.open(SyntaxKind::ExpressionThen);
            return Some(Prefix::Then);
        }
        Prefix::Then => {
            p.close(1);
            p.expect(SyntaxKind::ELSE);
            p.open(SyntaxKind::ExpressionElse);
            return Some(Prefix::Else);
        }
        Prefix::Else => p.close(2),
        Prefix::Scrutinee => {
            generic::separator(p, SyntaxKind::OF);
            return case_trunk(p);
        }
        Prefix::Branch(pending) => {
            if let Some(next) = binding::resume(p, pending) {
                return Some(Prefix::Branch(next));
            }
            p.close(1);
            generic::finish_statement(p, "Unexpected tokens in case branch");
            return case_branches(p);
        }
        Prefix::Let(pending) => {
            if let Some(next) = binding::resume(p, pending) {
                return Some(Prefix::Let(next));
            }
            p.expect(SyntaxKind::IN);
            return Some(Prefix::Body);
        }
        Prefix::DoLet { pending, ado } => {
            if let Some(next) = binding::resume(p, pending) {
                return Some(Prefix::DoLet { pending: next, ado });
            }
            p.close(1);
            generic::finish_statement(p, "Unexpected tokens in do statement");
            return do_statements(p, ado);
        }
        Prefix::Statement { ado } => {
            p.close(1);
            generic::finish_statement(p, "Unexpected tokens in do statement");
            return do_statements(p, ado);
        }
        Prefix::Update { depth } => {
            p.close(1);
            generic::separator(p, SyntaxKind::RIGHT_CURLY);
            return record_updates(p, depth);
        }
        Prefix::Delimited { update, access, kind } => {
            match kind {
                SyntaxKind::LEFT_SQUARE => {
                    generic::separator(p, SyntaxKind::RIGHT_SQUARE);
                    return delimited(p, update, access, kind);
                }
                SyntaxKind::LEFT_CURLY => {
                    p.close(1);
                    generic::separator(p, SyntaxKind::RIGHT_CURLY);
                    return delimited(p, update, access, kind);
                }
                _ => p.expect(SyntaxKind::RIGHT_PARENTHESIS),
            };
            p.close(1);
            finish_access(p, access);
            return finish_update(p, update);
        }
    }
    None
}

#[inline(never)]
fn expression_chain(p: &mut Parser) {
    let mut expression = start_expression(p);
    'operand: loop {
        let mut negations = 0;
        let mut kind = p.nth(0);
        while kind == SyntaxKind::MINUS {
            p.open(SyntaxKind::ExpressionNegate);
            negations += 1;
            p.consume();
            kind = p.nth(0);
        }
        let mut application = p.start();
        let mut argument = false;
        let mut child = expression_prefix(p, kind);
        loop {
            while let Some(prefix) = child {
                let kind = p.nth(0);
                if SINGLE_ATOM.contains(kind) && !EXPRESSION_CONTINUATION.contains(p.nth(1)) {
                    expression_atom(p, kind);
                    child = finish_prefix(p, prefix);
                    continue;
                }
                p.expressions.push(NestedExpression {
                    expression,
                    application,
                    argument,
                    prefix,
                    negations,
                });
                expression = start_expression(p);
                continue 'operand;
            }
            let mut applied = argument;
            if argument {
                p.close(1);
            }
            let mut kind = p.nth(0);
            while kind == SyntaxKind::AT {
                p.open(SyntaxKind::ExpressionTypeArgument);
                p.consume();
                types::type_atom(p);
                p.close(1);
                applied = true;
                kind = p.nth(0);
            }
            if ARGUMENT_START.contains(kind) {
                p.open(SyntaxKind::ExpressionTermArgument);
                argument = true;
                child = expression_prefix(p, kind);
                continue;
            }
            if applied {
                application.end(p, SyntaxKind::ExpressionApplicationChain);
            } else {
                application.cancel(p);
            }
            p.close(negations);
            let enclosing = match expression.infix {
                Infix::Tick(operators) => Some(operators),
                Infix::Operand(infix) => {
                    let tick = kind == SyntaxKind::TICK;
                    finish_operand(p, infix, SyntaxKind::ExpressionInfixChain, tick);
                    if tick {
                        p.open(SyntaxKind::ExpressionInfixPair);
                        p.open(SyntaxKind::ExpressionTick);
                        p.consume();
                        expression.infix = Infix::Tick(expression.operators);
                        expression.operators = Chain::Left(p.start());
                        continue 'operand;
                    }
                    None
                }
            };
            let more = names::OPERATOR.contains(kind);
            finish_operand(p, expression.operators, SyntaxKind::ExpressionOperatorChain, more);
            if more {
                p.open(SyntaxKind::ExpressionOperatorPair);
                p.open(SyntaxKind::TermOperator);
                names::operator(p);
                p.close(1);
                expression.operators = Chain::Right(p.checkpoint());
                expression.infix = match enclosing {
                    Some(operators) => Infix::Tick(operators),
                    None => Infix::Operand(Chain::Left(p.start())),
                };
                continue 'operand;
            }
            if let Some(operators) = enclosing {
                p.expect(SyntaxKind::TICK);
                p.close(1);
                expression.operators = operators;
                expression.infix = Infix::Operand(Chain::Right(p.checkpoint()));
                continue 'operand;
            }
            if kind == SyntaxKind::DOUBLE_COLON {
                p.consume();
                types::type_(p);
                expression.typed.end(p, SyntaxKind::ExpressionTyped);
            } else {
                expression.typed.cancel(p);
            }
            let Some(parent) = p.expressions.pop() else { return };
            expression = parent.expression;
            application = parent.application;
            argument = parent.argument;
            negations = parent.negations;
            child = finish_prefix(p, parent.prefix);
        }
    }
}

fn case_trunk(p: &mut Parser) -> Option<Prefix> {
    while !p.at(SyntaxKind::OF) && !p.at_eof() {
        if p.at_in(EXPRESSION_START) {
            return Some(Prefix::Scrutinee);
        }
        if p.at_in(EXPRESSION_ATOM_RECOVERY) {
            break;
        }
        p.error_recover("Unexpected token in 'case' expression");
    }
    p.close(1);
    p.expect(SyntaxKind::OF);
    p.open(SyntaxKind::CaseBranches);
    p.expect(SyntaxKind::LAYOUT_START);
    case_branches(p)
}

fn case_branches(p: &mut Parser) -> Option<Prefix> {
    if !p.at(SyntaxKind::LAYOUT_END) && !p.at_eof() {
        p.open(SyntaxKind::CaseBranch);
        case_branch_binders(p);
        return Some(Prefix::Branch(binding::equation(p, SyntaxKind::RIGHT_ARROW)));
    }
    p.expect(SyntaxKind::LAYOUT_END);
    p.close(2);
    None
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

fn do_statements(p: &mut Parser, ado: bool) -> Option<Prefix> {
    while p.at_in(DO_STATEMENT_START) {
        let mut m = p.start();
        if !p.eat(SyntaxKind::LET) {
            let kind = if binders::binder_left_arrow(p) {
                SyntaxKind::DoStatementBind
            } else {
                SyntaxKind::DoStatementDiscard
            };
            m.set_kind(p, kind);
            return Some(Prefix::Statement { ado });
        }
        m.set_kind(p, SyntaxKind::DoStatementLet);
        if let Some(pending) = binding::let_binding_statements(p) {
            return Some(Prefix::DoLet { pending, ado });
        }
        p.close(1);
        generic::finish_statement(p, "Unexpected tokens in do statement");
    }
    p.expect(SyntaxKind::LAYOUT_END);
    p.close(1);
    if ado {
        p.expect(SyntaxKind::IN);
        Some(Prefix::Body)
    } else {
        p.close(1);
        None
    }
}

fn finish_update(p: &mut Parser, mut m: NodeMarker) -> Option<Prefix> {
    if is_record_update(p) {
        m.set_kind(p, SyntaxKind::ExpressionRecordUpdate);
        p.open(SyntaxKind::RecordUpdates);
        p.consume();
        record_updates(p, 0)
    } else {
        m.cancel(p);
        None
    }
}

fn is_record_update(p: &Parser) -> bool {
    p.nth_at(0, SyntaxKind::LEFT_CURLY)
        && p.nth_at_in(1, names::RECORD_LABEL)
        && (p.nth_at(2, SyntaxKind::EQUAL) || p.nth_at(2, SyntaxKind::LEFT_CURLY))
}

fn record_updates(p: &mut Parser, mut depth: usize) -> Option<Prefix> {
    loop {
        let kind = p.nth(0);
        if names::RECORD_LABEL.contains(kind) {
            let mut m = p.start();
            names::label(p);
            if p.eat(SyntaxKind::EQUAL) {
                m.set_kind(p, SyntaxKind::RecordUpdateLeaf);
                return Some(Prefix::Update { depth });
            }
            if p.at(SyntaxKind::LEFT_CURLY) {
                m.set_kind(p, SyntaxKind::RecordUpdateBranch);
                p.open(SyntaxKind::RecordUpdates);
                p.consume();
                depth += 1;
                continue;
            }
            m.cancel(p);
        } else if matches!(kind, SyntaxKind::RIGHT_CURLY | SyntaxKind::END_OF_FILE)
            || EXPRESSION_ATOM_RECOVERY.contains(kind)
        {
            p.expect(SyntaxKind::RIGHT_CURLY);
            p.close(2);
            if depth == 0 {
                return None;
            }
            depth -= 1;
        } else {
            p.error_recover("Unexpected token in record update");
            continue;
        }
        generic::separator(p, SyntaxKind::RIGHT_CURLY);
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

#[inline(always)]
fn expression_atom(p: &mut Parser, kind: SyntaxKind) {
    if names::LOWER.contains(kind) {
        p.open(SyntaxKind::ExpressionVariable);
        p.advance(Event::QualifiedName { kind: SyntaxKind::LOWER });
    } else if kind == SyntaxKind::UPPER {
        p.open(SyntaxKind::ExpressionConstructor);
        p.advance(Event::QualifiedName { kind: SyntaxKind::UPPER });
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
            _ => unreachable!(),
        };
        p.open(node);
        p.consume();
    }
    p.close(1);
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
