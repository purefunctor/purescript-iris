mod builder;
mod evaluate;
mod expression;
mod free;
mod initialization;
mod materialize;
mod pattern;
mod value;

use std::rc::Rc;
use std::sync::Arc;

use bitvec::bitvec;
use bitvec::vec::BitVec;
use files::FileId;
use functional::tree::{
    DeclarationKind, ExpressionId, ExpressionKind, ForeignSignature, ForeignType, GlobalId,
    LocalId, Module, ReflectableEvidence, ReflectableOrdering, Representation, SynthesizedEvidence,
    UnboxedPrimitive,
};
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

use crate::configuration::ForeignConfiguration;
use crate::error::{NativeError, NativeResult, unsupported};
use crate::ir::{
    BlockId, Caf, CafId, Cleanup, Comparison, ConstantId, Foreign, ForeignId, Function, FunctionId,
    FunctionKind, LabelId, Operand, Primitive, Program, ShapeId, Terminator, Type, Variable,
};
use crate::lower::builder::Builder;
use crate::lower::value::{
    Binding, Captures, Code, Environment, EnvironmentNode, GlobalIndex, Group, GroupScope,
    Intrinsic, Key, Members, Origin, Slots, Static, Value, bind, empty_environment, lookup,
    lookup_group,
};

const MAXIMUM_KEY_DEPTH: u32 = 4;
const MAXIMUM_VARIANTS: u32 = 12;
const EVALUATION_FUEL: u32 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Mode {
    Value,
    Run,
}

pub(crate) enum GlobalKind {
    Value(ExpressionId),
    Constructor { arity: usize, tag: u32 },
    Foreign { signature: ForeignSignature, symbol: String, consumed: BitVec },
    Intrinsic(Intrinsic),
    Unit,
}

enum GlobalState {
    Unvisited,
    Evaluating,
    Static(Value),
    Caf(CafId),
}

pub(crate) struct GlobalEntry {
    pub(crate) module: u32,
    pub(crate) name: SmolStr,
    pub(crate) kind: GlobalKind,
    state: GlobalState,
}

enum Pending {
    Worker { function: FunctionId, key: Key, mode: Mode },
    Adapter { function: FunctionId, key: Key, arity: u32 },
    Caf { function: FunctionId, global: GlobalIndex },
    Foreign { function: FunctionId, global: GlobalIndex },
}

pub(crate) struct Lowerer<'m> {
    modules: &'m [Arc<Module>],
    globals: Vec<GlobalEntry>,
    global_indices: FxHashMap<GlobalId, GlobalIndex>,
    program: Program,
    labels: FxHashMap<SmolStr, LabelId>,
    shapes: FxHashMap<Vec<LabelId>, ShapeId>,
    free: FxHashMap<Code, Rc<[LocalId]>>,
    group_free: FxHashMap<Group, Rc<[LocalId]>>,
    group_reads: Option<Vec<Code>>,
    workers: FxHashMap<(Key, Mode), FunctionId>,
    adapters: FxHashMap<(Key, u32), FunctionId>,
    constants: FxHashMap<(Key, Option<u32>), ConstantId>,
    variants: FxHashMap<Code, u32>,
    recursive: FxHashSet<Code>,
    foreigns: FxHashMap<GlobalIndex, ForeignId>,
    names: FxHashMap<Code, SmolStr>,
    function_names: FxHashSet<String>,
    pending: Vec<Pending>,
}

pub(crate) fn lower_program(
    modules: &[Arc<Module>],
    entry: FileId,
    configuration: &ForeignConfiguration,
) -> NativeResult<Program> {
    let mut lowerer = Lowerer::new(modules);
    lowerer.resolve_consumes(configuration)?;
    let entry_module = modules.iter().position(|module| module.file_id == entry);
    let entry_module = entry_module.ok_or(NativeError::MissingMain)?;
    let main = lowerer.globals.iter().position(|global| {
        global.module == entry_module as u32
            && global.name == "main"
            && matches!(global.kind, GlobalKind::Value(_))
    });
    let main = GlobalIndex(main.ok_or(NativeError::MissingMain)? as u32);

    let function = lowerer.allocate_function("iris.entry".to_string(), FunctionKind::Entry);
    let mut lowering = FunctionLowering::new(&mut lowerer, function);
    let main = lowering.lowerer.global_value(main);
    lowering.run(&main, expression::Destination::Return)?;
    lowering.complete();
    lowerer.program.entry = Some(function);

    while let Some(pending) = lowerer.pending.pop() {
        lowerer.lower_pending(pending)?;
    }

    lowerer.program.initialization = lowerer.initialization_order(entry_module);

    let mut labels = lowerer.labels.into_iter().collect::<Vec<_>>();
    labels.sort_by_key(|&(_, label)| label.index());
    lowerer.program.labels = labels.into_iter().map(|(name, _)| name).collect();
    let mut shapes = lowerer.shapes.into_iter().collect::<Vec<_>>();
    shapes.sort_by_key(|&(_, shape)| shape.index());
    lowerer.program.shapes = shapes.into_iter().map(|(labels, _)| labels).collect();
    Ok(lowerer.program)
}

pub(crate) fn representation_type(representation: Representation) -> Type {
    match representation {
        Representation::Unboxed(UnboxedPrimitive::Int) => Type::Int,
        Representation::Unboxed(UnboxedPrimitive::Number) => Type::Number,
        Representation::Unboxed(UnboxedPrimitive::Boolean) => Type::Boolean,
        Representation::Unboxed(UnboxedPrimitive::Char) => Type::Char,
        Representation::Heap => Type::Heap,
        Representation::Uniform => Type::Uniform,
    }
}

fn curried_function_wrapper(name: &str) -> bool {
    let arity = name.strip_prefix("mkFn").or_else(|| name.strip_prefix("runFn"));
    let arity = arity.and_then(|arity| arity.parse::<usize>().ok());
    arity.is_some_and(|arity| (2..=10).contains(&arity))
}

