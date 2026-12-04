use functional::tree::Origin;
use oxc_syntax::precedence::Precedence;
use smol_str::SmolStr;

use crate::convert::identifier_has_valid_syntax;
use crate::program_text::{
    Fragment, Mark, NameIndex, Op, ProgramText, Scope, Tape, write_quoted, write_quoted_utf16,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Identifier,
    String,
    Number { negative: bool, integer: bool },
    Atom,
    Expression(Precedence),
    Logical(Precedence),
    Call { pure: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExpressionId {
    run: Fragment,
    mark: Mark,
    shape: Shape,
}

pub(crate) struct Tree<'a>(pub(crate) &'a ProgramText);

pub(crate) enum ObjectProperty {
    Field { name: SmolStr, value: ExpressionId },
    Computed { key: ExpressionId, value: ExpressionId },
    Spread(ExpressionId),
}

pub(crate) enum ArrayElement {
    Value(ExpressionId),
    Spread(ExpressionId),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum UnaryOperator {
    LogicalNot,
    Negate,
    BitwiseNot,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum BinaryOperator {
    StrictEqual,
    StrictNotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    BitwiseOr,
    BitwiseAnd,
    BitwiseXor,
    ShiftLeft,
    ShiftRight,
    UnsignedShiftRight,
    LogicalAnd,
    LogicalOr,
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl BinaryOperator {
    fn syntax(self) -> (&'static str, Precedence) {
        use BinaryOperator::*;
        match self {
            StrictEqual => (" === ", Precedence::Equals),
            StrictNotEqual => (" !== ", Precedence::Equals),
            LessThan => (" < ", Precedence::Compare),
            LessThanOrEqual => (" <= ", Precedence::Compare),
            GreaterThan => (" > ", Precedence::Compare),
            GreaterThanOrEqual => (" >= ", Precedence::Compare),
            BitwiseOr => (" | ", Precedence::BitwiseOr),
            BitwiseAnd => (" & ", Precedence::BitwiseAnd),
            BitwiseXor => (" ^ ", Precedence::BitwiseXor),
            ShiftLeft => (" << ", Precedence::Shift),
            ShiftRight => (" >> ", Precedence::Shift),
            UnsignedShiftRight => (" >>> ", Precedence::Shift),
            LogicalAnd => (" && ", Precedence::LogicalAnd),
            LogicalOr => (" || ", Precedence::LogicalOr),
            Add => (" + ", Precedence::Add),
            Subtract => (" - ", Precedence::Add),
            Multiply => (" * ", Precedence::Multiply),
            Divide => (" / ", Precedence::Multiply),
        }
    }
}

impl Tape {
    pub(crate) fn expression(&mut self, value: &ExpressionId, level: Precedence) {
        self.operand(value, level as u8, true);
    }

    fn operand(&mut self, value: &ExpressionId, level: u8, flatten_logical: bool) {
        if matches!(value.shape, Shape::Identifier | Shape::String) {
            self.op(Op::MarkedText(value.mark, value.run));
            return;
        }
        let wrap = match value.shape {
            Shape::Expression(p) => level >= p as u8,
            Shape::Logical(p) => level > p as u8 || (!flatten_logical && level == p as u8),
            Shape::Call { pure } => pure && level >= Precedence::Postfix as u8,
            Shape::Number { negative: true, .. } => level >= Precedence::Prefix as u8,
            _ => false,
        };
        if let Shape::Number { negative: true, .. } = value.shape {
            self.op(Op::Map(value.mark));
            if !wrap {
                self.op(Op::MinusSpace);
            }
        }
        if let Shape::Call { pure: true } = value.shape {
            self.op(Op::Pure { mark: value.mark, parenthesized: wrap });
        } else if wrap {
            self.literal("(");
        }
        self.op(Op::Include(value.run));
        if wrap {
            self.literal(")");
        }
        if level == Precedence::Postfix as u8 {
            self.op(Op::Postfix(value.mark));
        }
    }

    pub(crate) fn parameters(&mut self, parameters: &[SmolStr], name: Option<NameIndex>) {
        if parameters.is_empty() {
            self.literal("()");
        } else {
            self.literal("(");
            self.marked_text(name, |out| {
                for (index, parameter) in parameters.iter().enumerate() {
                    if index != 0 {
                        out.push_str(", ");
                    }
                    out.push_str(parameter);
                }
                out.push(')');
            });
        }
    }
}

impl ExpressionId {
    pub(crate) fn clear_call_purity(&mut self) {
        if let Shape::Call { pure } = &mut self.shape {
            *pure = false;
        }
    }
    pub(crate) fn is_string(&self) -> bool {
        self.shape == Shape::String
    }
}

impl<'a> Tree<'a> {
    pub(crate) fn enter_origin(&self, origin: Option<Origin>) -> Scope<'a, Option<Origin>> {
        self.0.enter_origin(origin)
    }
    pub(crate) fn duplicate(&self, expression: &ExpressionId) -> ExpressionId {
        expression.clone()
    }
    pub(crate) fn expression_identifier(&self, expression: &ExpressionId) -> Option<SmolStr> {
        let Shape::Identifier = expression.shape else { return None };
        Some(self.0.record(|tape| SmolStr::new(tape.get_text(expression.run))))
    }
    pub(crate) fn expression_is_atomic(&self, expression: &ExpressionId) -> bool {
        matches!(
            expression.shape,
            Shape::Identifier | Shape::Atom | Shape::String | Shape::Number { .. }
        )
    }

    fn build(
        &self,
        name: Option<NameIndex>,
        write: impl FnOnce(&mut Tape, Mark) -> Shape,
    ) -> ExpressionId {
        self.0.record(|tape| {
            let start = tape.here();
            let mark = tape.mark(name);
            let shape = write(tape, mark);
            ExpressionId { run: tape.since(start), mark, shape }
        })
    }

    pub(crate) fn identifier(&self, name: impl AsRef<str>) -> ExpressionId {
        self.0.record(|tape| ExpressionId {
            run: tape.store_text(name.as_ref()),
            mark: tape.mark(None),
            shape: Shape::Identifier,
        })
    }
    pub(crate) fn string(&self, value: impl AsRef<str>) -> ExpressionId {
        self.0.record(|tape| ExpressionId {
            run: tape.write_text(|out| write_quoted(value.as_ref(), out)),
            mark: tape.mark(None),
            shape: Shape::String,
        })
    }
    pub(crate) fn string_utf16(&self, value: &[u16]) -> ExpressionId {
        self.0.record(|tape| ExpressionId {
            run: tape.write_text(|out| write_quoted_utf16(value, out)),
            mark: tape.mark(None),
            shape: Shape::String,
        })
    }
    pub(crate) fn number(&self, number: f64) -> ExpressionId {
        self.build(None, |tape, mark| {
            let negative = number.is_sign_negative() && !number.is_nan();
            if negative {
                tape.literal("-");
            } else {
                tape.op(Op::Map(mark));
            }
            if !number.is_finite() {
                tape.literal(if number.is_nan() { "NaN" } else { "Infinity" });
                return Shape::Number { negative, integer: false };
            }
            oxc_ecmascript::with_number_literal(number.abs(), |text| {
                tape.dynamic(text);
                Shape::Number {
                    negative,
                    integer: !text.bytes().any(|b| matches!(b, b'.' | b'e' | b'x')),
                }
            })
        })
    }
    pub(crate) fn boolean(&self, value: bool) -> ExpressionId {
        self.build(None, |tape, mark| {
            tape.op(Op::Map(mark));
            tape.literal(if value { "true" } else { "false" });
            Shape::Atom
        })
    }
    pub(crate) fn null(&self) -> ExpressionId {
        self.build(None, |tape, mark| {
            tape.op(Op::Map(mark));
            tape.literal("null");
            Shape::Atom
        })
    }

    pub(crate) fn array(&self, elements: Vec<ExpressionId>) -> ExpressionId {
        self.array_items(elements.into_iter().map(ArrayElement::Value))
    }
    pub(crate) fn spread_array(&self, elements: Vec<ArrayElement>) -> ExpressionId {
        self.array_items(elements.into_iter())
    }
    fn array_items(&self, elements: impl ExactSizeIterator<Item = ArrayElement>) -> ExpressionId {
        self.build(None, |tape, mark| {
            let multiline = elements.len() > 2;
            tape.op(Op::Map(mark));
            tape.literal("[");
            if multiline {
                tape.op(Op::Deeper);
            }
            for (index, element) in elements.enumerate() {
                if index != 0 {
                    tape.literal(if multiline { "," } else { ", " });
                }
                if multiline {
                    tape.op(Op::LineIndent);
                }
                let value = match element {
                    ArrayElement::Value(value) => value,
                    ArrayElement::Spread(value) => {
                        tape.map(None);
                        tape.literal("...");
                        value
                    }
                };
                tape.expression(&value, Precedence::Comma);
            }
            if multiline {
                tape.op(Op::Shallower);
                tape.op(Op::LineIndent);
            }
            tape.op(Op::Map(mark));
            tape.literal("]");
            Shape::Expression(Precedence::Member)
        })
    }
    pub(crate) fn object(&self, properties: Vec<ObjectProperty>) -> ExpressionId {
        self.build(None, |tape, mark| {
            let count = properties.len();
            let multiline = count > 1;
            tape.op(Op::ObjectStart);
            tape.op(Op::Map(mark));
            tape.literal("{");
            if multiline {
                tape.op(Op::Deeper);
            }
            for (index, property) in properties.into_iter().enumerate() {
                if index != 0 {
                    tape.literal(",");
                }
                if multiline {
                    tape.op(Op::LineIndent);
                } else {
                    tape.literal(" ");
                }
                let value = match property {
                    ObjectProperty::Field { name, value } => {
                        let computed = name == "__proto__";
                        let shorthand = !computed
                            && value.shape == Shape::Identifier
                            && tape.get_text(value.run) == name.as_str();
                        if !shorthand {
                            if computed {
                                tape.literal("[");
                            }
                            tape.map(None);
                            if !computed && identifier_has_valid_syntax(&name) {
                                tape.dynamic(&name);
                            } else {
                                tape.quoted(&name);
                            }
                            tape.literal(if computed { "]: " } else { ": " });
                        }
                        value
                    }
                    ObjectProperty::Computed { key, value } => {
                        tape.literal("[");
                        tape.expression(&key, Precedence::Comma);
                        tape.literal("]: ");
                        value
                    }
                    ObjectProperty::Spread(value) => {
                        tape.map(None);
                        tape.literal("...");
                        value
                    }
                };
                tape.expression(&value, Precedence::Comma);
            }
            if multiline {
                tape.op(Op::Shallower);
                tape.op(Op::LineIndent);
            } else if count != 0 {
                tape.literal(" ");
            }
            tape.op(Op::Map(mark));
            tape.literal("}");
            tape.op(Op::ObjectEnd);
            Shape::Expression(Precedence::Member)
        })
    }
    pub(crate) fn call(
        &self,
        callee: ExpressionId,
        arguments: impl IntoIterator<Item = ExpressionId>,
    ) -> ExpressionId {
        self.call_with_purity(callee, arguments, false)
    }
    pub(crate) fn pure_call(
        &self,
        callee: ExpressionId,
        arguments: impl IntoIterator<Item = ExpressionId>,
    ) -> ExpressionId {
        self.call_with_purity(callee, arguments, true)
    }
    pub(crate) fn call_with_purity(
        &self,
        callee: ExpressionId,
        arguments: impl IntoIterator<Item = ExpressionId>,
        pure: bool,
    ) -> ExpressionId {
        self.named_call(callee, arguments, pure, None)
    }
    pub(crate) fn named_call(
        &self,
        callee: ExpressionId,
        arguments: impl IntoIterator<Item = ExpressionId>,
        pure: bool,
        name: Option<NameIndex>,
    ) -> ExpressionId {
        self.build(name, |tape, mark| {
            tape.expression(&callee, Precedence::Postfix);
            tape.literal("(");
            for (index, arg) in arguments.into_iter().enumerate() {
                if index != 0 {
                    tape.literal(", ");
                }
                tape.expression(&arg, Precedence::Comma);
            }
            tape.op(Op::Map(mark));
            tape.literal(")");
            Shape::Call { pure }
        })
    }
    pub(crate) fn member(&self, object: ExpressionId, property: impl AsRef<str>) -> ExpressionId {
        let property = property.as_ref();
        if !identifier_has_valid_syntax(property) {
            return self.index(object, self.string(property));
        }
        self.build(None, |tape, _| {
            tape.expression(&object, Precedence::Postfix);
            tape.literal(
                if matches!(object.shape, Shape::Number { negative: false, integer: true }) {
                    " ."
                } else {
                    "."
                },
            );
            tape.marked_text(None, |out| out.push_str(property));
            Shape::Expression(Precedence::Member)
        })
    }
    pub(crate) fn index(&self, object: ExpressionId, index: ExpressionId) -> ExpressionId {
        self.build(None, |tape, _| {
            tape.expression(&object, Precedence::Postfix);
            tape.literal("[");
            tape.expression(&index, Precedence::Lowest);
            tape.literal("]");
            Shape::Expression(Precedence::Member)
        })
    }
    pub(crate) fn assignment(&self, target: ExpressionId, value: ExpressionId) -> ExpressionId {
        self.build(None, |tape, mark| {
            tape.op(Op::Map(mark));
            tape.expression(&target, Precedence::Comma);
            tape.literal(" = ");
            tape.expression(&value, Precedence::Comma);
            Shape::Expression(Precedence::Assign)
        })
    }
    pub(crate) fn unary(&self, operator: UnaryOperator, value: ExpressionId) -> ExpressionId {
        self.build(None, |tape, mark| {
            if matches!(operator, UnaryOperator::Negate) {
                tape.op(Op::MinusSpace);
            }
            tape.op(Op::Map(mark));
            tape.literal(match operator {
                UnaryOperator::LogicalNot => "!",
                UnaryOperator::Negate => "-",
                UnaryOperator::BitwiseNot => "~",
            });
            tape.expression(&value, Precedence::Exponentiation);
            Shape::Expression(Precedence::Prefix)
        })
    }
    pub(crate) fn binary(
        &self,
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
    ) -> ExpressionId {
        self.build(None, |tape, _| {
            let (symbol, level) = operator.syntax();
            tape.operand(&left, level as u8 - 1, false);
            tape.literal(symbol);
            tape.expression(&right, level);
            if matches!(operator, BinaryOperator::LogicalAnd | BinaryOperator::LogicalOr) {
                Shape::Logical(level)
            } else {
                Shape::Expression(level)
            }
        })
    }
    pub(crate) fn conditional(
        &self,
        condition: ExpressionId,
        then: ExpressionId,
        else_: ExpressionId,
    ) -> ExpressionId {
        self.build(None, |tape, _| {
            tape.expression(&condition, Precedence::Conditional);
            tape.literal(" ? ");
            tape.expression(&then, Precedence::Yield);
            tape.literal(" : ");
            tape.expression(&else_, Precedence::Yield);
            Shape::Expression(Precedence::Conditional)
        })
    }
    pub(crate) fn arrow(
        &self,
        name: Option<NameIndex>,
        parameters: &[SmolStr],
        body: ExpressionId,
    ) -> ExpressionId {
        self.build(name, |tape, _| {
            tape.parameters(parameters, name);
            tape.literal(" => ");
            tape.op(Op::ArrowStart);
            tape.expression(&body, Precedence::Comma);
            Shape::Expression(Precedence::Assign)
        })
    }
    pub(crate) fn block_arrow(
        &self,
        name: Option<NameIndex>,
        parameters: &[SmolStr],
        body: Fragment,
    ) -> ExpressionId {
        self.build(name, |tape, _| {
            tape.parameters(parameters, name);
            tape.literal(" => ");
            tape.op(Op::Include(body));
            Shape::Expression(Precedence::Assign)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicated_call_keeps_independent_purity() {
        let text = ProgramText::default();
        let tree = Tree(&text);
        let original = tree.pure_call(tree.identifier("f"), []);
        let mut copy = tree.duplicate(&original);
        copy.clear_call_purity();
        let array = tree.array(vec![original, tree.call(copy, [])]);
        assert_eq!(text.finish(&[array.run], false).0, "[/* @__PURE__ */ f(), f()()]");
    }

    #[test]
    fn string_preserves_utf16_code_units() {
        let text = ProgramText::default();
        let tree = Tree(&text);
        let value = tree.string_utf16(&[0xd800, 0xfffd, 0xdfff, 0xd800, 0xdc00]);
        let run = text.record(|tape| {
            let start = tape.here();
            tape.expression(&value, Precedence::Lowest);
            tape.since(start)
        });
        assert_eq!(text.finish(&[run], false).0, "\"\\ud800\u{fffd}\\udfff\u{10000}\"");
    }
}
