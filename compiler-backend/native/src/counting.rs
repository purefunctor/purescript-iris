use rustc_hash::{FxHashMap, FxHashSet};

use crate::ir::{
    BlockId, Function, FunctionKind, Instruction, Program, Terminator, Type, Value, Variable,
};
use crate::ownership::{Class, Use, classes, instruction_uses, terminator_uses};

pub(crate) fn insert_counting(program: &mut Program) {
    for index in 0..program.functions.len() {
        let function = &program.functions[index];
        let counted = count_function(program, function);
        program.functions[index] = counted;
    }
}

#[derive(Clone, Default)]
struct State {
    owned: FxHashSet<Variable>,
    roots: FxHashMap<Variable, Variable>,
    layouts: FxHashMap<Variable, u32>,
    tokens: FxHashSet<Variable>,
}

struct Counter<'p> {
    program: &'p Program,
    classes: Vec<Class>,
    live_in: Vec<FxHashSet<Variable>>,
    fields: FxHashMap<Variable, (Variable, u32)>,
    types: Vec<Type>,
    closure: Option<Variable>,
}

fn count_function(program: &Program, function: &Function) -> Function {
    let classes = classes(function);
    let mut live_in = liveness(program, function);
    let closure = match function.kind {
        FunctionKind::Closure { .. } => function.parameters.first().copied(),
        FunctionKind::Worker | FunctionKind::Caf(_) | FunctionKind::Entry => None,
    };
    if let Some(closure) = closure {
        for live in &mut live_in {
            live.insert(closure);
        }
    }
    let mut fields = FxHashMap::default();
    for block in &function.blocks {
        for instruction in &block.instructions {
            if let Instruction::Let { target, value } = instruction
                && let Value::Field { object, index, .. } = value
            {
                fields.insert(*target, (*object, *index));
            }
        }
    }
    let types = function.variables.clone();
    let mut counter = Counter { program, classes, live_in, fields, types, closure };

    let mut predecessors = vec![Vec::new(); function.blocks.len()];
    for (index, block) in function.blocks.iter().enumerate() {
        for successor in block.terminator.successors() {
            predecessors[successor.index()].push(BlockId(index as u32));
        }
    }

    let mut entry_states: Vec<Option<State>> = vec![None; function.blocks.len()];
    let mut initial = State::default();
    for &parameter in &function.parameters {
        if counter.classes[parameter.index()] == Class::Owned {
            initial.owned.insert(parameter);
        }
    }
    entry_states[0] = Some(initial);

    let order = reverse_postorder(function);
    let mut blocks = function.blocks.iter().map(|block| crate::ir::Block {
        parameters: block.parameters.clone(),
        instructions: Vec::new(),
        terminator: Terminator::Pending,
    });
    let mut blocks = blocks.by_ref().collect::<Vec<_>>();
    for block_id in order {
        let index = block_id.index();
        let state = match entry_states[index].take() {
            Some(state) => state,
            None => counter.canonical_state(function, block_id),
        };
        let is_join = predecessors[index].len() > 1
            || predecessors[index].iter().any(|predecessor| {
                matches!(function.block(*predecessor).terminator, Terminator::Jump { .. })
            });
        let canonicalize = is_join && index != 0;
        let state = if canonicalize { counter.canonical_state(function, block_id) } else { state };
        let (instructions, terminator, exit_state) = counter.count_block(function, block_id, state);
        blocks[index].instructions = instructions;
        blocks[index].terminator = terminator;
        if let Terminator::Branch { .. } | Terminator::Switch { .. } = &blocks[index].terminator {
            for successor in blocks[index].terminator.successors() {
                entry_states[successor.index()] = Some(exit_state.clone());
            }
        }
    }

    Function {
        name: function.name.clone(),
        kind: function.kind,
        parameters: function.parameters.clone(),
        borrowed: function.borrowed.clone(),
        result: function.result,
        variables: counter.types,
        blocks,
    }
}

fn reverse_postorder(function: &Function) -> Vec<BlockId> {
    let mut visited = vec![false; function.blocks.len()];
    let mut postorder = Vec::new();
    let mut stack = vec![(BlockId(0), 0usize)];
    visited[0] = true;
    while let Some((block, next)) = stack.last_mut() {
        let successors = function.block(*block).terminator.successors();
        if let Some(&successor) = successors.get(*next) {
            *next += 1;
            if !visited[successor.index()] {
                visited[successor.index()] = true;
                stack.push((successor, 0));
            }
        } else {
            postorder.push(*block);
            stack.pop();
        }
    }
    postorder.reverse();
    postorder
}