pub(crate) fn intrinsic(module: &str, name: &str) -> Option<GlobalKind> {
    let kind = match (module, name) {
        ("Unsafe.Coerce" | "Data.Symbol" | "Data.Reflectable", "unsafeCoerce") => {
            GlobalKind::Intrinsic(Intrinsic::Identity)
        }
        ("Data.Function.Uncurried", name) if curried_function_wrapper(name) => {
            GlobalKind::Intrinsic(Intrinsic::Identity)
        }
        ("Effect", "pureE") | ("Control.Monad.ST.Internal", "pure_") => {
            GlobalKind::Intrinsic(Intrinsic::PureEffect)
        }
        ("Effect", "bindE") | ("Control.Monad.ST.Internal", "bind_") => {
            GlobalKind::Intrinsic(Intrinsic::BindEffect)
        }
        ("Control.Monad.ST.Internal", "map_") => GlobalKind::Intrinsic(Intrinsic::MapEffect),
        ("Effect.Unsafe", "unsafePerformEffect")
        | ("Control.Monad.ST.Internal", "run")
        | ("Data.Function.Uncurried", "runFn0") => GlobalKind::Intrinsic(Intrinsic::RunEffect),
        ("Data.Unit", "unit") => GlobalKind::Unit,
        ("Data.Semiring", "intAdd") => primitive(Primitive::IntegerAdd, Type::Int, Type::Int),
        ("Data.Semiring", "intMul") => primitive(Primitive::IntegerMultiply, Type::Int, Type::Int),
        ("Data.Semiring", "numAdd") => primitive(Primitive::NumberAdd, Type::Number, Type::Number),
        ("Data.Semiring", "numMul") => {
            primitive(Primitive::NumberMultiply, Type::Number, Type::Number)
        }
        ("Data.Ring", "intSub") => primitive(Primitive::IntegerSubtract, Type::Int, Type::Int),
        ("Data.Ring", "numSub") => primitive(Primitive::NumberSubtract, Type::Number, Type::Number),
        ("Data.EuclideanRing", "intDiv") => {
            primitive(Primitive::IntegerDivide, Type::Int, Type::Int)
        }
        ("Data.EuclideanRing", "intMod") => {
            primitive(Primitive::IntegerModulo, Type::Int, Type::Int)
        }
        ("Data.EuclideanRing", "numDiv") => {
            primitive(Primitive::NumberDivide, Type::Number, Type::Number)
        }
        ("Data.Semigroup", "concatString") => {
            primitive(Primitive::StringAppend, Type::Heap, Type::Heap)
        }
        ("Data.Eq", "eqBooleanImpl") => equality(Operand::Boolean),
        ("Data.Eq", "eqIntImpl") => equality(Operand::Integer),
        ("Data.Eq", "eqNumberImpl") => equality(Operand::Number),
        ("Data.Eq", "eqCharImpl") => equality(Operand::Char),
        ("Data.Eq", "eqStringImpl") => equality(Operand::String),
        ("Data.Ord", "ordBooleanImpl") => {
            GlobalKind::Intrinsic(Intrinsic::Ordering(Operand::Boolean))
        }
        ("Data.Ord", "ordIntImpl") => GlobalKind::Intrinsic(Intrinsic::Ordering(Operand::Integer)),
        ("Data.Ord", "ordNumberImpl") => {
            GlobalKind::Intrinsic(Intrinsic::Ordering(Operand::Number))
        }
        ("Data.Ord", "ordCharImpl") => GlobalKind::Intrinsic(Intrinsic::Ordering(Operand::Char)),
        ("Data.Ord", "ordStringImpl") => {
            GlobalKind::Intrinsic(Intrinsic::Ordering(Operand::String))
        }
        _ => {
            return None;
        }
    };
    Some(kind)
}

fn primitive(operator: Primitive, operand: Type, result: Type) -> GlobalKind {
    GlobalKind::Intrinsic(Intrinsic::Primitive { operator, operand, result })
}

fn equality(operand: Operand) -> GlobalKind {
    let operator = Primitive::Compare { operand, comparison: Comparison::Equal };
    primitive(operator, operand_type(operand), Type::Boolean)
}

pub(crate) fn operand_type(operand: Operand) -> Type {
    match operand {
        Operand::Integer => Type::Int,
        Operand::Number => Type::Number,
        Operand::Boolean => Type::Boolean,
        Operand::Char => Type::Char,
        Operand::String => Type::Heap,
    }
}

pub fn foreign_symbol(module: &str, name: &str) -> String {
    let module = module.replace('.', "_");
    let name = name.replace('\'', "$");
    format!("{module}__{name}")
}

impl<'m> Lowerer<'m> {
    fn new(modules: &'m [Arc<Module>]) -> Lowerer<'m> {
        let mut globals = Vec::new();
        let mut global_indices = FxHashMap::default();
        let mut names = FxHashMap::default();
        let mut recursive = FxHashSet::default();
        for (position, module) in modules.iter().enumerate() {
            for declaration in module.declarations.iter() {
                let name = SmolStr::clone(&declaration.global.item_name);
                let kind = match &declaration.kind {
                    DeclarationKind::Value(expression) => {
                        if declaration.recursive_group.is_some() {
                            recursive
                                .insert(Code { module: position as u32, expression: *expression });
                        }
                        let mut current = *expression;
                        loop {
                            let code = Code { module: position as u32, expression: current };
                            names.insert(code, SmolStr::clone(&name));
                            match &module.storage[current].kind {
                                ExpressionKind::Abstraction { body, .. }
                                | ExpressionKind::UncurriedAbstraction { body, .. } => {
                                    current = *body;
                                }
                                _ => break,
                            }
                        }
                        GlobalKind::Value(*expression)
                    }
                    DeclarationKind::Constructor { arity, tag } => {
                        GlobalKind::Constructor { arity: *arity, tag: *tag }
                    }
                    DeclarationKind::Foreign { signature } => {
                        match intrinsic(&module.name, &name) {
                            Some(kind) => kind,
                            None => {
                                let symbol = foreign_symbol(&module.name, &name);
                                let consumed = bitvec![0; signature.parameters.len()];
                                let signature = signature.clone();
                                GlobalKind::Foreign { signature, symbol, consumed }
                            }
                        }
                    }
                };
                let index = GlobalIndex(globals.len() as u32);
                global_indices.insert(declaration.global.id, index);
                globals.push(GlobalEntry {
                    module: position as u32,
                    name,
                    kind,
                    state: GlobalState::Unvisited,
                });
            }
        }
        Lowerer {
            modules,
            globals,
            global_indices,
            program: Program::default(),
            labels: FxHashMap::default(),
            shapes: FxHashMap::default(),
            free: FxHashMap::default(),
            group_free: FxHashMap::default(),
            group_reads: None,
            workers: FxHashMap::default(),
            adapters: FxHashMap::default(),
            constants: FxHashMap::default(),
            variants: FxHashMap::default(),
            recursive,
            foreigns: FxHashMap::default(),
            names,
            function_names: FxHashSet::default(),
            pending: Vec::new(),
        }
    }

    pub(crate) fn module(&self, module: u32) -> &'m Module {
        &self.modules[module as usize]
    }

