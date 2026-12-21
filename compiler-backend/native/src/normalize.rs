use rustc_hash::FxHashMap;

use crate::ir::{Block, BlockId, Function, Program, Terminator};

pub(crate) fn normalize_program(program: &mut Program) {
    for function in &mut program.functions {
        prune_unreachable(function);
        split_edges(function);
    }
}

fn prune_unreachable(function: &mut Function) {
    let mut order = Vec::new();
    let mut seen = vec![false; function.blocks.len()];
    let mut pending = vec![BlockId(0)];
    seen[0] = true;
    while let Some(block) = pending.pop() {
        order.push(block);
        for successor in function.block(block).terminator.successors() {
            if !seen[successor.0 as usize] {
                seen[successor.0 as usize] = true;
                pending.push(successor);
            }
        }
    }
    order.sort_by_key(|block| block.0);
    let renumber =
        order.iter().enumerate().map(|(position, block)| (*block, BlockId(position as u32)));
    let renumber = renumber.collect::<FxHashMap<_, _>>();
    let mut blocks = std::mem::take(&mut function.blocks).into_iter().map(Some).collect::<Vec<_>>();
    for block in order {
        let mut block = blocks[block.0 as usize].take().unwrap_or_else(|| {
            unreachable!("invariant violated: a reachable block was visited twice")
        });
        rename_targets(&mut block.terminator, &renumber);
        function.blocks.push(block);
    }
}

fn rename_targets(terminator: &mut Terminator, renumber: &FxHashMap<BlockId, BlockId>) {
    let rename = |block: &mut BlockId| *block = renumber[block];
    match terminator {
        Terminator::Jump { target, .. } => rename(target),
        Terminator::Branch { then, otherwise, .. } => {
            rename(then);
            rename(otherwise);
        }
        Terminator::Switch { cases, default, .. } => {
            for (_, block) in cases {
                rename(block);
            }
            rename(default);
        }
        Terminator::Return { .. }
        | Terminator::TailCall { .. }
        | Terminator::TailApply { .. }
        | Terminator::Fail { .. }
        | Terminator::Pending => {}
    }
}

fn split_edges(function: &mut Function) {
    let mut predecessors = vec![0u32; function.blocks.len()];
    for block in &function.blocks {
        for successor in block.terminator.successors() {
            predecessors[successor.0 as usize] += 1;
        }
    }
    let count = function.blocks.len();
    for index in 0..count {
        let terminator =
            std::mem::replace(&mut function.blocks[index].terminator, Terminator::Pending);
        let split = |target: &mut BlockId, function: &mut Function| {
            let block = &function.blocks[target.0 as usize];
            if predecessors[target.0 as usize] <= 1 && block.parameters.is_empty() {
                return;
            }
            let edge = BlockId(function.blocks.len() as u32);
            function.blocks.push(Block {
                parameters: Vec::new(),
                instructions: Vec::new(),
                terminator: Terminator::Jump { target: *target, arguments: Vec::new() },
            });
            *target = edge;
        };
        let terminator = match terminator {
            Terminator::Branch { condition, mut then, mut otherwise } => {
                split(&mut then, function);
                split(&mut otherwise, function);
                Terminator::Branch { condition, then, otherwise }
            }
            Terminator::Switch { value, mut cases, mut default } => {
                for (_, block) in &mut cases {
                    split(block, function);
                }
                split(&mut default, function);
                Terminator::Switch { value, cases, default }
            }
            terminator => terminator,
        };
        function.blocks[index].terminator = terminator;
    }
}
