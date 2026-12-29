mod apply;
mod branch;
mod emit;
mod evaluate;
mod primitive;
mod quote;

use std::cell::{Cell, RefCell};
use std::collections::hash_map::Entry;
use std::rc::Rc;
use std::sync::Arc;

use building_types::QueryError;
use files::FileId;
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

use crate::optimize::{EffectPosition, ExpressionVisitation, for_each_evaluated_child, local_uses};
use crate::tree::{
    BinaryOperator, Declaration, DeclarationKind, EffectExpression, ExpressionId, ExpressionKind,
    Field, FieldIdentity, Global, GlobalId, InstanceIdentity, Literal, LocalId, Module, Origin,
    Parameter, PatternId, PrimitiveType, Representation, Storage, SynthesizedEvidence,
    UnaryOperator,
};

use super::known::KnownTerm;
use super::{Context, ConversionResult};

use self::branch::Match;
use self::emit::emit;

type SharedValue = Rc<Value>;

#[derive(Clone, Default)]
struct Environment {
    module: Option<Arc<Module>>,
    bindings: Vec<(LocalId, SharedValue)>,
    unfolded: bool,
}

impl Environment {
    fn nested(&self, additional: usize) -> Environment {
        let mut bindings = Vec::with_capacity(self.bindings.len() + additional);
        bindings.extend_from_slice(&self.bindings);

        Environment { module: self.module.clone(), bindings, unfolded: self.unfolded }
    }
}

#[derive(Clone)]
struct LocalBinding {
    parameter: Parameter,
    value: SharedValue,
    origin: Option<Origin>,
}

enum Value {
    Original(ExpressionId),
    Global(Global),
    Local(Parameter, Option<Origin>),
    Literal(Literal, Option<Origin>),
    Evidence(SynthesizedEvidence),
    Trivial,
    Closure(Environment, Arc<[PatternId]>, usize, ExpressionId, Lambda),
    Lambda(Vec<Parameter>, SharedValue, Lambda),
    Let(LocalBinding, SharedValue),
    LetPattern(PatternId, Parameter, ExpressionId, Option<Origin>),
    Recursive(LocalBinding, SharedValue),
    Call {
        function: SharedValue,
        arguments: Vec<SharedValue>,
        uncurried: bool,
        synthetic: bool,
        origin: Option<Origin>,
    },
    Record(Vec<(Field, SharedValue)>),
    Array(Vec<SharedValue>),
    Construct(Global, Vec<SharedValue>),
    Project(SharedValue, Field),
    Index(SharedValue, SharedValue),
    Unary(UnaryOperator, SharedValue),
    Binary(BinaryOperator, SharedValue, SharedValue),
    Branch(SharedValue, SharedValue, SharedValue),
    Case(Vec<SharedValue>, Vec<(Vec<Match>, SharedValue, Option<Origin>)>),
    Pure(SharedValue),
    Void(Option<SharedValue>, Option<Origin>),
    BindWith(SharedValue, SharedValue, Option<Origin>),
    Bind(SharedValue, Parameter, SharedValue, Option<Origin>),
    EffectCall(SharedValue, Vec<SharedValue>, Option<Origin>),
    Getter(Field),
    Reflect(Literal),
    Primitive(BinaryOperator),
    Saved(SharedValue, SharedValue),
}

impl Value {
    fn dictionary(&self) -> Option<&[(Field, SharedValue)]> {
        let Value::Record(fields) = self else { return None };
        let member =
            fields.iter().any(|(field, _)| matches!(field.identity, FieldIdentity::Member(..)));
        member.then_some(fields)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Lambda {
    Curried,
    Implicit,
    Uncurried,
}

fn file(id: GlobalId) -> FileId {
    match id {
        GlobalId::Term(file, _)
        | GlobalId::Generated(file, _)
        | GlobalId::Instance(
            InstanceIdentity::Declared(file, _) | InstanceIdentity::Derived(file, _),
        ) => file,
    }
}

struct Definitions<'a> {
    local: &'a [Declaration],
    directives: &'a FxHashMap<GlobalId, usize>,
    closure_uses: &'a FxHashMap<GlobalId, usize>,
    modules: RefCell<FxHashMap<FileId, Option<Arc<Module>>>>,
    indices: RefCell<FxHashMap<GlobalId, usize>>,
    foreign: RefCell<FxHashSet<GlobalId>>,
    error: RefCell<Option<QueryError>>,
}

struct Evaluator<'a, 'c, Q> {
    context: &'a Context<'c, Q>,
    definitions: &'a Definitions<'a>,