    pub(crate) fn global(&self, global: GlobalIndex) -> &GlobalEntry {
        &self.globals[global.index()]
    }

    pub(crate) fn global_index(&self, global: &GlobalId) -> NativeResult<GlobalIndex> {
        match self.global_indices.get(global) {
            Some(&index) => Ok(index),
            None => unsupported(format!("a reference to an unknown global {global:?}")),
        }
    }

    pub(crate) fn synthesized_evidence(&mut self, evidence: &SynthesizedEvidence) -> Value {
        let (field, value) = match evidence {
            SynthesizedEvidence::IsSymbol(symbol) => {
                ("reflectSymbol", Static::String(symbol.as_utf16().into()))
            }
            SynthesizedEvidence::Reflectable(evidence) => {
                let value = match evidence {
                    ReflectableEvidence::Integer(value) => Static::Integer(*value),
                    ReflectableEvidence::String(value) => Static::String(value.as_utf16().into()),
                    ReflectableEvidence::Boolean(value) => Static::Boolean(*value),
                    ReflectableEvidence::Ordering(ordering) => {
                        let name = match ordering {
                            ReflectableOrdering::Less => "LT",
                            ReflectableOrdering::Equal => "EQ",
                            ReflectableOrdering::Greater => "GT",
                        };
                        let global = self.globals.iter().position(|global| {
                            matches!(global.kind, GlobalKind::Constructor { .. })
                                && global.name == name
                                && self.modules[global.module as usize].name == "Data.Ordering"
                        });
                        let global = global.expect(
                            "invariant violated: reflected Ordering evidence without Data.Ordering",
                        );
                        Static::Constructor {
                            global: GlobalIndex(global as u32),
                            bound: Vec::new(),
                        }
                    }
                };
                ("reflectType", value)
            }
        };
        let reflect = Static::Intrinsic {
            intrinsic: Intrinsic::Const,
            bound: vec![Value::from_static(value)],
        };
        let label = self.label(&SmolStr::new_static(field));
        let fields = vec![(label, Value::from_static(reflect))];
        Value::from_static(Static::Record { fields, origin: None })
    }

    pub(crate) fn label(&mut self, name: &SmolStr) -> LabelId {
        let next = LabelId(self.labels.len() as u32);
        *self.labels.entry(SmolStr::clone(name)).or_insert(next)
    }

    pub(crate) fn shape(&mut self, labels: Vec<LabelId>) -> ShapeId {
        let next = ShapeId(self.shapes.len() as u32);
        *self.shapes.entry(labels).or_insert(next)
    }

    pub(crate) fn free_locals(&mut self, code: Code) -> Rc<[LocalId]> {
        if let Some(free) = self.free.get(&code) {
            return Rc::clone(free);
        }
        let module = self.module(code.module);
        let free: Rc<[LocalId]> = free::free_locals(module, code.expression, &[]).into();
        self.free.insert(code, Rc::clone(&free));
        free
    }

    pub(crate) fn group_locals(&mut self, group: &Group) -> Rc<[LocalId]> {
        if let Some(free) = self.group_free.get(group) {
            return Rc::clone(free);
        }

        let module = self.module(group.code.module);
        let members = self.group_members(group.code);
        let computed = group.computed.iter().map(|&(expression, _)| expression);
        let computed = computed.collect::<Vec<_>>();
        let mut free = FxHashSet::default();
        for &(_, expression) in members.iter() {
            free.extend(free::free_locals(module, expression, &computed));
        }
        for (local, _) in members.iter() {
            free.remove(local);
        }
        let mut free = free.into_iter().collect::<Vec<_>>();
        free.sort();
        let cells = members.iter().filter(|member| !group.members.contains(member));
        free.extend(cells.map(|&(local, _)| local));

        let free: Rc<[LocalId]> = free.into();
        self.group_free.insert(group.clone(), Rc::clone(&free));
        free
    }

    pub(crate) fn group_members(&self, group: Code) -> Members {
        let kind = &self.module(group.module).storage[group.expression].kind;
        let ExpressionKind::Let { bindings, .. } = kind else {
            unreachable!("invariant violated: a recursive group is not a let expression");
        };
        let members = bindings.iter().map(|binding| (binding.parameter.id, binding.expression));
        members.collect()
    }

