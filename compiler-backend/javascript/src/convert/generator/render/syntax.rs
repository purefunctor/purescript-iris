//! JavaScript expressions for atomic functional syntax.

use files::FileId;
use functional::tree::{
    BinaryOperator as FunctionalBinaryOperator, Comparison, Literal, ReflectableEvidence,
    ReflectableOrdering, SynthesizedEvidence, UnaryOperator as FunctionalUnaryOperator,
};
use itertools::Itertools;
use smol_str::{SmolStr, format_smolstr};

use crate::error::{ModuleError, ModuleResult, UnsupportedState};
use crate::tree::{BinaryOperator, ExpressionId, ObjectProperty, Tree, UnaryOperator};

use super::Generator;

pub(super) fn literal_expression(
    tree: &mut Tree,
    literal: &Literal,
    file_id: FileId,
) -> ModuleResult<ExpressionId> {
    match literal {
        Literal::String(value) => Ok(tree.string_utf16(value.as_utf16())),
        Literal::Char(value) => Ok(tree.string(value.to_string())),
        Literal::Boolean(value) => Ok(tree.boolean(*value)),
        Literal::Integer(value) => {
            let integer = i32::try_from(*value).map_err(|_| {
                let state = UnsupportedState::InvalidInteger { value: *value };
                ModuleError::Unsupported { file_id, state }
            })?;
            Ok(integer_expression(tree, integer))
        }
        Literal::Number(value) => {
            let number = value.parse::<f64>().map_err(|_| ModuleError::Unsupported {
                file_id,
                state: UnsupportedState::InvalidNumber { value: value.to_string() },
            })?;
            if !number.is_finite() {
                return Err(ModuleError::Unsupported {
                    file_id,
                    state: UnsupportedState::InvalidNumber { value: value.to_string() },
                });
            }
            Ok(tree.number(number.to_string()))
        }
    }
}

fn integer_expression(tree: &mut Tree, value: i32) -> ExpressionId {
    let value = tree.number(value.to_string());
    integer_coercion_expression(tree, value)
}

pub(super) fn integer_coercion_expression(tree: &mut Tree, value: ExpressionId) -> ExpressionId {
    let zero = tree.number("0");
    tree.binary(BinaryOperator::BitwiseOr, value, zero)
}

pub(super) fn unary_expression(
    tree: &mut Tree,
    operator: FunctionalUnaryOperator,
    value: ExpressionId,
) -> ExpressionId {
    match operator {
        FunctionalUnaryOperator::BooleanNot => tree.unary(UnaryOperator::LogicalNot, value),
        FunctionalUnaryOperator::IntegerNegate => {
            let value = tree.unary(UnaryOperator::Negate, value);
            integer_coercion_expression(tree, value)
        }
        FunctionalUnaryOperator::IntegerComplement => tree.unary(UnaryOperator::BitwiseNot, value),
        FunctionalUnaryOperator::NumberNegate => tree.unary(UnaryOperator::Negate, value),
        FunctionalUnaryOperator::ArrayLength => tree.member(value, "length"),
    }
}

pub(super) fn binary_expression(
    tree: &mut Tree,
    runtime_namespace: &str,
    operator: FunctionalBinaryOperator,
    left: ExpressionId,
    right: ExpressionId,
) -> ExpressionId {
    match operator {
        FunctionalBinaryOperator::BooleanAnd => {
            tree.binary(BinaryOperator::LogicalAnd, left, right)
        }
        FunctionalBinaryOperator::BooleanOr => tree.binary(BinaryOperator::LogicalOr, left, right),
        FunctionalBinaryOperator::IntegerAdd => {
            integer_binary_expression(tree, BinaryOperator::Add, left, right)
        }
        FunctionalBinaryOperator::IntegerSubtract => {
            integer_binary_expression(tree, BinaryOperator::Subtract, left, right)
        }
        FunctionalBinaryOperator::IntegerMultiply => {
            integer_binary_expression(tree, BinaryOperator::Multiply, left, right)
        }
        FunctionalBinaryOperator::IntegerDivide => {
            runtime_call_expression(tree, runtime_namespace, "intDiv", vec![left, right])
        }
        FunctionalBinaryOperator::IntegerModulo => {
            runtime_call_expression(tree, runtime_namespace, "intMod", vec![left, right])
        }
        FunctionalBinaryOperator::IntegerAnd => {
            tree.binary(BinaryOperator::BitwiseAnd, left, right)
        }
        FunctionalBinaryOperator::IntegerOr => tree.binary(BinaryOperator::BitwiseOr, left, right),
        FunctionalBinaryOperator::IntegerXor => {
            tree.binary(BinaryOperator::BitwiseXor, left, right)
        }
        FunctionalBinaryOperator::IntegerShiftLeft => {
            tree.binary(BinaryOperator::ShiftLeft, left, right)
        }
        FunctionalBinaryOperator::IntegerShiftRight => {
            tree.binary(BinaryOperator::ShiftRight, left, right)
        }
        FunctionalBinaryOperator::IntegerZeroFillShiftRight => {
            tree.binary(BinaryOperator::UnsignedShiftRight, left, right)
        }
        FunctionalBinaryOperator::NumberAdd | FunctionalBinaryOperator::StringAppend => {
            tree.binary(BinaryOperator::Add, left, right)
        }
        FunctionalBinaryOperator::NumberSubtract => {
            tree.binary(BinaryOperator::Subtract, left, right)
        }
        FunctionalBinaryOperator::NumberMultiply => {
            tree.binary(BinaryOperator::Multiply, left, right)
        }
        FunctionalBinaryOperator::NumberDivide => tree.binary(BinaryOperator::Divide, left, right),
        FunctionalBinaryOperator::Comparison { comparison, .. } => {
            let operator = match comparison {
                Comparison::Equal => BinaryOperator::StrictEqual,
                Comparison::NotEqual => BinaryOperator::StrictNotEqual,
                Comparison::LessThan => BinaryOperator::LessThan,
                Comparison::LessThanOrEqual => BinaryOperator::LessThanOrEqual,
                Comparison::GreaterThan => BinaryOperator::GreaterThan,
                Comparison::GreaterThanOrEqual => BinaryOperator::GreaterThanOrEqual,
            };
            tree.binary(operator, left, right)
        }
    }
}