    next: Cell<u32>,
    fuel: Cell<usize>,
    depth: Cell<usize>,
    call_origin: Cell<Option<Origin>>,
    forced: Cell<bool>,
    reductions: Cell<usize>,
    callbacks: Cell<usize>,
    recursive_worker: bool,
    reify_method: bool,
    ordering: Option<(GlobalId, PrimitiveType)>,
    expand_matches: bool,
    expanded_match: Cell<bool>,
    simplified_match: Cell<bool>,

    active: &'a RefCell<FxHashSet<GlobalId>>,
    level: Cell<usize>,
    shared: &'a RefCell<FxHashMap<*const Value, (SharedValue, usize)>>,
    uses: &'a RefCell<FxHashMap<LocalId, usize>>,
}

pub fn normalize<Q>(
    context: &mut Context<'_, Q>,
    declarations: &[Declaration],
    directives: &FxHashMap<GlobalId, usize>,
    closure_uses: &FxHashMap<GlobalId, usize>,
) -> ConversionResult<FxHashSet<GlobalId>>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    let indices =
        declarations.iter().enumerate().map(|(index, declaration)| (declaration.global.id, index));

    let definitions = Definitions {
        local: declarations,
        directives,
        closure_uses,
        indices: RefCell::new(indices.collect()),
        foreign: RefCell::default(),
        modules: RefCell::default(),
        error: RefCell::default(),
    };