    pub(crate) fn global_value(&mut self, global: GlobalIndex) -> Value {
        let entry = &self.globals[global.index()];
        match &entry.kind {
            GlobalKind::Unit => Value::from_static(Static::Unit),
            GlobalKind::Intrinsic(intrinsic) => {
                Value::from_static(Static::Intrinsic { intrinsic: *intrinsic, bound: Vec::new() })
            }
            GlobalKind::Constructor { .. } => {
                Value::from_static(Static::Constructor { global, bound: Vec::new() })
            }
            GlobalKind::Foreign { signature, .. } => {
                if !signature.parameters.is_empty() {
                    Value::from_static(Static::Foreign { global, bound: Vec::new() })
                } else if signature.effect {
                    Value::from_static(Static::ForeignEffect { global, arguments: Vec::new() })
                } else {
                    Value::from_static(Static::Caf(global))
                }
            }
            GlobalKind::Value(expression) => {
                let expression = *expression;
                match &entry.state {
                    GlobalState::Static(value) => value.clone(),
                    GlobalState::Caf(_) | GlobalState::Evaluating => {
                        Value::from_static(Static::Caf(global))
                    }
                    GlobalState::Unvisited => {
                        let module = entry.module;
                        self.globals[global.index()].state = GlobalState::Evaluating;
                        let code = Code { module, expression };
                        let mut fuel = EVALUATION_FUEL;
                        let value = self
                            .evaluate(code, &empty_environment(), &mut fuel)
                            .map(|value| self.without_inlining(value));
                        match value {
                            Some(value) => {
                                let state = GlobalState::Static(value.clone());
                                self.globals[global.index()].state = state;
                                value
                            }
                            None => {
                                self.globals[global.index()].state = GlobalState::Unvisited;
                                Value::from_static(Static::Caf(global))
                            }
                        }
                    }
                }
            }
        }
    }

    fn initialization_order(&self, entry_module: usize) -> Vec<CafId> {
        let positions = self.modules.iter().enumerate();
        let positions = positions.map(|(position, module)| (module.file_id, position));
        let positions = positions.collect::<FxHashMap<_, _>>();

        let mut visited = vec![false; self.modules.len()];
        let mut modules = Vec::with_capacity(self.modules.len());
        let mut stack = vec![(entry_module, false)];
        while let Some((position, expanded)) = stack.pop() {
            if expanded {
                modules.push(position);
                continue;
            }
            if visited[position] {
                continue;
            }

            visited[position] = true;
            stack.push((position, true));
            for dependency in self.modules[position].dependencies.iter().rev() {
                if let Some(&dependency) = positions.get(&dependency.file_id) {
                    stack.push((dependency, false));
                }
            }
        }

        let mut initialization = Vec::new();
        for position in modules {
            for global in self.globals.iter().filter(|global| global.module == position as u32) {
                if let GlobalState::Caf(caf) = global.state {
                    initialization.push(caf);
                }
            }
        }
        initialization
    }

    pub(crate) fn caf(&mut self, global: GlobalIndex) -> CafId {
        if let GlobalState::Caf(caf) = self.globals[global.index()].state {
            return caf;
        }
        let entry = &self.globals[global.index()];
        let name = format!("{}.{}", self.module(entry.module).name, entry.name);
        let foreign = match &entry.kind {
            GlobalKind::Value(_) => false,
            GlobalKind::Foreign { .. } => true,
            GlobalKind::Constructor { .. } | GlobalKind::Intrinsic(_) | GlobalKind::Unit => {
                unreachable!("invariant violated: a constant global was given an initializer")
            }
        };
        let function = self.allocate_function(format!("{name}$init"), FunctionKind::Worker);
        let caf = CafId(self.program.cafs.len() as u32);
        self.program.functions[function.index()].kind = FunctionKind::Caf(caf);
        self.program.cafs.push(Caf { name, initializer: function });
        let pending = if foreign {
            Pending::Foreign { function, global }
        } else {
            Pending::Caf { function, global }
        };
        self.pending.push(pending);
        self.globals[global.index()].state = GlobalState::Caf(caf);
        caf
    }

    fn resolve_consumes(&mut self, configuration: &ForeignConfiguration) -> NativeResult<()> {
        for (position, module) in self.modules.iter().enumerate() {
            let Some(entry) = configuration.entry(&module.name) else {
                continue;
            };

            for (name, positions) in &entry.consumes {
                let invalid = |reason: String| NativeError::InvalidConsumes {
                    manifest: entry.manifest(),
                    module: SmolStr::clone(&module.name),
                    name: SmolStr::clone(name),
                    reason,
                };

                let global = self
                    .globals
                    .iter_mut()
                    .find(|global| global.module == position as u32 && global.name == *name);
                let Some(GlobalEntry {
                    kind: GlobalKind::Foreign { signature, consumed, .. }, ..
                }) = global
                else {
                    return Err(invalid("names a declaration that is not a foreign import".into()));
                };

                for &visible in positions {
                    let count = signature.parameters.len();
                    let index = (visible as usize).checked_sub(1).filter(|&index| index < count);
                    let Some(index) = index else {
                        let plural = if count == 1 { "" } else { "s" };
                        return Err(invalid(format!(
                            "lists argument {visible}, but the import takes {count} argument{plural}; \
                             positions count the arguments from 1"
                        )));
                    };
                    if let ForeignType::Unboxed(primitive) = signature.parameters[index] {
                        return Err(invalid(format!(
                            "lists argument {visible}, which is an unboxed {primitive:?} and has no \
                             reference count to consume"
                        )));
                    }
                    if consumed[index] {
                        return Err(invalid(format!("lists argument {visible} more than once")));
                    }
                    consumed.set(index, true);
                }
            }
        }
        Ok(())
    }

    pub(crate) fn known_foreign(&mut self, module: &str, name: &str) -> ForeignId {
        let global = self.globals.iter().position(|global| {
            matches!(global.kind, GlobalKind::Foreign { .. })
                && global.name == name
                && self.modules[global.module as usize].name == module
        });
        let Some(global) = global else {
            unreachable!("invariant violated: a known foreign import is not in the program")
        };
        self.foreign(GlobalIndex(global as u32))
    }