fn liveness(program: &Program, function: &Function) -> Vec<FxHashSet<Variable>> {
    let mut live_in = vec![FxHashSet::default(); function.blocks.len()];
    loop {
        let mut changed = false;
        for index in (0..function.blocks.len()).rev() {
            let block = &function.blocks[index];
            let mut live = live_out(function, &live_in, BlockId(index as u32));
            for (variable, _) in terminator_uses(program, &block.terminator) {
                live.insert(variable);
            }
            for instruction in block.instructions.iter().rev() {
                if let Instruction::Let { target, .. } = instruction {
                    live.remove(target);
                }
                for (variable, _) in instruction_uses(program, instruction) {
                    live.insert(variable);
                }
            }
            for parameter in &block.parameters {
                live.remove(parameter);
            }
            if live != live_in[index] {
                live_in[index] = live;
                changed = true;
            }
        }
        if !changed {
            return live_in;
        }
    }
}

fn live_out(
    function: &Function,
    live_in: &[FxHashSet<Variable>],
    block: BlockId,
) -> FxHashSet<Variable> {
    let mut live = FxHashSet::default();
    for successor in function.block(block).terminator.successors() {
        live.extend(live_in[successor.index()].iter().copied());
    }
    live
}

impl Counter<'_> {
    fn counted(&self, variable: Variable) -> bool {
        !matches!(self.classes[variable.index()], Class::Unboxed | Class::Immortal)
    }

    fn canonical_state(&self, function: &Function, block: BlockId) -> State {
        let live = &self.live_in[block.index()];
        let mut state = State::default();
        for &parameter in &function.block(block).parameters {
            if self.classes[parameter.index()] == Class::Owned {
                state.owned.insert(parameter);
            }
        }
        for &variable in live {
            match self.classes[variable.index()] {
                Class::Owned => {
                    state.owned.insert(variable);
                }
                Class::Derived { .. } if !self.has_live_ancestor(variable, live) => {
                    state.owned.insert(variable);
                }
                _ => {}
            }
        }
        state
    }

    fn has_live_ancestor(&self, variable: Variable, live: &FxHashSet<Variable>) -> bool {
        let mut current = variable;
        while let Class::Derived { root, .. } = self.classes[current.index()] {
            if live.contains(&root) {
                return true;
            }
            current = root;
        }
        false
    }

    fn has_dependent_between(
        &self,
        dependent: Variable,
        owner: Variable,
        dependents: &FxHashSet<Variable>,
    ) -> bool {
        let mut current = dependent;
        while let Class::Derived { root, .. } = self.classes[current.index()] {
            if root == owner {
                return false;
            }
            if dependents.contains(&root) {
                return true;
            }
            current = root;
        }
        false
    }

    fn root(&self, state: &State, variable: Variable) -> Option<Variable> {
        if state.owned.contains(&variable) {
            return None;
        }
        let Class::Derived { root, .. } = self.classes[variable.index()] else {
            return None;
        };
        let mut current = root;
        loop {
            if state.owned.contains(&current) {
                return Some(current);
            }
            if let Some(&heir) = state.roots.get(&current) {
                if !state.owned.contains(&heir) {
                    return Some(heir);
                }
                current = heir;
                continue;
            }
            match self.classes[current.index()] {
                Class::Derived { root, .. } => current = root,
                _ => return Some(current),
            }
        }
    }

    fn is_alias_of(&self, state: &State, variable: Variable, owner: Variable) -> bool {
        let mut current = variable;
        loop {
            if current == owner {
                return true;
            }
            if let Some(&heir) = state.roots.get(&current)
                && heir == owner
            {
                return true;
            }
            match self.classes[current.index()] {
                Class::Derived { root, alias: true } => current = root,
                _ => return false,
            }
        }
    }

    fn new_variable(&mut self, variable_type: Type) -> Variable {
        let variable = Variable(self.types.len() as u32);
        self.types.push(variable_type);
        self.classes.push(Class::Unboxed);
        variable
    }

    fn death(
        &mut self,
        state: &mut State,
        variable: Variable,
        live: &FxHashSet<Variable>,
        upcoming: &mut [Instruction],
        output: &mut Vec<Instruction>,
    ) {
        let dependents = live.iter().copied().filter(|&candidate| {
            !state.owned.contains(&candidate) && self.root(state, candidate) == Some(variable)
        });
        let dependents = dependents.collect::<FxHashSet<_>>();
        let outermost = dependents
            .iter()
            .copied()
            .filter(|&dependent| !self.has_dependent_between(dependent, variable, &dependents));
        let mut dependents = outermost.collect::<Vec<_>>();
        dependents.sort();
        state.owned.remove(&variable);

        let aliases = dependents
            .iter()
            .copied()
            .filter(|&dependent| self.is_alias_of(state, dependent, variable));
        let aliases = aliases.collect::<Vec<_>>();
        if let Some((&heir, others)) = aliases.split_first() {
            state.owned.insert(heir);
            state.roots.insert(variable, heir);
            for &alias in others {
                output.push(Instruction::Dup { variable: alias });
                state.owned.insert(alias);
            }
            return;
        }

        let mut taken = Vec::new();
        for dependent in dependents {
            let field = self.fields.get(&dependent).copied();
            let direct = field.filter(|&(object, _)| self.is_alias_of(state, object, variable));
            match direct {
                Some((_, index)) if !taken.iter().any(|&(taken_index, _)| taken_index == index) => {
                    taken.push((index, dependent));
                }
                _ => output.push(Instruction::Dup { variable: dependent }),
            }
            state.owned.insert(dependent);
        }

        let Some(&layout) = state.layouts.get(&variable) else {
            for &(_, field) in &taken {
                output.push(Instruction::Dup { variable: field });
            }
            output.push(Instruction::Drop { variable });
            return;
        };

        let reuse = upcoming.iter().position(|instruction| {
            matches!(
                instruction,
                Instruction::Let { value: Value::Construct { fields, token: None, .. }, .. }
                    if fields.len() as u32 == layout
            )
        });
        let token = reuse.map(|position| {
            let token = self.new_variable(Type::Heap);
            if let Instruction::Let { value, .. } = &mut upcoming[position]
                && let Value::Construct { token: slot, .. } = value
            {
                *slot = Some(token);
            }
            state.tokens.insert(token);
            token
        });
        if taken.is_empty() && token.is_none() {
            output.push(Instruction::Drop { variable });
            return;
        }
        let mut taken = taken.into_iter().map(|(index, _)| index).collect::<Vec<_>>();
        taken.sort();
        output.push(Instruction::Unpack { object: variable, fields: layout, taken, token });
    }

    fn count_block(
        &mut self,
        function: &Function,
        block_id: BlockId,
        mut state: State,
    ) -> (Vec<Instruction>, Terminator, State) {
        let block = function.block(block_id);
        let live_out = live_out(function, &self.live_in, block_id);
        let terminator_uses = terminator_uses(self.program, &block.terminator);
        let mut live_before_terminator = live_out.clone();
        for (variable, _) in &terminator_uses {
            live_before_terminator.insert(*variable);
        }
        if let Some(closure) = self.closure {
            live_before_terminator.insert(closure);
        }
        let mut live_after = vec![FxHashSet::default(); block.instructions.len()];
        let mut live = live_before_terminator.clone();
        for (index, instruction) in block.instructions.iter().enumerate().rev() {
            live_after[index] = live.clone();
            if let Instruction::Let { target, .. } = instruction {
                live.remove(target);
            }
            for (variable, _) in instruction_uses(self.program, instruction) {
                live.insert(variable);
            }
        }
        let live_at_entry = live;

        let mut instructions = block.instructions.clone();
        let mut output = Vec::new();

        let owned = state.owned.iter().copied();
        let entry_dead = owned.filter(|variable| !live_at_entry.contains(variable));
        let mut entry_dead = entry_dead.collect::<Vec<_>>();
        entry_dead.sort();
        for variable in entry_dead {
            self.death(&mut state, variable, &live_at_entry, &mut instructions, &mut output);
        }

        for index in 0..instructions.len() {
            let mut instruction = instructions[index].clone();
            let after = &live_after[index];
            let uses = instruction_uses(self.program, &instruction);
            self.consume(&mut state, &uses, after, &mut output);
            if let Instruction::Let { value, .. } = &mut instruction
                && let Some(cleanup) = value.cleanup_mut()
            {
                cleanup.owned.extend(state.owned.iter().copied());
                cleanup.owned.sort();
                cleanup.tokens.extend(state.tokens.iter().copied());
                cleanup.tokens.sort();
            }
            if let Instruction::Let { target, value } = &instruction {
                if let Value::Field { object, fields, .. } = value {
                    state.layouts.insert(*object, *fields);
                    if let Some(root) = self.root(&state, *object)
                        && self.is_alias_of(&state, *object, root)
                    {
                        state.layouts.insert(root, *fields);
                    }
                }
                if let Value::Construct { token: Some(token), .. } = value {
                    state.tokens.remove(token);
                }
                if self.classes[target.index()] == Class::Owned {
                    state.owned.insert(*target);
                }
            }
            output.push(instruction);
            let dead = state.owned.iter().copied().filter(|variable| !after.contains(variable));
            let mut dead = dead.collect::<Vec<_>>();
            dead.sort();
            let (_, upcoming) = instructions.split_at_mut(index + 1);
            for variable in dead {
                self.death(&mut state, variable, after, upcoming, &mut output);
            }
        }

        let terminator = block.terminator.clone();
        let terminator = match terminator {
            Terminator::Branch { .. } | Terminator::Switch { .. } => terminator,
            Terminator::Fail { .. } | Terminator::Pending => terminator,
            Terminator::Return { .. } | Terminator::TailApply { .. } => {
                self.consume(&mut state, &terminator_uses, &FxHashSet::default(), &mut output);
                let mut dead = state.owned.iter().copied().collect::<Vec<_>>();
                dead.sort();
                for variable in dead {
                    self.death(&mut state, variable, &FxHashSet::default(), &mut [], &mut output);
                }
                terminator
            }
            Terminator::Jump { target, arguments } => {
                let mut needed = self.live_in[target.index()].clone();
                self.consume(&mut state, &terminator_uses, &needed, &mut output);
                let owned = state.owned.iter().copied();
                let dead = owned.filter(|variable| !needed.contains(variable));
                let mut dead = dead.collect::<Vec<_>>();
                dead.sort();
                for variable in dead {
                    self.death(&mut state, variable, &needed, &mut [], &mut output);
                }
                let canonical = self.canonical_state(function, target);
                needed.retain(|variable| {
                    canonical.owned.contains(variable) && !state.owned.contains(variable)
                });
                let mut needed = needed.into_iter().collect::<Vec<_>>();
                needed.sort();
                for variable in needed {
                    output.push(Instruction::Dup { variable });
                }
                Terminator::Jump { target, arguments }
            }
            Terminator::TailCall { function: callee, arguments } => {
                self.tail_call(&mut state, callee, arguments, &terminator_uses, &mut output)
            }
        };
        (output, terminator, state)
    }

    fn tail_call(
        &mut self,
        state: &mut State,
        callee: crate::ir::FunctionId,
        arguments: Vec<Variable>,
        uses: &[(Variable, Use)],
        output: &mut Vec<Instruction>,
    ) -> Terminator {
        let borrowed_uses = uses.iter().filter(|(_, mode)| *mode == Use::Borrow);
        let mut keep = FxHashSet::default();
        for &(variable, _) in borrowed_uses {
            keep.insert(variable);
            if let Some(root) = self.root(state, variable) {
                keep.insert(root);
            }
        }
        self.consume(state, uses, &keep, output);
        let mut after = Vec::new();
        let mut dead = state.owned.iter().copied().collect::<Vec<_>>();
        dead.sort();
        for variable in dead {
            if keep.contains(&variable) {
                after.push(variable);
            } else {
                self.death(state, variable, &keep, &mut [], output);
            }
        }
        if !after.is_empty() {
            unreachable!("invariant violated: a tail call must release a value after it returns");
        }
        Terminator::TailCall { function: callee, arguments }
    }

    fn consume(
        &mut self,
        state: &mut State,
        uses: &[(Variable, Use)],
        after: &FxHashSet<Variable>,
        output: &mut Vec<Instruction>,
    ) {
        for (position, &(variable, mode)) in uses.iter().enumerate() {
            if mode != Use::Consume || !self.counted(variable) {
                continue;
            }
            let used_later = uses[position + 1..].iter().any(|&(other, _)| other == variable);
            let borrowed_here = uses.iter().any(|&(other, other_mode)| {
                other_mode == Use::Borrow
                    && (other == variable || self.root(state, other) == Some(variable))
            });
            let movable = state.owned.contains(&variable)
                && !after.contains(&variable)
                && !used_later
                && !borrowed_here
                && !self.has_live_dependents(state, variable, after);
            if movable {
                state.owned.remove(&variable);
            } else {
                output.push(Instruction::Dup { variable });
            }
        }
    }

    fn has_live_dependents(
        &self,
        state: &State,
        variable: Variable,
        after: &FxHashSet<Variable>,
    ) -> bool {
        after.iter().any(|&candidate| {
            !state.owned.contains(&candidate) && self.root(state, candidate) == Some(variable)
        })
    }
}