fn runtime_call_expression(
    tree: &mut Tree,
    runtime_namespace: &str,
    helper: &str,
    arguments: Vec<ExpressionId>,
) -> ExpressionId {
    let runtime = tree.identifier(runtime_namespace);
    let helper = tree.member(runtime, helper);
    tree.pure_call(helper, arguments)
}

fn integer_binary_expression(
    tree: &mut Tree,
    operator: BinaryOperator,
    left: ExpressionId,
    right: ExpressionId,
) -> ExpressionId {
    let value = tree.binary(operator, left, right);
    integer_coercion_expression(tree, value)
}

pub(super) fn curried_call_expression(
    tree: &mut Tree,
    function: ExpressionId,
    arguments: Vec<ExpressionId>,
    synthetic: bool,
) -> ExpressionId {
    if arguments.is_empty() {
        return if synthetic {
            tree.pure_call(function, Vec::new())
        } else {
            tree.call(function, Vec::new())
        };
    }
    let arguments = arguments.into_iter();
    let mut arguments = arguments.peekable();
    let mut expression = function;
    while let Some(argument) = arguments.next() {
        expression = if synthetic && arguments.peek().is_none() {
            tree.pure_call(expression, vec![argument])
        } else {
            tree.call(expression, vec![argument])
        };
    }
    expression
}

impl Generator<'_> {
    pub(super) fn construct(
        &self,
        tree: &mut Tree,
        name: &str,
        values: Vec<ExpressionId>,
    ) -> ExpressionId {
        if values.is_empty() {
            return tree.string(name);
        }
        if let Some(worker) = self.constructor_workers.get(&(name, values.len())) {
            let function = tree.identifier(worker);
            return tree.pure_call(function, values);
        }

        constructor_object(tree, name, values)
    }
}

fn constructor_object(tree: &mut Tree, name: &str, values: Vec<ExpressionId>) -> ExpressionId {
    let tag = tree.string(name);
    let mut properties = Vec::with_capacity(values.len() + 1);
    properties.push(ObjectProperty::Field { name: SmolStr::new_static("tag"), value: tag });
    for (index, value) in values.into_iter().enumerate() {
        properties.push(ObjectProperty::Field { name: format_smolstr!("_{}", index + 1), value });
    }
    tree.object(properties)
}

pub(super) fn constructor_expression(
    tree: &mut Tree,
    name: &str,
    arity: usize,
    curried: bool,
) -> ExpressionId {
    if arity == 0 {
        return tree.string(name);
    }

    let arguments = (0..arity).map(|index| format_smolstr!("$value{index}")).collect_vec();
    let values = arguments.iter().map(|arg| tree.identifier(arg)).collect();
    let mut expression = constructor_object(tree, name, values);
    if !curried {
        return tree.arrow(None, arguments, expression);
    }

    for argument in arguments.into_iter().rev() {
        expression = tree.arrow(None, vec![argument], expression);
    }
    expression
}

pub(super) fn synthesized_evidence_expression(
    tree: &mut Tree,
    evidence: &SynthesizedEvidence,
) -> ExpressionId {
    match evidence {
        SynthesizedEvidence::IsSymbol(symbol) => {
            let symbol = tree.string_utf16(symbol.as_utf16());
            let reflect = tree.arrow(None, vec![SmolStr::new_static("$proxy")], symbol);
            tree.object(vec![ObjectProperty::Field {
                name: SmolStr::new_static("reflectSymbol"),
                value: reflect,
            }])
        }
        SynthesizedEvidence::Reflectable(evidence) => {
            let value = match evidence {
                ReflectableEvidence::Integer(value) => integer_expression(tree, *value),
                ReflectableEvidence::String(value) => tree.string_utf16(value.as_utf16()),
                ReflectableEvidence::Boolean(value) => tree.boolean(*value),
                ReflectableEvidence::Ordering(ordering) => {
                    let tag = match ordering {
                        ReflectableOrdering::Less => "LT",
                        ReflectableOrdering::Equal => "EQ",
                        ReflectableOrdering::Greater => "GT",
                    };
                    tree.string(tag)
                }
            };
            let reflect = tree.arrow(None, vec![SmolStr::new_static("$proxy")], value);
            tree.object(vec![ObjectProperty::Field {
                name: SmolStr::new_static("reflectType"),
                value: reflect,
            }])
        }
    }
}

pub(super) fn combine_conditions(
    tree: &mut Tree,
    conditions: Vec<ExpressionId>,
) -> Option<ExpressionId> {
    let mut conditions = conditions.into_iter();
    let first = conditions.next()?;
    Some(
        conditions.fold(first, |condition, next| {
            tree.binary(BinaryOperator::LogicalAnd, condition, next)
        }),
    )
}