    pub(crate) fn foreign(&mut self, global: GlobalIndex) -> ForeignId {
        if let Some(&foreign) = self.foreigns.get(&global) {
            return foreign;
        }
        let entry = &self.globals[global.index()];
        let GlobalKind::Foreign { signature, symbol, consumed } = &entry.kind else {
            unreachable!("invariant violated: a foreign call names a non-foreign global");
        };
        let parameters = signature.parameters.iter().map(|parameter| parameter.representation());
        let parameters = parameters.map(representation_type);
        let foreign = Foreign {
            module: SmolStr::clone(&self.modules[entry.module as usize].name),
            symbol: symbol.clone(),
            parameters: parameters.collect(),
            consumed: consumed.clone(),
            result: representation_type(signature.result.representation()),
        };
        let id = ForeignId(self.program.foreigns.len() as u32);
        self.program.foreigns.push(foreign);
        self.foreigns.insert(global, id);
        id
    }

    pub(crate) fn runtime_foreign(
        &mut self,
        symbol: &'static str,
        parameters: &[Type],
        consumed: BitVec,
        result: Type,
    ) -> ForeignId {
        let mut foreigns = self.program.foreigns.iter();
        if let Some(position) = foreigns.position(|foreign| foreign.symbol == symbol) {
            return ForeignId(position as u32);
        }

        let id = ForeignId(self.program.foreigns.len() as u32);
        self.program.foreigns.push(Foreign {
            module: SmolStr::new_static("the Iris runtime"),
            symbol: symbol.to_string(),
            parameters: parameters.to_vec(),
            consumed,
            result,
        });
        id
    }

    pub(crate) fn foreign_signature(&self, global: GlobalIndex) -> &ForeignSignature {
        let GlobalKind::Foreign { signature, .. } = &self.globals[global.index()].kind else {
            unreachable!("invariant violated: a foreign signature names a non-foreign global");
        };
        signature
    }

    fn without_inlining(&self, value: Value) -> Value {
        let Value::Static(inner) = &value else {
            return value;
        };
        match &**inner {
            Static::Function { code, bound, environment, inline: true } => {
                Value::from_static(Static::Function {
                    code: *code,
                    bound: bound.clone(),
                    environment: Rc::clone(environment),
                    inline: false,
                })
            }
            Static::Thunk { code, environment, inline: true } => {
                Value::from_static(Static::Thunk {
                    code: *code,
                    environment: Rc::clone(environment),
                    inline: false,
                })
            }
            _ => value,
        }
    }

    pub(crate) fn allocate_function(&mut self, name: String, kind: FunctionKind) -> FunctionId {
        let mut unique = name.clone();
        let mut suffix = 1;
        while !self.function_names.insert(unique.clone()) {
            suffix += 1;
            unique = format!("{name}${suffix}");
        }
        let id = FunctionId(self.program.functions.len() as u32);
        self.program.functions.push(Function::new(unique, kind));
        id
    }

    fn code_name(&self, code: Code) -> String {
        let module = &self.module(code.module).name;
        match self.names.get(&code) {
            Some(name) => format!("{module}.{name}"),
            None => format!("{module}.lambda"),
        }
    }

    pub(crate) fn name_code(&mut self, code: Code, name: &SmolStr) {
        self.names.entry(code).or_insert_with(|| SmolStr::clone(name));
    }

    pub(crate) fn worker(&mut self, key: Key, mode: Mode) -> FunctionId {
        if let Some(&function) = self.workers.get(&(key.clone(), mode)) {
            return function;
        }
        let name = match &key {
            Key::Function { code, .. } | Key::Thunk { code, .. } => {
                *self.variants.entry(*code).or_default() += 1;
                self.code_name(*code)
            }
            _ => "worker".to_string(),
        };
        let function = self.allocate_function(name, FunctionKind::Worker);
        self.workers.insert((key.clone(), mode), function);
        self.pending.push(Pending::Worker { function, key, mode });
        function
    }

    pub(crate) fn adapter(&mut self, key: Key, arity: u32) -> FunctionId {
        if let Some(&function) = self.adapters.get(&(key.clone(), arity)) {
            return function;
        }
        let name = match &key {
            Key::Function { code, .. } | Key::Thunk { code, .. } | Key::Suspension { code, .. } => {
                format!("{}$closure", self.code_name(*code))
            }
            Key::Foreign { global, .. }
            | Key::Constructor { global, .. }
            | Key::ForeignEffect { global, .. } => {
                let entry = self.global(*global);
                format!("{}.{}$closure", self.module(entry.module).name, entry.name)
            }
            _ => "closure".to_string(),
        };
        let function = self.allocate_function(name, FunctionKind::Closure { arity });
        self.adapters.insert((key.clone(), arity), function);
        self.pending.push(Pending::Adapter { function, key, arity });
        function
    }

    pub(crate) fn variants(&self, code: Code) -> u32 {
        self.variants.get(&code).copied().unwrap_or(0)
    }

    pub(crate) fn claim_fused_variant(&mut self, code: Code) -> bool {
        let variants = self.variants.entry(code).or_default();
        if *variants >= MAXIMUM_VARIANTS {
            return false;
        }
        *variants += 1;
        true
    }

