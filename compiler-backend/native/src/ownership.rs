use rustc_hash::FxHashMap;

use crate::ir::{Cleanup, Function, Instruction, Program, Terminator, Value, Variable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Class {
    Unboxed,
    Immortal,
    Owned,
    Borrowed,
    Derived { root: Variable, alias: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Use {
    Consume,
    Borrow,
}

pub(crate) fn field_sources(function: &Function) -> FxHashMap<Variable, (Variable, u32)> {
    let mut fields = FxHashMap::default();
    for instruction in function.blocks.iter().flat_map(|block| &block.instructions) {
        let Instruction::Let { target, value } = instruction else { continue };
        match value {
            Value::Field { object, index, .. } => {
                fields.insert(*target, (*object, *index));
            }
            Value::Convert { value } if function.variable_type(*target).is_counted() => {
                if let Some(&source) = fields.get(value) {
                    fields.insert(*target, source);
                }
            }
            _ => {}
        }
    }
    fields
}

pub(crate) fn classes(function: &Function) -> Vec<Class> {
    let mut classes = vec![Class::Unboxed; function.variables.len()];
    for (&parameter, &borrowed) in function.parameters.iter().zip(&function.borrowed) {
        classes[parameter.index()] = if !function.variable_type(parameter).is_counted() {
            Class::Unboxed
        } else if borrowed {
            Class::Borrowed
        } else {
            Class::Owned
        };
    }
    for block in &function.blocks {
        for &parameter in &block.parameters {
            if function.variable_type(parameter).is_counted() {
                classes[parameter.index()] = Class::Owned;
            }
        }
    }
    for block in &function.blocks {
        for instruction in &block.instructions {
            let Instruction::Let { target, value } = instruction else {
                continue;
            };
            let counted = function.variable_type(*target).is_counted();
            let class = if !counted {
                Class::Unboxed
            } else {
                match value {
                    Value::Integer(_)
                    | Value::Number(_)
                    | Value::Boolean(_)
                    | Value::Char(_)
                    | Value::Tag { .. } => Class::Unboxed,
                    Value::Unit | Value::Constant(_) | Value::Caf(_) => Class::Immortal,
                    Value::Convert { value } => {
                        if !function.variable_type(*value).is_counted() {
                            Class::Unboxed
                        } else {
                            derived(&classes, *value, true)
                        }
                    }
                    Value::Field { object, .. }
                    | Value::Capture { closure: object, .. }
                    | Value::RecordGet { record: object, .. }
                    | Value::ArrayIndex { array: object, .. } => derived(&classes, *object, false),
                    Value::Primitive { .. }
                    | Value::Construct { .. }
                    | Value::Closure { .. }
                    | Value::Record { .. }
                    | Value::RecordUpdate { .. }
                    | Value::Array { .. }
                    | Value::Call { .. }
                    | Value::Foreign { .. }
                    | Value::Apply { .. }
                    | Value::ReferenceNew { .. }
                    | Value::ReferenceRead { .. } => Class::Owned,
                }
            };
            classes[target.index()] = class;
        }
    }
    classes
}

fn derived(classes: &[Class], source: Variable, alias: bool) -> Class {
    match classes[source.index()] {
        Class::Unboxed => Class::Unboxed,
        Class::Immortal if alias => Class::Immortal,
        Class::Immortal | Class::Borrowed => Class::Borrowed,
        Class::Owned | Class::Derived { .. } => Class::Derived { root: source, alias },
    }
}

pub(crate) fn value_uses(program: &Program, value: &Value, uses: &mut Vec<(Variable, Use)>) {
    let consume = |variables: &[Variable], uses: &mut Vec<(Variable, Use)>| {
        uses.extend(variables.iter().map(|&variable| (variable, Use::Consume)));
    };
    match value {
        Value::Integer(_)
        | Value::Number(_)
        | Value::Boolean(_)
        | Value::Char(_)
        | Value::Unit
        | Value::Constant(_)
        | Value::Caf(_) => {}
        Value::Convert { value } => uses.push((*value, Use::Borrow)),
        Value::Primitive { arguments, .. } => {
            uses.extend(arguments.iter().map(|&argument| (argument, Use::Borrow)));
        }
        Value::Foreign { foreign, arguments, .. } => {
            let consumed = &program.foreigns[foreign.index()].consumed;
            for (&argument, consumed) in arguments.iter().zip(consumed.iter().by_vals()) {
                uses.push((argument, if consumed { Use::Consume } else { Use::Borrow }));
            }
        }
        Value::Construct { fields, token, .. } => {
            consume(fields, uses);
            if let Some(token) = token {
                uses.push((*token, Use::Consume));
            }
        }
        Value::Field { object, .. }
        | Value::Capture { closure: object, .. }
        | Value::Tag { object }
        | Value::RecordGet { record: object, .. }
        | Value::ReferenceRead { reference: object } => uses.push((*object, Use::Borrow)),
        Value::ArrayIndex { array, index } => {
            uses.push((*array, Use::Borrow));
            uses.push((*index, Use::Borrow));
        }
        Value::Closure { captures, .. } => consume(captures, uses),
        Value::Record { fields, .. } => consume(fields, uses),
        Value::RecordUpdate { record, values, .. } => {
            uses.push((*record, Use::Consume));
            consume(values, uses);
        }
        Value::Array { elements } => consume(elements, uses),
        Value::Call { function, arguments, .. } => {
            let callee = program.function(*function);
            for (&argument, &borrowed) in arguments.iter().zip(&callee.borrowed) {
                uses.push((argument, if borrowed { Use::Borrow } else { Use::Consume }));
            }
        }
        Value::Apply { closure, arguments, .. } => {
            uses.push((*closure, Use::Consume));
            consume(arguments, uses);
        }
        Value::ReferenceNew { value } => uses.push((*value, Use::Consume)),
    }
}

pub(crate) fn instruction_uses(
    program: &Program,
    instruction: &Instruction,
) -> Vec<(Variable, Use)> {
    let mut uses = Vec::new();
    match instruction {
        Instruction::Let { value, .. } => value_uses(program, value, &mut uses),
        Instruction::ReferenceWrite { reference, value } => {
            uses.push((*reference, Use::Borrow));
            uses.push((*value, Use::Consume));
        }
        Instruction::Dup { variable } | Instruction::Drop { variable } => {
            uses.push((*variable, Use::Borrow));
        }
        Instruction::Unpack { object, token, .. } => {
            uses.push((*object, Use::Borrow));
            if let Some(token) = token {
                uses.push((*token, Use::Borrow));
            }
        }
    }
    uses
}

pub(crate) fn terminator_uses(program: &Program, terminator: &Terminator) -> Vec<(Variable, Use)> {
    let mut uses = Vec::new();
    match terminator {
        Terminator::Return { value } => uses.push((*value, Use::Consume)),
        Terminator::TailCall { function, arguments } => {
            value_uses(
                program,
                &Value::Call {
                    function: *function,
                    arguments: arguments.clone(),
                    cleanup: Cleanup::default(),
                },
                &mut uses,
            );
        }
        Terminator::TailApply { closure, arguments } => {
            uses.push((*closure, Use::Consume));
            uses.extend(arguments.iter().map(|&argument| (argument, Use::Consume)));
        }
        Terminator::Jump { arguments, .. } => {
            uses.extend(arguments.iter().map(|&argument| (argument, Use::Consume)));
        }
        Terminator::Branch { condition, .. } => uses.push((*condition, Use::Borrow)),
        Terminator::Switch { value, .. } => uses.push((*value, Use::Borrow)),
        Terminator::Fail { .. } | Terminator::Pending => {}
    }
    uses
}
