use std::fmt::Write;

use itertools::Itertools;

use crate::ir::{
    Cleanup, Comparison, Function, FunctionKind, Instruction, Operand, Primitive, Program,
    Terminator, Type, Value, Variable,
};

pub fn render_program(program: &Program) -> String {
    let mut output = String::new();
    if !program.initialization.is_empty() {
        let names = program.initialization.iter().map(|caf| &program.cafs[caf.index()].name);
        let _ = writeln!(output, "initialize {}\n", names.format(", "));
    }
    for function in &program.functions {
        output.push_str(&render_function(program, function));
        output.push('\n');
    }
    output
}

pub fn render_function(program: &Program, function: &Function) -> String {
    let mut output = String::new();
    let parameters = function.parameters.iter().zip(&function.borrowed);
    let parameters = parameters.map(|(&parameter, &borrowed)| {
        let ownership = if borrowed { "&" } else { "" };
        format!("{parameter}: {ownership}{}", type_name(function.variable_type(parameter)))
    });
    let kind = match function.kind {
        FunctionKind::Worker => String::new(),
        FunctionKind::Closure { arity } => format!(" closure/{arity}"),
        FunctionKind::Caf(_) => " initializer".to_string(),
        FunctionKind::Entry => " entry".to_string(),
    };
    let _ = writeln!(
        output,
        "function {}({}) -> {}{kind}",
        function.name,
        parameters.format(", "),
        type_name(function.result)
    );
    for (index, block) in function.blocks.iter().enumerate() {
        let parameters = block.parameters.iter().map(|&parameter| {
            format!("{parameter}: {}", type_name(function.variable_type(parameter)))
        });
        let _ = writeln!(output, "  b{index}({}):", parameters.format(", "));
        for instruction in &block.instructions {
            let _ = writeln!(output, "    {}", instruction_text(program, function, instruction));
        }
        let _ = writeln!(output, "    {}", terminator_text(program, &block.terminator));
    }
    output
}

fn type_name(variable_type: Type) -> &'static str {
    match variable_type {
        Type::Int => "Int",
        Type::Number => "Number",
        Type::Boolean => "Boolean",
        Type::Char => "Char",
        Type::Heap => "Heap",
        Type::Uniform => "Uniform",
    }
}

fn variables(variables: &[Variable]) -> String {
    variables.iter().map(|variable| variable.to_string()).join(", ")
}

fn instruction_text(program: &Program, function: &Function, instruction: &Instruction) -> String {
    match instruction {
        Instruction::Let { target, value } => {
            let target_type = type_name(function.variable_type(*target));
            let cleanup = value.cleanup().map(cleanup_text).unwrap_or_default();
            format!("{target}: {target_type} = {}{cleanup}", value_text(program, value))
        }
        Instruction::ReferenceWrite { reference, value } => format!("write {reference} := {value}"),
        Instruction::Dup { variable } => format!("dup {variable}"),
        Instruction::Drop { variable } => format!("drop {variable}"),
        Instruction::Unpack { object, fields, taken, token } => {
            let token = token.map(|token| format!(" reuse {token}")).unwrap_or_default();
            format!("unpack {object}/{fields} keep [{}]{token}", taken.iter().join(", "))
        }
    }
}

fn cleanup_text(cleanup: &Cleanup) -> String {
    if cleanup.is_empty() {
        return String::new();
    }

    let tokens = cleanup.tokens.iter().map(|token| format!("token {token}"));
    let owned = cleanup.owned.iter().map(|variable| variable.to_string());
    format!(" unwind [{}]", owned.chain(tokens).format(", "))
}

