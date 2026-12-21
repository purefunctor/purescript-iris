use rustc_hash::FxHashSet;

use crate::ir::{FunctionId, FunctionKind, Instruction, Program, Terminator, Value, Variable};
use crate::ownership::{Class, Use, classes, instruction_uses, terminator_uses};

pub(crate) fn infer_borrowing(program: &mut Program) {
    for function in &mut program.functions {
        let borrowed = matches!(function.kind, FunctionKind::Worker);
        function.borrowed = function
            .parameters
            .iter()
            .map(|&parameter| borrowed && function.variable_type(parameter).is_counted())
            .collect();
    }

    loop {
        let mut demands = Vec::new();
        for (index, function) in program.functions.iter().enumerate() {
            if matches!(function.kind, FunctionKind::Worker) {
                let owned = owned_parameters(program, FunctionId(index as u32));
                for position in owned {
                    if function.borrowed[position] {
                        demands.push((FunctionId(index as u32), position));
                    }
                }
            }
            for (callee, position) in tail_call_demands(program, FunctionId(index as u32)) {
                if program.function(callee).borrowed[position] {
                    demands.push((callee, position));
                }
            }
        }
        if demands.is_empty() {
            break;
        }
        for (function, position) in demands {
            program.functions[function.0 as usize].borrowed[position] = false;
        }
    }
}

fn alias_root(classes: &[Class], variable: Variable) -> Variable {
    let mut current = variable;
    while let Class::Derived { root, alias: true } = classes[current.0 as usize] {
        current = root;
    }
    current
}

fn owned_parameters(program: &Program, function_id: FunctionId) -> Vec<usize> {
    let function = program.function(function_id);
    let classes = classes(function);
    let mut demanded = FxHashSet::default();
    let mut field_sizes = FxHashSet::default();
    let mut construct_sizes = FxHashSet::default();
    for block in &function.blocks {
        for instruction in &block.instructions {
            for (variable, mode) in instruction_uses(program, instruction) {
                if mode == Use::Consume {
                    demanded.insert(alias_root(&classes, variable));
                }
            }
            if let Instruction::Let { value, .. } = instruction {
                match value {
                    Value::Field { object, fields, .. } => {
                        field_sizes.insert((alias_root(&classes, *object), *fields));
                    }
                    Value::Construct { fields, .. } => {
                        construct_sizes.insert(fields.len() as u32);
                    }
                    _ => {}
                }
            }
        }
        for (variable, mode) in terminator_uses(program, &block.terminator) {
            if mode == Use::Consume {
                demanded.insert(alias_root(&classes, variable));
            }
        }
    }
    for (object, fields) in field_sizes {
        if construct_sizes.contains(&fields) {
            demanded.insert(object);
        }
    }
    let parameters = function.parameters.iter().enumerate();
    let parameters = parameters.filter(|&(_, parameter)| demanded.contains(parameter));
    parameters.map(|(position, _)| position).collect()
}

fn tail_call_demands(program: &Program, function_id: FunctionId) -> Vec<(FunctionId, usize)> {
    let function = program.function(function_id);
    let classes = classes(function);
    let mut demands = Vec::new();
    for block in &function.blocks {
        let Terminator::TailCall { function: callee, arguments } = &block.terminator else {
            continue;
        };
        let callee_function = program.function(*callee);
        for (position, &argument) in arguments.iter().enumerate() {
            if !callee_function.borrowed[position] {
                continue;
            }
            let owned =
                matches!(classes[argument.0 as usize], Class::Owned | Class::Derived { .. });
            if owned {
                demands.push((*callee, position));
            }
        }
    }
    demands
}