    fn lower_pending(&mut self, pending: Pending) -> NativeResult<()> {
        match pending {
            Pending::Worker { function, key, mode } => {
                let mut lowering = FunctionLowering::new(self, function);
                let types = dynamic_types(&key);
                let builder = &mut lowering.builder;
                let parameters = types.iter().map(|&parameter| builder.parameter(parameter));
                let parameters = parameters.collect::<Vec<_>>();
                let value = lowering.rebuild(&key, &mut Slots::new(parameters));
                lowering.enter(&value, mode)?;
                lowering.complete();
            }
            Pending::Adapter { function, key, arity } => {
                let mut lowering = FunctionLowering::new(self, function);
                lowering.fuse_entry = true;
                let closure = lowering.builder.parameter(Type::Heap);
                let arguments = (0..arity).map(|_| lowering.builder.parameter(Type::Uniform));
                let arguments = arguments.collect::<Vec<_>>();
                let types = dynamic_types(&key);
                let mut captures = Vec::with_capacity(types.len());
                for (index, &capture_type) in types.iter().enumerate() {
                    let capture = crate::ir::Value::Capture { closure, index: index as u32 };
                    let capture = lowering.builder.emit(capture, Type::Uniform);
                    captures.push(lowering.builder.convert(capture, capture_type));
                }
                let value = lowering.rebuild(&key, &mut Slots::new(captures));
                let arguments = arguments.into_iter();
                let arguments = arguments.map(|argument| Value::Dynamic(argument, Type::Uniform));
                let arguments = arguments.collect::<Vec<_>>();
                if arity == 0 && !matches!(key, Key::Function { .. }) {
                    lowering.run(&value, expression::Destination::Return)?;
                } else {
                    lowering.apply(
                        &value,
                        arguments,
                        Mode::Value,
                        expression::Destination::Return,
                    )?;
                }
                lowering.complete();
            }
            Pending::Caf { function, global } => {
                let entry = self.global(global);
                let GlobalKind::Value(expression) = entry.kind else {
                    unreachable!(
                        "invariant violated: a value initializer names a non-value global"
                    );
                };
                let code = Code { module: entry.module, expression };
                let mut lowering = FunctionLowering::new(self, function);
                lowering.expression(
                    code,
                    &empty_environment(),
                    Mode::Value,
                    expression::Destination::Return,
                )?;
                lowering.complete();
            }
            Pending::Foreign { function, global } => {
                let foreign = self.foreign(global);
                let result = self.program.foreigns[foreign.index()].result;
                let mut lowering = FunctionLowering::new(self, function);
                let call = crate::ir::Value::Foreign {
                    foreign,
                    arguments: Vec::new(),
                    cleanup: Cleanup::default(),
                };
                let value = lowering.builder.emit(call, result);
                lowering.finish(Value::Dynamic(value, result), expression::Destination::Return);
                lowering.complete();
            }
        }
        Ok(())
    }
}

pub(crate) fn dynamic_types(key: &Key) -> Vec<Type> {
    let mut types = Vec::new();
    collect_dynamic_types(key, &mut types);
    types
}

fn collect_dynamic_types(key: &Key, types: &mut Vec<Type>) {
    match key {
        Key::Dynamic(dynamic) => types.push(*dynamic),
        Key::Cell => types.push(Type::Heap),
        Key::Unit
        | Key::Sibling { .. }
        | Key::Caf(_)
        | Key::Integer(_)
        | Key::Number(_)
        | Key::Boolean(_)
        | Key::Char(_)
        | Key::String(_) => {}
        Key::Function { bound, environment, .. } => {
            for key in bound.iter().chain(environment) {
                collect_dynamic_types(key, types);
            }
        }
        Key::Group { group, environment, built } => {
            for key in environment {
                collect_dynamic_types(key, types);
            }
            types.extend(group.computed.iter().map(|&(_, computed)| computed));
            types.extend(built.iter().map(|_| Type::Heap));
        }
        Key::Thunk { environment, .. } | Key::Suspension { environment, .. } => {
            for key in environment {
                collect_dynamic_types(key, types);
            }
        }
        Key::Foreign { bound, .. }
        | Key::Constructor { bound, .. }
        | Key::Product { fields: bound, .. }
        | Key::Intrinsic { bound, .. }
        | Key::ForeignEffect { arguments: bound, .. } => {
            for key in bound {
                collect_dynamic_types(key, types);
            }
        }
        Key::Record { fields, .. } => {
            for (_, key) in fields {
                collect_dynamic_types(key, types);
            }
        }
        Key::PureEffect { value } => collect_dynamic_types(value, types),
        Key::BindEffect { action, continuation } => {
            collect_dynamic_types(action, types);
            collect_dynamic_types(continuation, types);
        }
        Key::MapEffect { function, action } => {
            collect_dynamic_types(function, types);
            collect_dynamic_types(action, types);
        }
    }
}

pub(crate) struct BuiltRecords {
    _group: Environment,
    records: Vec<(ExpressionId, BlockId, Variable)>,
}

pub(crate) struct FunctionLowering<'l, 'm> {
    pub(crate) lowerer: &'l mut Lowerer<'m>,
    pub(crate) builder: Builder,
    pub(crate) materialized: FxHashMap<*const Static, (Rc<Static>, BlockId, Variable)>,
    pub(crate) built_records: FxHashMap<*const EnvironmentNode, BuiltRecords>,
    pub(crate) inlined_thunks: FxHashSet<Code>,
    pub(crate) fuse_entry: bool,
    function: FunctionId,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyPolicy {
    Worker { depth: u32, records: bool },
    Closed,
}

impl<'l, 'm> FunctionLowering<'l, 'm> {
    fn new(lowerer: &'l mut Lowerer<'m>, function: FunctionId) -> FunctionLowering<'l, 'm> {
        let placeholder = &mut lowerer.program.functions[function.index()];
        let name = std::mem::take(&mut placeholder.name);
        let kind = placeholder.kind;
        let builder = Builder::new(Function::new(name, kind));
        FunctionLowering {
            lowerer,
            builder,
            materialized: FxHashMap::default(),
            built_records: FxHashMap::default(),
            inlined_thunks: FxHashSet::default(),
            fuse_entry: false,
            function,
        }
    }

    fn complete(self) {
        let FunctionLowering { lowerer, builder, function, .. } = self;
        let mut function_body = builder.finish();
        for block in &mut function_body.blocks {
            if matches!(block.terminator, Terminator::Pending) {
                block.terminator = Terminator::Fail { message: SmolStr::new_static("unreachable") };
            }
        }
        function_body.borrowed = vec![false; function_body.parameters.len()];
        lowerer.program.functions[function.index()] = function_body;
    }

