use std::rc::Rc;

use functional::tree::{ExpressionId, LocalId};

use crate::ir::{LabelId, Operand, Primitive, Type, Variable};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Code {
    pub(crate) module: u32,
    pub(crate) expression: ExpressionId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GlobalIndex(pub(crate) u32);

impl GlobalIndex {
    pub(crate) fn index(self) -> usize {
        let GlobalIndex(index) = self;
        index as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Intrinsic {
    Identity,
    PureEffect,
    BindEffect,
    MapEffect,
    RunEffect,
    Const,
    Primitive { operator: Primitive, operand: Type, result: Type },
    Ordering(Operand),
}

impl Intrinsic {
    pub(crate) fn arity(self) -> usize {
        match self {
            Intrinsic::Identity | Intrinsic::PureEffect | Intrinsic::RunEffect => 1,
            Intrinsic::BindEffect
            | Intrinsic::MapEffect
            | Intrinsic::Const
            | Intrinsic::Primitive { .. } => 2,
            Intrinsic::Ordering(_) => 5,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Value {
    Dynamic(Variable, Type),
    Static(Rc<Static>),
}

impl Value {
    pub(crate) fn from_static(value: Static) -> Value {
        Value::Static(Rc::new(value))
    }
}

#[derive(Debug)]
pub(crate) enum Static {
    Integer(i32),
    Number(u64),
    Boolean(bool),
    Char(u32),
    String(Rc<[u16]>),
    Unit,
    Function { code: Code, bound: Vec<Value>, environment: Environment, inline: bool },
    Foreign { global: GlobalIndex, bound: Vec<Value> },
    Constructor { global: GlobalIndex, bound: Vec<Value> },
    Intrinsic { intrinsic: Intrinsic, bound: Vec<Value> },
    Record { fields: Vec<(LabelId, Value)> },
    Thunk { code: Code, environment: Environment, inline: bool },
    ForeignEffect { global: GlobalIndex, arguments: Vec<Value> },
    PureEffect { value: Value },
    BindEffect { action: Value, continuation: Value },
    MapEffect { function: Value, action: Value },
    Caf(GlobalIndex),
}

pub(crate) type Environment = Rc<EnvironmentNode>;

#[derive(Debug)]
pub(crate) enum EnvironmentNode {
    Empty,
    Bind { local: LocalId, value: Value, parent: Environment },
    Group { group: Code, members: Rc<[(LocalId, ExpressionId)]>, parent: Environment },
}

pub(crate) fn empty_environment() -> Environment {
    Rc::new(EnvironmentNode::Empty)
}

pub(crate) fn bind(environment: &Environment, local: LocalId, value: Value) -> Environment {
    Rc::new(EnvironmentNode::Bind { local, value, parent: Rc::clone(environment) })
}

pub(crate) fn lookup(environment: &Environment, local: LocalId) -> Option<Value> {
    let mut current = environment;
    loop {
        match &**current {
            EnvironmentNode::Empty => {
                return None;
            }
            EnvironmentNode::Bind { local: bound, value, parent } => {
                if *bound == local {
                    return Some(value.clone());
                }
                current = parent;
            }
            EnvironmentNode::Group { group, members, parent } => {
                if let Some(&(_, expression)) = members.iter().find(|&&(member, _)| member == local)
                {
                    let code = Code { module: group.module, expression };
                    let function = Static::Function {
                        code,
                        bound: Vec::new(),
                        environment: Rc::clone(current),
                        inline: false,
                    };
                    return Some(Value::from_static(function));
                }
                current = parent;
            }
        }
    }
}

pub(crate) fn lookup_group(
    environment: &Environment,
    local: LocalId,
) -> Option<(Code, u32, Environment)> {
    let mut current = environment;
    loop {
        match &**current {
            EnvironmentNode::Empty => {
                return None;
            }
            EnvironmentNode::Bind { local: bound, parent, .. } => {
                if *bound == local {
                    return None;
                }
                current = parent;
            }
            EnvironmentNode::Group { group, members, parent } => {
                if let Some(position) = members.iter().position(|&(member, _)| member == local) {
                    return Some((*group, position as u32, Rc::clone(parent)));
                }
                current = parent;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Dynamic(Type),
    Unit,
    Function { code: Code, bound: Vec<Key>, environment: Vec<Key>, inline: bool },
    Group { group: Code, member: u32, environment: Vec<Key> },
    Foreign { global: GlobalIndex, bound: Vec<Key> },
    Constructor { global: GlobalIndex, bound: Vec<Key> },
    Intrinsic { intrinsic: Intrinsic, bound: Vec<Key> },
    Record { fields: Vec<(LabelId, Key)> },
    Thunk { code: Code, environment: Vec<Key>, inline: bool },
    ForeignEffect { global: GlobalIndex, arguments: Vec<Key> },
    PureEffect { value: Box<Key> },
    BindEffect { action: Box<Key>, continuation: Box<Key> },
    MapEffect { function: Box<Key>, action: Box<Key> },
    Caf(GlobalIndex),
    Integer(i32),
    Number(u64),
    Boolean(bool),
    Char(u32),
    String(Rc<[u16]>),
}

impl Key {
    pub(crate) fn is_closed(&self) -> bool {
        match self {
            Key::Dynamic(_) => false,
            Key::Unit
            | Key::Caf(_)
            | Key::Integer(_)
            | Key::Number(_)
            | Key::Boolean(_)
            | Key::Char(_)
            | Key::String(_) => true,
            Key::Function { bound, environment, .. } => {
                bound.iter().chain(environment).all(Key::is_closed)
            }
            Key::Group { environment, .. } | Key::Thunk { environment, .. } => {
                environment.iter().all(Key::is_closed)
            }
            Key::Foreign { bound, .. }
            | Key::Constructor { bound, .. }
            | Key::Intrinsic { bound, .. }
            | Key::ForeignEffect { arguments: bound, .. } => bound.iter().all(Key::is_closed),
            Key::Record { fields } => fields.iter().all(|(_, key)| key.is_closed()),
            Key::PureEffect { value } => value.is_closed(),
            Key::BindEffect { action, continuation } => {
                action.is_closed() && continuation.is_closed()
            }
            Key::MapEffect { function, action } => function.is_closed() && action.is_closed(),
        }
    }
}
