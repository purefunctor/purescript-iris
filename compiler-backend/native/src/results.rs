use crate::ir::{FunctionKind, Instruction, Program, Terminator, Type, Value, Variable};

pub(crate) fn specialize(program: &mut Program) {
    let count = program.functions.len();
    let mut neighbours = vec![Vec::new(); count];
    for (index, function) in program.functions.iter().enumerate() {
        for block in &function.blocks {
            if let Terminator::TailCall { function: callee, .. } = block.terminator {
                neighbours[index].push(callee.index());
                neighbours[callee.index()].push(index);
            }
        }
    }

    let mut results = vec![Type::Uniform; count];
    let mut visited = vec![false; count];
    let mut group = Vec::new();
    for start in 0..count {
        if visited[start] {
            continue;
        }
        group.clear();
        group.push(start);
        visited[start] = true;
        let mut position = 0;
        while position < group.len() {
            for &next in &neighbours[group[position]] {
                if !visited[next] {
                    group.push(next);
                    visited[next] = true;
                }
            }
            position += 1;
        }
        if let Some(result) = scalar_result(program, &group) {
            for &index in &group {
                results[index] = result;
            }
        }
    }

    let mut rewritten = Vec::new();
    for (function, &result) in program.functions.iter_mut().zip(&results) {
        function.result = result;
        for block in &mut function.blocks {
            if result != Type::Uniform && matches!(block.terminator, Terminator::Return { .. }) {
                let last = block.instructions.pop();
                let Some(Instruction::Let { value: Value::Convert { value }, .. }) = last else {
                    unreachable!("invariant violated: a scalar return has no conversion")
                };
                block.terminator = Terminator::Return { value };
            }
            for mut instruction in block.instructions.drain(..) {
                if let Instruction::Let { target, value } = &mut instruction
                    && let Value::Call { function: callee, .. } = value
                    && results[callee.index()] != Type::Uniform
                {
                    let value = Variable(function.variables.len() as u32);
                    function.variables.push(results[callee.index()]);
                    let target = std::mem::replace(target, value);
                    rewritten.push(instruction);
                    rewritten.push(Instruction::Let { target, value: Value::Convert { value } });
                } else {
                    rewritten.push(instruction);
                }
            }
            std::mem::swap(&mut block.instructions, &mut rewritten);
        }
    }
}

fn scalar_result(program: &Program, group: &[usize]) -> Option<Type> {
    let mut result = None;
    for &index in group {
        let function = &program.functions[index];
        if function.kind != FunctionKind::Worker {
            return None;
        }
        for block in &function.blocks {
            let returned = match block.terminator {
                Terminator::Return { value } => value,
                Terminator::TailApply { .. } => return None,
                _ => continue,
            };
            let last = block.instructions.last()?;
            let Instruction::Let { target, value: Value::Convert { value } } = last else {
                return None;
            };
            let scalar = function.variable_type(*value);
            if *target != returned
                || scalar.is_counted()
                || result.is_some_and(|other| other != scalar)
            {
                return None;
            }
            result = Some(scalar);
        }
    }
    result
}