fn value_text(program: &Program, value: &Value) -> String {
    match value {
        Value::Integer(integer) => integer.to_string(),
        Value::Number(bits) => format!("{:?}", f64::from_bits(*bits)),
        Value::Boolean(boolean) => boolean.to_string(),
        Value::Char(character) => format!("char {character}"),
        Value::Unit => "unit".to_string(),
        Value::Constant(constant) => format!("constant {}", constant.index()),
        Value::Caf(caf) => format!("global {}", program.cafs[caf.index()].name),
        Value::Convert { value } => format!("convert {value}"),
        Value::Primitive { operator, arguments } => {
            format!("{} {}", primitive_name(*operator), variables(arguments))
        }
        Value::Construct { tag, fields, token } => {
            let token = token.map(|token| format!(" reusing {token}")).unwrap_or_default();
            format!("construct {tag} [{}]{token}", variables(fields))
        }
        Value::Field { object, index, .. } => format!("field {object}.{index}"),
        Value::Capture { closure, index } => format!("capture {closure}.{index}"),
        Value::Tag { object } => format!("tag {object}"),
        Value::Closure { function, arity, captures } => {
            let name = &program.function(*function).name;
            format!("closure {name}/{arity} [{}]", variables(captures))
        }
        Value::Record { shape, fields } => {
            let labels = &program.shapes[shape.index()];
            let fields = labels.iter().zip(fields);
            let fields = fields.map(|(label, field)| {
                let label = &program.labels[label.index()];
                format!("{label}: {field}")
            });
            format!("record {{ {} }}", fields.format(", "))
        }
        Value::RecordGet { record, label } => {
            format!("{record}.{}", program.labels[label.index()])
        }
        Value::RecordUpdate { record, labels, values } => {
            let updates = labels.iter().zip(values);
            let updates = updates
                .map(|(label, value)| format!("{} = {value}", program.labels[label.index()]));
            format!("update {record} {{ {} }}", updates.format(", "))
        }
        Value::Array { elements } => format!("array [{}]", variables(elements)),
        Value::ArrayIndex { array, index } => format!("index {array}[{index}]"),
        Value::Call { function, arguments, .. } => {
            format!("call {}({})", program.function(*function).name, variables(arguments))
        }
        Value::Foreign { foreign, arguments, .. } => {
            let foreign = &program.foreigns[foreign.index()];
            let arguments = arguments.iter().zip(foreign.consumed.iter().by_vals());
            let arguments = arguments.map(|(argument, consumed)| {
                if consumed { format!("owned {argument}") } else { argument.to_string() }
            });
            format!("foreign {}({})", foreign.symbol, arguments.format(", "))
        }
        Value::Apply { closure, arguments, .. } => {
            format!("apply {closure}({})", variables(arguments))
        }
        Value::ReferenceNew { value } => format!("ref.new {value}"),
        Value::ReferenceRead { reference } => format!("ref.read {reference}"),
    }
}

fn terminator_text(program: &Program, terminator: &Terminator) -> String {
    match terminator {
        Terminator::Return { value } => format!("return {value}"),
        Terminator::TailCall { function, arguments } => {
            format!("tail call {}({})", program.function(*function).name, variables(arguments))
        }
        Terminator::TailApply { closure, arguments } => {
            format!("tail apply {closure}({})", variables(arguments))
        }
        Terminator::Jump { target, arguments } => {
            format!("jump {target}({})", variables(arguments))
        }
        Terminator::Branch { condition, then, otherwise } => {
            format!("branch {condition} {then} {otherwise}")
        }
        Terminator::Switch { value, cases, default } => {
            let cases = cases.iter().map(|(tag, block)| format!("{tag} => {block}"));
            format!("switch {value} [{}] else {default}", cases.format(", "))
        }
        Terminator::Fail { message } => format!("fail {message:?}"),
        Terminator::Pending => "pending".to_string(),
    }
}

pub(crate) fn primitive_name(operator: Primitive) -> String {
    let name = match operator {
        Primitive::IntegerAdd => "integer.add",
        Primitive::IntegerSubtract => "integer.subtract",
        Primitive::IntegerMultiply => "integer.multiply",
        Primitive::IntegerDivide => "integer.divide",
        Primitive::IntegerModulo => "integer.modulo",
        Primitive::IntegerAnd => "integer.and",
        Primitive::IntegerOr => "integer.or",
        Primitive::IntegerXor => "integer.xor",
        Primitive::IntegerShiftLeft => "integer.shift_left",
        Primitive::IntegerShiftRight => "integer.shift_right",
        Primitive::IntegerZeroFillShiftRight => "integer.zero_fill_shift_right",
        Primitive::IntegerNegate => "integer.negate",
        Primitive::IntegerComplement => "integer.complement",
        Primitive::NumberAdd => "number.add",
        Primitive::NumberSubtract => "number.subtract",
        Primitive::NumberMultiply => "number.multiply",
        Primitive::NumberDivide => "number.divide",
        Primitive::NumberNegate => "number.negate",
        Primitive::BooleanNot => "boolean.not",
        Primitive::StringAppend => "string.append",
        Primitive::StringEqual => "string.equal",
        Primitive::ArrayLength => "array.length",
        Primitive::Compare { operand, comparison } => {
            let operand = match operand {
                Operand::Integer => "integer",
                Operand::Number => "number",
                Operand::Boolean => "boolean",
                Operand::Char => "char",
                Operand::String => "string",
            };
            let comparison = match comparison {
                Comparison::Equal => "equal",
                Comparison::NotEqual => "not_equal",
                Comparison::LessThan => "less_than",
                Comparison::LessThanOrEqual => "less_than_or_equal",
                Comparison::GreaterThan => "greater_than",
                Comparison::GreaterThanOrEqual => "greater_than_or_equal",
            };
            return format!("{operand}.{comparison}");
        }
    };
    name.to_string()
}