    pub(crate) fn key(
        &mut self,
        value: &Value,
        policy: KeyPolicy,
        captures: &mut Captures,
    ) -> Option<Key> {
        let deeper = match policy {
            KeyPolicy::Worker { depth, records } => KeyPolicy::Worker { depth: depth + 1, records },
            KeyPolicy::Closed => KeyPolicy::Closed,
        };
        let inner = match value {
            Value::Dynamic(variable, variable_type) => {
                if policy == KeyPolicy::Closed {
                    return None;
                }
                captures.variables.push(*variable);
                return Some(Key::Dynamic(*variable_type));
            }
            Value::Static(inner) => inner,
        };
        if let Static::Cell(cell) = **inner {
            if policy == KeyPolicy::Closed {
                return None;
            }
            captures.variables.push(cell);
            return Some(Key::Cell);
        }
        if let KeyPolicy::Worker { depth, .. } = policy {
            let literal = matches!(
                &**inner,
                Static::Integer(_)
                    | Static::Number(_)
                    | Static::Boolean(_)
                    | Static::Char(_)
                    | Static::String(_)
                    | Static::Caf(_)
            );
            if literal || depth > MAXIMUM_KEY_DEPTH {
                let variable_type = self.natural_type(value);
                let variable = self.materialize(value, variable_type);
                captures.variables.push(variable);
                return Some(Key::Dynamic(variable_type));
            }
        }
        let key = match &**inner {
            Static::Integer(value) => Key::Integer(*value),
            Static::Number(value) => Key::Number(*value),
            Static::Boolean(value) => Key::Boolean(*value),
            Static::Char(value) => Key::Char(*value),
            Static::String(value) => Key::String(Rc::clone(value)),
            Static::Unit => Key::Unit,
            Static::Caf(global) => Key::Caf(*global),
            Static::Cell(_) => unreachable!("invariant violated: a cell reached its static key"),
            Static::Suspension { code, environment } => {
                let environment = self.environment_key(*code, environment, deeper, captures)?;
                Key::Suspension { code: *code, environment }
            }
            Static::Function { code, bound, environment, inline } => {
                let bound = self.keys(bound, deeper, captures)?;
                let environment = self.environment_key(*code, environment, deeper, captures)?;
                Key::Function { code: *code, bound, environment, inline: *inline }
            }
            Static::Thunk { code, environment, inline } => {
                let environment = self.environment_key(*code, environment, deeper, captures)?;
                Key::Thunk { code: *code, environment, inline: *inline }
            }
            Static::Foreign { global, bound } => {
                Key::Foreign { global: *global, bound: self.keys(bound, deeper, captures)? }
            }
            Static::Constructor { global, bound } => {
                Key::Constructor { global: *global, bound: self.keys(bound, deeper, captures)? }
            }
            Static::Product { global, fields } => {
                Key::Product { global: *global, fields: self.keys(fields, deeper, captures)? }
            }
            Static::Intrinsic { intrinsic, bound } => {
                Key::Intrinsic { intrinsic: *intrinsic, bound: self.keys(bound, deeper, captures)? }
            }
            Static::ForeignEffect { global, arguments } => Key::ForeignEffect {
                global: *global,
                arguments: self.keys(arguments, deeper, captures)?,
            },
            Static::Record { fields, origin } => {
                let mut keys = Vec::with_capacity(fields.len());
                for (label, field) in fields {
                    keys.push((*label, self.key(field, deeper, captures)?));
                }
                let origin = origin.as_ref().filter(|_| policy != KeyPolicy::Closed);
                let origin = origin.and_then(|Origin { group, expression }| {
                    let EnvironmentNode::Group(scope) = &**group else {
                        return None;
                    };
                    let mut groups = captures.groups.iter();
                    let group = groups.position(|(group, _)| group.is_same(scope))?;
                    Some((group as u32, *expression))
                });
                Key::Record { fields: keys, origin }
            }
            Static::PureEffect { value } => {
                Key::PureEffect { value: Box::new(self.key(value, deeper, captures)?) }
            }
            Static::BindEffect { action, continuation } => Key::BindEffect {
                action: Box::new(self.key(action, deeper, captures)?),
                continuation: Box::new(self.key(continuation, deeper, captures)?),
            },
            Static::MapEffect { function, action } => Key::MapEffect {
                function: Box::new(self.key(function, deeper, captures)?),
                action: Box::new(self.key(action, deeper, captures)?),
            },
        };
        Some(key)
    }

    pub(crate) fn keys(
        &mut self,
        values: &[Value],
        policy: KeyPolicy,
        captures: &mut Captures,
    ) -> Option<Vec<Key>> {
        let mut keys = Vec::with_capacity(values.len());
        for value in values {
            keys.push(self.key(value, policy, captures)?);
        }
        Some(keys)
    }

    pub(crate) fn environment_key(
        &mut self,
        code: Code,
        environment: &Environment,
        policy: KeyPolicy,
        captures: &mut Captures,
    ) -> Option<Vec<Key>> {
        let free = self.lowerer.free_locals(code);
        self.local_keys(&free, environment, policy, captures)
    }

    fn local_keys(
        &mut self,
        locals: &[LocalId],
        environment: &Environment,
        policy: KeyPolicy,
        captures: &mut Captures,
    ) -> Option<Vec<Key>> {
        let depth = match policy {
            KeyPolicy::Worker { depth, .. } => depth,
            KeyPolicy::Closed => 0,
        };

        let mut keys = Vec::with_capacity(locals.len());
        for &local in locals {
            if let Some((node, scope)) = lookup_group(environment, local) {
                let GroupScope { group, parent, computed } = scope;
                if policy == KeyPolicy::Closed && !computed.is_empty() {
                    return None;
                }

                let shared = captures
                    .groups
                    .iter()
                    .position(|(shared, known)| shared.is_same(scope) && *known <= depth);
                if let Some(shared) = shared {
                    keys.push(Key::Sibling { group: shared as u32 });
                    continue;
                }

                let locals = self.lowerer.group_locals(group);
                let environment = self.local_keys(&locals, parent, policy, captures)?;
                captures.variables.extend(computed.iter().copied());

                let mut built = Vec::new();
                if let KeyPolicy::Worker { records: true, .. } = policy {
                    for (expression, variable) in self.built_records(node) {
                        built.push(expression);
                        captures.variables.push(variable);
                    }
                }
                captures.groups.push((scope.clone(), depth));
                keys.push(Key::Group { group: group.clone(), environment, built });
                continue;
            }
            let Some(Binding::Value(value)) = lookup(environment, local) else {
                unreachable!("invariant violated: a function captures an unbound local")
            };
            keys.push(self.key(&value, policy, captures)?);
        }
        Some(keys)
    }