    let worker = |id: ExpressionId, storage: &Storage| {
        matches!(
            storage[id].kind,
            ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. }
        )
    };

    let mut pending = Vec::new();
    for declaration in declarations {
        if let DeclarationKind::Value(root) = declaration.kind
            && (declaration.recursive_group.is_none() || worker(root, &context.storage))
        {
            let id = declaration.global.id;
            let generated =
                (!declaration.exported && matches!(id, GlobalId::Generated(..))).then_some(id);
            let recursive = declaration.recursive_group.is_some();
            pending.push((root, 0, generated, EffectPosition::Constructed, recursive));
        }
    }

    let original_count = context.storage.expression_count();
    let mut visited = ExpressionVisitation::default();
    visited.reset();

    let active = RefCell::default();
    let shared = RefCell::default();
    let uses = RefCell::default();
    let mut captures = Vec::new();

    while let Some((id, mut round, generated, position, recursive_worker)) = pending.pop() {
        if !visited.insert(&context.storage, id) {
            continue;
        }

        if let ExpressionKind::Let { recursive: true, bindings, .. } = &context.storage[id].kind
            && !bindings.iter().all(|binding| worker(binding.expression, &context.storage))
        {
            continue;
        }

        while round < 4 {
            let storage = &context.storage;
            let local = |id: ExpressionId| matches!(storage[id].kind, ExpressionKind::Local { .. });
            let candidate = match &storage[id].kind {
                ExpressionKind::Application { function, arguments, .. }
                | ExpressionKind::UncurriedApplication { function, arguments, .. } => {
                    !local(*function) || !arguments.iter().copied().all(local)
                }
                ExpressionKind::Project { record, .. } => !local(*record),
                ExpressionKind::Binary { left, right, .. } => !local(*left) || !local(*right),
                ExpressionKind::Unary { value, .. } => !local(*value),
                ExpressionKind::Index { .. }
                | ExpressionKind::Case { .. }
                | ExpressionKind::Guarded { .. }
                | ExpressionKind::IfThenElse { .. }
                | ExpressionKind::Let { recursive: false, .. }
                | ExpressionKind::LetPattern { .. }
                | ExpressionKind::Effect { effect: EffectExpression::Bind { .. } } => true,
                _ => false,
            };

            if !candidate {
                break;
            }

            let new_evaluator = |expand_matches| Evaluator {
                context,
                definitions: &definitions,

                next: Cell::new(context.next_local),
                fuel: Cell::new(4096),
                depth: Cell::new(0),
                call_origin: Cell::new(None),
                forced: Cell::new(false),
                reductions: Cell::new(0),
                callbacks: Cell::new(0),
                recursive_worker,
                reify_method: false,
                ordering: None,
                expand_matches,
                expanded_match: Cell::new(false),
                simplified_match: Cell::new(false),

                active: &active,
                level: Cell::new(0),
                shared: &shared,
                uses: &uses,
            };

            let mut evaluator = new_evaluator(true);
            let mut normal = evaluator.normal_form(id, round == 0, generated, position);

            if normal.is_none() && evaluator.expanded_match.get() {
                evaluator = new_evaluator(false);
                normal = evaluator.normal_form(id, round == 0, generated, position);
            }

            if let Some(error) = definitions.error.take() {
                return Err(error.into());
            }

            let Some(normal) = normal else { break };
            context.next_local = evaluator.next.get();

            let origin = context.storage[id].origin;
            let replacement = context.with_origin(origin, |ctx| emit(ctx, &normal))?;
            context.storage.replace_expression(id, replacement);
            round += 1;
        }

        let kind = &context.storage[id].kind;
        if let ExpressionKind::Let { recursive: false, bindings, body } = kind
            && let [binding] = bindings.as_ref()
        {
            captures.push((id, binding.expression, *body, binding.parameter.id));
        }

        let position = match kind {
            ExpressionKind::Effect { .. } => EffectPosition::Executed,
            _ => position,
        };
        let recursive_binding = match kind {
            ExpressionKind::Let { recursive: true, body, .. } => Some(*body),
            _ => None,
        };

        for_each_evaluated_child(kind, position, |child, evaluation| {
            let original = (child.into_raw().into_u32() as usize) < original_count;
            pending.push((
                child,
                if original { 0 } else { round },
                None,
                evaluation.effect_position,
                recursive_worker || recursive_binding.is_some_and(|body| child != body),
            ));
        });
    }

    let storage = &mut context.storage;
    for (id, value, bind, local) in captures.into_iter().rev() {
        if !matches!(storage[value].kind, ExpressionKind::Effect { .. }) {
            continue;
        }

        let mut first = bind;
        while let ExpressionKind::Effect { effect: EffectExpression::Bind { action, .. } } =
            storage[first].kind
        {
            first = action;
        }

        if first != bind
            && matches!(&storage[first].kind, ExpressionKind::Local { parameter } if parameter.id == local)
            && local_uses(storage, bind, local) == 1
        {
            storage.replace_expression(first, value);
            storage.replace_expression(id, bind);
        }
    }

    Ok(definitions.foreign.into_inner())
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    fn storage<'a>(&'a self, environment: &'a Environment) -> &'a Storage {
        environment.module.as_ref().map_or(&self.context.storage, |module| &module.storage)
    }

    fn tick(&self) -> Option<()> {
        self.fuel.set(self.fuel.get().checked_sub(1)?);
        Some(())
    }

    fn reduce(&self, value: SharedValue) -> SharedValue {
        self.reductions.set(self.reductions.get() + 1);
        value
    }

    fn fresh(&self, name: SmolStr, representation: Representation) -> Option<Parameter> {
        let id = self.next.get();
        self.next.set(id.checked_add(1)?);
        Some(Parameter { id: LocalId(id), name, representation })
    }

    fn module(&self, id: FileId) -> Option<Arc<Module>> {
        if let Some(module) = self.definitions.modules.borrow().get(&id) {
            return module.clone();
        }

        if self.context.module_is_virtual(id) {
            return None;
        }

        let module = match self.context.queries.functional(id) {
            Ok(module) => module.ok(),
            Err(error) => {
                self.definitions.error.replace(Some(error));
                return None;
            }
        };

        if let Some(module) = &module {
            let indices = module
                .declarations
                .iter()
                .enumerate()
                .map(|(index, declaration)| (declaration.global.id, index));
            self.definitions.indices.borrow_mut().extend(indices);
        }

        self.definitions.modules.borrow_mut().insert(id, module.clone());

        module
    }

    fn definition(&self, global: &Global, arity: usize) -> Option<(Environment, ExpressionId)> {
        let id = global.id;
        let module =
            if file(id) == self.context.file_id { None } else { Some(self.module(file(id))?) };
        let declarations =
            module.as_ref().map_or(self.definitions.local, |module| module.declarations.as_ref());
        let index = *self.definitions.indices.borrow().get(&id)?;
        let declaration = declarations.get(index)?;

        if declaration.recursive_group.is_some() {
            return None;
        }

        let DeclarationKind::Value(root) = declaration.kind else { return None };
        let directives =
            module.as_ref().map_or(self.definitions.directives, |module| &module.directives);

        if let Some(minimum) = directives.get(&id) {
            if arity < *minimum {
                return None;
            }

            self.forced.set(true);
        }

        Some((Environment { module, bindings: vec![], unfolded: true }, root))
    }

    fn unfold(&self, global: &Global, arity: usize) -> Option<SharedValue> {
        let (environment, root) = self.definition(global, arity)?;
        let storage = self.storage(&environment);

        if let ExpressionKind::Application { function, arguments, .. } = &storage[root].kind
            && let ExpressionKind::Global { global: head } = &storage[*function].kind
            && let GlobalId::Term(file, term) = head.id
            && let Some(
                KnownTerm::DataFunctionUncurriedRunFn(n)
                | KnownTerm::ControlMonadSTUncurriedRunSTFn(n)
                | KnownTerm::EffectUncurriedRunEffectFn(n),
            ) = self.context.functional_core.known_terms.get(&(file, term))
            && *n == arity
            && let [argument] = arguments.as_ref()
            && let ExpressionKind::Global { global: target } = &storage[*argument].kind
        {
            return Some(Rc::new(Value::Call {
                function: Rc::new(Value::Global(Global::clone(head))),
                arguments: vec![Rc::new(Value::Global(Global::clone(target)))],
                uncurried: false,
                synthetic: false,
                origin: self.call_origin.get(),
            }));
        }

        let result = match storage[root].kind {
            ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Literal { .. }
            | ExpressionKind::Global { .. } => self.evaluate(&environment, root)?,
            ref kind
                if matches!(global.id, GlobalId::Generated(..))
                    || matches!(
                        kind,
                        ExpressionKind::Record { .. } | ExpressionKind::Construct { .. }
                    ) =>
            {
                if !self.active.borrow_mut().insert(global.id) {
                    return None;
                }
                let result = self.evaluate(&environment, root);
                self.active.borrow_mut().remove(&global.id);
                result?
            }
            _ => return None,
        };

        if !self.stable(&result) {
            return None;
        }

        self.protect(&result, usize::MAX)?;

        Some(result)
    }

    fn protect(&self, value: &SharedValue, level: usize) -> Option<()> {
        if !matches!(
            value.as_ref(),
            Value::Saved(..)
                | Value::Closure(..)
                | Value::Construct(..)
                | Value::Array(_)
                | Value::Record(_)
                | Value::Trivial
                | Value::Evidence(_)
        ) {
            return Some(());
        }

        self.tick()?;
        let mut shared = self.shared.borrow_mut();
        let Entry::Vacant(entry) = shared.entry(Rc::as_ptr(value)) else {
            return Some(());
        };
        entry.insert((Rc::clone(value), level));
        drop(shared);

        match value.as_ref() {
            Value::Record(fields) => {
                for (_, item) in fields {
                    self.protect(item, level)?;
                }
            }
            Value::Construct(_, arguments) | Value::Array(arguments) => {
                for item in arguments {
                    self.protect(item, level)?;
                }
            }
            Value::Saved(_, inner) => self.protect(inner, usize::MAX)?,
            _ => (),
        }

        Some(())
    }

    fn stable(&self, value: &SharedValue) -> bool {
        let shared = || self.shared.borrow().contains_key(&Rc::as_ptr(value));
        match value.as_ref() {
            Value::Literal(..)
            | Value::Local(..)
            | Value::Closure(..)
            | Value::Evidence(_)
            | Value::Trivial
            | Value::Reflect(_)
            | Value::Void(None, _)
            | Value::Primitive(_)
            | Value::Getter(_) => true,
            Value::Global(global) => {
                file(global.id) != self.context.file_id
                    || self
                        .definitions
                        .indices
                        .borrow()
                        .get(&global.id)
                        .and_then(|&index| self.definitions.local.get(index))
                        .is_some_and(|declaration| declaration.recursive_group.is_none())
            }
            Value::Saved(_, _) => true,
            Value::Record(fields) => shared() || fields.iter().all(|(_, value)| self.stable(value)),
            Value::Construct(_, arguments) | Value::Array(arguments) => {
                shared() || arguments.iter().all(|value| self.stable(value))
            }
            _ => false,
        }
    }

    fn strict(
        &self,
        mut value: SharedValue,
        name: &str,
        representation: Representation,
        origin: Option<Origin>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<SharedValue> {
        while let Value::Let(binding, body) = value.as_ref() {
            lets.push(LocalBinding::clone(binding));
            value = Rc::clone(body);
        }

        if self.stable(&value) {
            self.protect(&value, self.level.get())?;
            return Some(value);
        }

        if let Some(fields) = value.dictionary() {
            let members = fields.iter().map(|(field, value)| {
                let member = self.strict(
                    Rc::clone(value),
                    &field.name,
                    Representation::Uniform,
                    origin,
                    lets,
                )?;
                Some((Field::clone(field), member))
            });
            let dictionary = Rc::new(Value::Record(members.collect::<Option<_>>()?));
            self.protect(&dictionary, self.level.get())?;
            return Some(dictionary);
        }

        let parameter = self.fresh(name.into(), representation)?;
        lets.push(LocalBinding { parameter: Parameter::clone(&parameter), value, origin });

        Some(Rc::new(Value::Local(parameter, None)))
    }

    fn wrap(&self, lets: Vec<LocalBinding>, body: SharedValue) -> SharedValue {
        lets.into_iter().rev().fold(body, |body, binding| Rc::new(Value::Let(binding, body)))
    }
}
