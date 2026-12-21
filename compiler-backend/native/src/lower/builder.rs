use crate::ir::{Block, BlockId, Function, Instruction, Terminator, Type, Value, Variable};

pub(crate) struct Builder {
    pub(crate) function: Function,
    pub(crate) current: BlockId,
}

impl Builder {
    pub(crate) fn new(mut function: Function) -> Builder {
        function.blocks.push(Block {
            parameters: Vec::new(),
            instructions: Vec::new(),
            terminator: Terminator::Pending,
        });
        Builder { function, current: BlockId(0) }
    }

    pub(crate) fn variable(&mut self, variable_type: Type) -> Variable {
        let variable = Variable(self.function.variables.len() as u32);
        self.function.variables.push(variable_type);
        variable
    }

    pub(crate) fn parameter(&mut self, variable_type: Type) -> Variable {
        let variable = self.variable(variable_type);
        self.function.parameters.push(variable);
        variable
    }

    pub(crate) fn variable_type(&self, variable: Variable) -> Type {
        self.function.variable_type(variable)
    }

    pub(crate) fn emit(&mut self, value: Value, variable_type: Type) -> Variable {
        let target = self.variable(variable_type);
        self.instruction(Instruction::Let { target, value });
        target
    }

    pub(crate) fn instruction(&mut self, instruction: Instruction) {
        let block = &mut self.function.blocks[self.current.0 as usize];
        debug_assert!(matches!(block.terminator, Terminator::Pending));
        block.instructions.push(instruction);
    }

    pub(crate) fn block(&mut self, parameters: &[Type]) -> (BlockId, Vec<Variable>) {
        let parameters = parameters.iter().map(|&parameter| self.variable(parameter));
        let parameters = parameters.collect::<Vec<_>>();
        let block = BlockId(self.function.blocks.len() as u32);
        self.function.blocks.push(Block {
            parameters: parameters.clone(),
            instructions: Vec::new(),
            terminator: Terminator::Pending,
        });
        (block, parameters)
    }

    pub(crate) fn empty_block(&mut self) -> BlockId {
        let (block, _) = self.block(&[]);
        block
    }

    pub(crate) fn terminate(&mut self, terminator: Terminator) {
        let block = &mut self.function.blocks[self.current.0 as usize];
        debug_assert!(matches!(block.terminator, Terminator::Pending));
        block.terminator = terminator;
    }

    pub(crate) fn switch_to(&mut self, block: BlockId) {
        self.current = block;
    }

    pub(crate) fn convert(&mut self, variable: Variable, target: Type) -> Variable {
        let source = self.variable_type(variable);
        if source == target {
            return variable;
        }
        let unboxed = |variable_type: Type| !variable_type.is_counted();
        if unboxed(source) && unboxed(target) {
            let uniform = self.emit(Value::Convert { value: variable }, Type::Uniform);
            return self.emit(Value::Convert { value: uniform }, target);
        }
        if source == Type::Heap && unboxed(target) || unboxed(source) && target == Type::Heap {
            let uniform = self.emit(Value::Convert { value: variable }, Type::Uniform);
            return self.emit(Value::Convert { value: uniform }, target);
        }
        self.emit(Value::Convert { value: variable }, target)
    }

    pub(crate) fn finish(self) -> Function {
        self.function
    }
}
