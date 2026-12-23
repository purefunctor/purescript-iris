use std::fmt;

use bitvec::vec::BitVec;
use smol_str::SmolStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    Int,
    Number,
    Boolean,
    Char,
    Heap,
    Uniform,
}

impl Type {
    pub fn is_counted(self) -> bool {
        matches!(self, Type::Heap | Type::Uniform)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Variable(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FunctionId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConstantId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CafId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ForeignId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LabelId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShapeId(pub u32);

macro_rules! index_type {
    ($($name:ident),*) => {
        $(
            impl $name {
                pub fn index(self) -> usize {
                    let $name(index) = self;
                    index as usize
                }
            }
        )*
    };
}

index_type!(Variable, BlockId, FunctionId, ConstantId, CafId, ForeignId, LabelId, ShapeId);

#[derive(Debug, Default)]
pub struct Program {
    pub functions: Vec<Function>,
    pub constants: Vec<Constant>,
    pub cafs: Vec<Caf>,
    pub foreigns: Vec<Foreign>,
    pub labels: Vec<SmolStr>,
    pub shapes: Vec<Vec<LabelId>>,
    pub entry: Option<FunctionId>,
    pub initialization: Vec<CafId>,
}

impl Program {
    pub fn function(&self, function: FunctionId) -> &Function {
        &self.functions[function.index()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionKind {
    Worker,
    Closure { arity: u32 },
    Caf(CafId),
    Entry,
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub kind: FunctionKind,
    pub parameters: Vec<Variable>,
    pub borrowed: Vec<bool>,
    pub result: Type,
    pub variables: Vec<Type>,
    pub blocks: Vec<Block>,
}

impl Function {
    pub fn new(name: String, kind: FunctionKind) -> Function {
        Function {
            name,
            kind,
            parameters: Vec::new(),
            borrowed: Vec::new(),
            result: Type::Uniform,
            variables: Vec::new(),
            blocks: Vec::new(),
        }
    }

    pub fn variable_type(&self, variable: Variable) -> Type {
        self.variables[variable.index()]
    }

    pub fn block(&self, block: BlockId) -> &Block {
        &self.blocks[block.index()]
    }
}

#[derive(Debug)]
pub struct Block {
    pub parameters: Vec<Variable>,
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
}

#[derive(Debug, Clone)]
pub enum Instruction {
    Let { target: Variable, value: Value },
    ReferenceWrite { reference: Variable, value: Variable },
    Dup { variable: Variable },
    Drop { variable: Variable },
    Unpack { object: Variable, fields: u32, taken: Vec<u32>, token: Option<Variable> },
}

#[derive(Debug, Clone)]
pub enum Value {
    Integer(i32),
    Number(u64),
    Boolean(bool),
    Char(u32),
    Unit,
    Constant(ConstantId),
    Caf(CafId),
    Convert { value: Variable },
    Primitive { operator: Primitive, arguments: Vec<Variable> },
    Construct { tag: u32, fields: Vec<Variable>, token: Option<Variable> },
    Field { object: Variable, index: u32, fields: u32 },
    Capture { closure: Variable, index: u32 },
    Tag { object: Variable },
    Closure { function: FunctionId, arity: u32, captures: Vec<Variable> },
    Record { shape: ShapeId, fields: Vec<Variable> },
    RecordGet { record: Variable, label: LabelId },
    RecordUpdate { record: Variable, labels: Vec<LabelId>, values: Vec<Variable> },
    Array { elements: Vec<Variable> },
    ArrayIndex { array: Variable, index: Variable },
    Call { function: FunctionId, arguments: Vec<Variable>, cleanup: Cleanup },
    Foreign { foreign: ForeignId, arguments: Vec<Variable>, cleanup: Cleanup },
    Apply { closure: Variable, arguments: Vec<Variable>, cleanup: Cleanup },
    ReferenceNew { value: Variable },
    ReferenceRead { reference: Variable },
}

impl Value {
    pub fn cleanup(&self) -> Option<&Cleanup> {
        match self {
            Value::Call { cleanup, .. }
            | Value::Foreign { cleanup, .. }
            | Value::Apply { cleanup, .. } => Some(cleanup),
            _ => None,
        }
    }

    pub fn cleanup_mut(&mut self) -> Option<&mut Cleanup> {
        match self {
            Value::Call { cleanup, .. }
            | Value::Foreign { cleanup, .. }
            | Value::Apply { cleanup, .. } => Some(cleanup),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Cleanup {
    pub owned: Vec<Variable>,
    pub tokens: Vec<Variable>,
}

impl Cleanup {
    pub fn is_empty(&self) -> bool {
        self.owned.is_empty() && self.tokens.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Primitive {
    IntegerAdd,
    IntegerSubtract,
    IntegerMultiply,
    IntegerDivide,
    IntegerModulo,
    IntegerAnd,
    IntegerOr,
    IntegerXor,
    IntegerShiftLeft,
    IntegerShiftRight,
    IntegerZeroFillShiftRight,
    IntegerNegate,
    IntegerComplement,
    NumberAdd,
    NumberSubtract,
    NumberMultiply,
    NumberDivide,
    NumberNegate,
    BooleanNot,
    Compare { operand: Operand, comparison: Comparison },
    StringAppend,
    StringEqual,
    ArrayLength,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operand {
    Integer,
    Number,
    Boolean,
    Char,
    String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Comparison {
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
}

#[derive(Debug, Clone)]
pub enum Terminator {
    Return { value: Variable },
    TailCall { function: FunctionId, arguments: Vec<Variable> },
    TailApply { closure: Variable, arguments: Vec<Variable> },
    Jump { target: BlockId, arguments: Vec<Variable> },
    Branch { condition: Variable, then: BlockId, otherwise: BlockId },
    Switch { value: Variable, cases: Vec<(u32, BlockId)>, default: BlockId },
    Fail { message: SmolStr },
    Pending,
}

impl Terminator {
    pub fn successors(&self) -> Vec<BlockId> {
        match self {
            Terminator::Jump { target, .. } => vec![*target],
            Terminator::Branch { then, otherwise, .. } => vec![*then, *otherwise],
            Terminator::Switch { cases, default, .. } => {
                let mut successors = cases.iter().map(|&(_, block)| block).collect::<Vec<_>>();
                successors.push(*default);
                successors
            }
            Terminator::Return { .. }
            | Terminator::TailCall { .. }
            | Terminator::TailApply { .. }
            | Terminator::Fail { .. }
            | Terminator::Pending => Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    String(Vec<u16>),
    Data { tag: u32, fields: Vec<Word> },
    Closure { function: FunctionId, arity: u32 },
    Record { shape: ShapeId, fields: Vec<Word> },
    Array { elements: Vec<Word> },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Word {
    Integer(i32),
    Number(u64),
    Boolean(bool),
    Char(u32),
    Unit,
    Constant(ConstantId),
}

#[derive(Debug)]
pub struct Caf {
    pub name: String,
    pub initializer: FunctionId,
}

#[derive(Debug)]
pub struct Foreign {
    pub module: SmolStr,
    pub symbol: String,
    pub parameters: Vec<Type>,
    pub consumed: BitVec,
    pub result: Type,
}

impl fmt::Display for Variable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "v{}", self.index())
    }
}

impl fmt::Display for BlockId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "b{}", self.index())
    }
}