    fn rebuild_all(&mut self, keys: &[Key], slots: &mut Slots) -> Vec<Value> {
        keys.iter().map(|key| self.rebuild(key, slots)).collect()
    }

    pub(crate) fn rebuild(&mut self, key: &Key, slots: &mut Slots) -> Value {
        let value = match key {
            Key::Dynamic(variable_type) => {
                let variable = slots.variables.next().unwrap_or_else(|| {
                    unreachable!("invariant violated: a key has more slots than its values")
                });
                return Value::Dynamic(variable, *variable_type);
            }
            Key::Unit => Static::Unit,
            Key::Caf(global) => Static::Caf(*global),
            Key::Cell => {
                let cell = slots.variables.next().unwrap_or_else(|| {
                    unreachable!("invariant violated: a key has more slots than its values")
                });
                Static::Cell(cell)
            }
            Key::Suspension { code, environment } => {
                let environment = self.rebuild_environment(*code, environment, slots);
                Static::Suspension { code: *code, environment }
            }
            Key::Integer(value) => Static::Integer(*value),
            Key::Number(value) => Static::Number(*value),
            Key::Boolean(value) => Static::Boolean(*value),
            Key::Char(value) => Static::Char(*value),
            Key::String(value) => Static::String(Rc::clone(value)),
            Key::Function { code, bound, environment, inline } => {
                let bound = self.rebuild_all(bound, slots);
                let environment = self.rebuild_environment(*code, environment, slots);
                Static::Function { code: *code, bound, environment, inline: *inline }
            }
            Key::Thunk { code, environment, inline } => {
                let environment = self.rebuild_environment(*code, environment, slots);
                Static::Thunk { code: *code, environment, inline: *inline }
            }
            Key::Group { .. } | Key::Sibling { .. } => {
                unreachable!("invariant violated: a recursive group key outside an environment")
            }
            Key::Foreign { global, bound } => {
                Static::Foreign { global: *global, bound: self.rebuild_all(bound, slots) }
            }
            Key::Constructor { global, bound } => {
                Static::Constructor { global: *global, bound: self.rebuild_all(bound, slots) }
            }
            Key::Product { global, fields } => {
                Static::Product { global: *global, fields: self.rebuild_all(fields, slots) }
            }
            Key::Intrinsic { intrinsic, bound } => {
                Static::Intrinsic { intrinsic: *intrinsic, bound: self.rebuild_all(bound, slots) }
            }
            Key::ForeignEffect { global, arguments } => Static::ForeignEffect {
                global: *global,
                arguments: self.rebuild_all(arguments, slots),
            },
            Key::Record { fields, origin } => {
                let fields = fields.iter().map(|(label, key)| {
                    let field = self.rebuild(key, slots);
                    (*label, field)
                });
                let fields = fields.collect();
                let origin = origin.map(|(group, expression)| {
                    let group = Rc::clone(&slots.groups[group as usize]);
                    Origin { group, expression }
                });
                Static::Record { fields, origin }
            }
            Key::PureEffect { value } => Static::PureEffect { value: self.rebuild(value, slots) },
            Key::BindEffect { action, continuation } => {
                let action = self.rebuild(action, slots);
                let continuation = self.rebuild(continuation, slots);
                Static::BindEffect { action, continuation }
            }
            Key::MapEffect { function, action } => {
                let function = self.rebuild(function, slots);
                let action = self.rebuild(action, slots);
                Static::MapEffect { function, action }
            }
        };
        Value::from_static(value)
    }

    fn rebuild_environment(&mut self, code: Code, keys: &[Key], slots: &mut Slots) -> Environment {
        let free = self.lowerer.free_locals(code);
        self.rebuild_locals(&free, keys, slots)
    }

    fn rebuild_locals(
        &mut self,
        locals: &[LocalId],
        keys: &[Key],
        slots: &mut Slots,
    ) -> Environment {
        let mut environment = empty_environment();
        for (&local, key) in locals.iter().zip(keys) {
            let group = match key {
                Key::Group { group, built, environment: group_keys } => {
                    let locals = self.lowerer.group_locals(group);
                    let parent = self.rebuild_locals(&locals, group_keys, slots);
                    let count = group.computed.len();
                    let computed = slots.variables.by_ref().take(count).collect();
                    let scope = GroupScope { group: group.clone(), parent, computed };
                    let node = Rc::new(EnvironmentNode::Group(scope));
                    for &expression in built {
                        let variable = slots.variables.next().unwrap_or_else(|| {
                            unreachable!("invariant violated: a key has more slots than its values")
                        });
                        let origin = Origin { group: Rc::clone(&node), expression };
                        self.remember_record(&origin, variable);
                    }
                    slots.groups.push(Rc::clone(&node));
                    Some(node)
                }
                Key::Sibling { group } => Some(Rc::clone(&slots.groups[*group as usize])),
                _ => None,
            };
            if let Some(group) = group {
                environment =
                    Rc::new(EnvironmentNode::Member { local, group, parent: environment });
                continue;
            }

            let value = self.rebuild(key, slots);
            environment = bind(&environment, local, value);
        }
        environment
    }

    pub(crate) fn natural_type(&self, value: &Value) -> Type {
        match value {
            Value::Dynamic(_, variable_type) => *variable_type,
            Value::Static(inner) => match &**inner {
                Static::Integer(_) => Type::Int,
                Static::Number(_) => Type::Number,
                Static::Boolean(_) => Type::Boolean,
                Static::Char(_) => Type::Char,
                Static::Unit | Static::Caf(_) => Type::Uniform,
                _ => Type::Heap,
            },
        }
    }
}
