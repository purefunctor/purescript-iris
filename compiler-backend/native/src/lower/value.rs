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
    Record { fields: Vec<(LabelId, Value)>, origin: Option<Origin> },
    Thunk { code: Code, environment: Environment, inline: bool },
    ForeignEffect { global: GlobalIndex, arguments: Vec<Value> },
    PureEffect { value: Value },
    BindEffect { action: Value, continuation: Value },
    MapEffect { function: Value, action: Value },
    Caf(GlobalIndex),
    Cell(Variable),
    Suspension { code: Code, environment: Environment },
}

pub(crate) type Environment = Rc<EnvironmentNode>;
pub(crate) type Members = Rc<[(LocalId, ExpressionId)]>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Group {
    pub(crate) code: Code,
    pub(crate) members: Members,
    pub(crate) computed: Rc<[(ExpressionId, Type)]>,
}

#[derive(Debug, Clone)]
pub(crate) struct GroupScope {
    pub(crate) group: Group,
    pub(crate) parent: Environment,
    pub(crate) computed: Rc<[Variable]>,
}

impl GroupScope {
    pub(crate) fn is_same(&self, other: &GroupScope) -> bool {
        self.group == other.group
            && Rc::ptr_eq(&self.parent, &other.parent)
            && self.computed == other.computed
    }

    pub(crate) fn computed_value(&self, expression: ExpressionId) -> Option<Value> {
        let mut computed = self.group.computed.iter().zip(self.computed.iter());
        computed.find_map(|(&(field, field_type), &variable)| {
            (field == expression).then_some(Value::Dynamic(variable, field_type))
        })
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Origin {
    pub(crate) group: Environment,
    pub(crate) expression: ExpressionId,
}

#[derive(Debug)]
pub(crate) enum EnvironmentNode {
    Empty,
    Bind { local: LocalId, value: Value, parent: Environment },
    Group(GroupScope),
    Member { local: LocalId, group: Environment, parent: Environment },
}

pub(crate) enum Binding {
    Value(Value),
    Member { code: Code, environment: Environment },
}

pub(crate) fn empty_environment() -> Environment {
    Rc::new(EnvironmentNode::Empty)
}

pub(crate) fn bind(environment: &Environment, local: LocalId, value: Value) -> Environment {
    Rc::new(EnvironmentNode::Bind { local, value, parent: Rc::clone(environment) })
}

pub(crate) fn lookup(environment: &Environment, local: LocalId) -> Option<Binding> {
    let mut current = environment;
    loop {
        match &**current {
            EnvironmentNode::Empty => {
                return None;
            }
            EnvironmentNode::Bind { local: bound, value, parent } => {
                if *bound == local {
                    return Some(Binding::Value(value.clone()));
                }
                current = parent;
            }
            EnvironmentNode::Group(GroupScope { group, parent, .. }) => {
                let mut members = group.members.iter();
                if let Some(&(_, expression)) = members.find(|&&(member, _)| member == local) {
                    let code = Code { module: group.code.module, expression };
                    return Some(Binding::Member { code, environment: Rc::clone(current) });
                }
                current = parent;
            }
            EnvironmentNode::Member { local: member, group, parent } => {
                current = if *member == local { group } else { parent };
            }
        }
    }
}

pub(crate) fn lookup_group(
    environment: &Environment,
    local: LocalId,
) -> Option<(&Environment, &GroupScope)> {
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
            EnvironmentNode::Group(scope) => {
                let mut members = scope.group.members.iter();
                if members.any(|&(member, _)| member == local) {
                    return Some((current, scope));
                }
                current = &scope.parent;
            }
            EnvironmentNode::Member { local: member, group, parent } => {
                current = if *member == local { group } else { parent };
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Dynamic(Type),
    Unit,
    Function { code: Code, bound: Vec<Key>, environment: Vec<Key>, inline: bool },
    Group { group: Group, environment: Vec<Key>, built: Vec<ExpressionId> },
    Sibling { group: u32 },
    Foreign { global: GlobalIndex, bound: Vec<Key> },
    Constructor { global: GlobalIndex, bound: Vec<Key> },
    Intrinsic { intrinsic: Intrinsic, bound: Vec<Key> },
    Record { fields: Vec<(LabelId, Key)>, origin: Option<(u32, ExpressionId)> },
    Thunk { code: Code, environment: Vec<Key>, inline: bool },
    ForeignEffect { global: GlobalIndex, arguments: Vec<Key> },
    PureEffect { value: Box<Key> },
    BindEffect { action: Box<Key>, continuation: Box<Key> },
    MapEffect { function: Box<Key>, action: Box<Key> },
    Caf(GlobalIndex),
    Cell,
    Suspension { code: Code, environment: Vec<Key> },
    Integer(i32),
    Number(u64),
    Boolean(bool),
    Char(u32),
    String(Rc<[u16]>),
}

#[derive(Default)]
pub(crate) struct Captures {
    pub(crate) variables: Vec<Variable>,
    pub(crate) groups: Vec<(GroupScope, u32)>,
}

pub(crate) struct Slots {
    pub(crate) variables: std::vec::IntoIter<Variable>,
    pub(crate) groups: Vec<Environment>,
}

impl Slots {
    pub(crate) fn new(variables: Vec<Variable>) -> Slots {
        Slots { variables: variables.into_iter(), groups: Vec::new() }
    }
}

impl Key {
    pub(crate) fn is_closed(&self) -> bool {
        match self {
            Key::Dynamic(_) | Key::Cell => false,
            Key::Unit
            | Key::Sibling { .. }
            | Key::Caf(_)
            | Key::Integer(_)
            | Key::Number(_)
            | Key::Boolean(_)
            | Key::Char(_)
            | Key::String(_) => true,
            Key::Function { bound, environment, .. } => {
                bound.iter().chain(environment).all(Key::is_closed)
            }
            Key::Group { group, environment, built } => {
                group.computed.is_empty()
                    && built.is_empty()
                    && environment.iter().all(Key::is_closed)
            }
            Key::Thunk { environment, .. } | Key::Suspension { environment, .. } => {
                environment.iter().all(Key::is_closed)
            }
            Key::Foreign { bound, .. }
            | Key::Constructor { bound, .. }
            | Key::Intrinsic { bound, .. }
            | Key::ForeignEffect { arguments: bound, .. } => bound.iter().all(Key::is_closed),
            Key::Record { fields, .. } => fields.iter().all(|(_, key)| key.is_closed()),
            Key::PureEffect { value } => value.is_closed(),
            Key::BindEffect { action, continuation } => {
                action.is_closed() && continuation.is_closed()
            }
            Key::MapEffect { function, action } => function.is_closed() && action.is_closed(),
        }
    }
}
