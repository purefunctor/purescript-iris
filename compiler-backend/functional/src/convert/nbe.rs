mod branch;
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

use crate::optimize::{
    EffectPosition, ExpressionVisitation, for_each_evaluated_child, for_each_expression_child,
};
use crate::tree::*;

use super::known::KnownTerm;
use super::{Context, ConversionResult};

use self::branch::Match;

type V = Rc<Value>;

#[derive(Clone, Default)]
struct Env {
    module: Option<Arc<Module>>,
    bindings: Vec<(LocalId, V)>,
    unfolded: bool,
}

impl Env {
    fn nested(&self, additional: usize) -> Env {
        let mut bindings = Vec::with_capacity(self.bindings.len() + additional);
        bindings.extend_from_slice(&self.bindings);
        Env { module: self.module.clone(), bindings, unfolded: self.unfolded }
    }
}

#[derive(Clone)]
struct LocalBinding {
    parameter: Parameter,
    value: V,
    origin: Option<Origin>,
}

enum Value {
    Original(ExpressionId),
    Global(Global),
    Local(Parameter, Option<Origin>),
    Literal(Literal, Option<Origin>),
    Evidence(SynthesizedEvidence),
    Trivial,
    Closure(Env, Arc<[PatternId]>, usize, ExpressionId, Lambda),
    Lambda(Vec<Parameter>, V, Lambda),
    Let(LocalBinding, V),
    LetPattern(PatternId, Parameter, ExpressionId, Option<Origin>),
    Recursive(LocalBinding, V),
    Call(V, Vec<V>, bool, bool, Option<Origin>),
    Record(Vec<(Field, V)>),
    Array(Vec<V>),
    Construct(Global, Vec<V>),
    Project(V, Field),
    Index(V, V),
    Unary(UnaryOperator, V),
    Binary(BinaryOperator, V, V),
    Branch(V, V, V),
    Case(Vec<V>, Vec<(Vec<Match>, V, Option<Origin>)>),
    Pure(V),
    Void(Option<V>, Option<Origin>),
    BindWith(V, V, Option<Origin>),
    Bind(V, Parameter, V, Option<Origin>),
    EffectCall(V, Vec<V>, Option<Origin>),
    Getter(Field),
    Reflect(Literal),
    Primitive(BinaryOperator),
    Saved(V, V),
}

impl Value {
    fn dictionary(&self) -> Option<&[(Field, V)]> {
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
    modules: RefCell<FxHashMap<FileId, Option<Arc<Module>>>>,
    indices: RefCell<FxHashMap<GlobalId, usize>>,
    foreign: RefCell<FxHashSet<GlobalId>>,
    error: RefCell<Option<QueryError>>,
}

struct Eval<'a, 'c, Q> {
    context: &'a Context<'c, Q>,
    defs: &'a Definitions<'a>,

    next: Cell<u32>,
    fuel: Cell<usize>,
    depth: Cell<usize>,
    call_origin: Cell<Option<Origin>>,
    forced: Cell<bool>,
    reductions: Cell<usize>,
    callbacks: Cell<usize>,
    reify_method: bool,
    expand_matches: bool,
    expanded_match: Cell<bool>,
    simplified_match: Cell<bool>,

    active: &'a RefCell<FxHashSet<GlobalId>>,
    level: Cell<usize>,
    shared: &'a RefCell<FxHashMap<*const Value, (V, usize)>>,
    uses: &'a RefCell<FxHashMap<LocalId, usize>>,
}

pub(super) fn normalize<Q>(
    context: &mut Context<'_, Q>,
    declarations: &[Declaration],
    directives: &FxHashMap<GlobalId, usize>,
) -> ConversionResult<FxHashSet<GlobalId>>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    let indices = declarations.iter().enumerate().map(|(i, d)| (d.global.id, i)).collect();
    let defs = Definitions {
        local: declarations,
        directives,
        indices: RefCell::new(indices),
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
            pending.push((root, 0, generated, EffectPosition::Constructed));
        }
    }

    let original_count = context.storage.expression_count();
    let mut visited = ExpressionVisitation::default();
    visited.reset();

    let active = RefCell::default();
    let shared = RefCell::default();
    let uses = RefCell::default();
    let mut captures = Vec::new();

    while let Some((id, mut round, generated, position)) = pending.pop() {
        if !visited.insert(&context.storage, id) {
            continue;
        }

        if let ExpressionKind::Let { recursive: true, bindings, .. } = &context.storage[id].kind
            && !bindings.iter().all(|b| worker(b.expression, &context.storage))
        {
            continue;
        }

        while round < 4 {
            use ExpressionKind as E;

            let storage = &context.storage;
            let local = |id: ExpressionId| matches!(storage[id].kind, E::Local { .. });
            let candidate = match &storage[id].kind {
                E::Application { function, arguments, .. }
                | E::UncurriedApplication { function, arguments, .. } => {
                    !local(*function) || !arguments.iter().copied().all(local)
                }
                E::Project { record, .. } => !local(*record),
                E::Binary { left, right, .. } => !local(*left) || !local(*right),
                E::Unary { value, .. } => !local(*value),
                E::Index { .. }
                | E::Case { .. }
                | E::Guarded { .. }
                | E::IfThenElse { .. }
                | E::Let { recursive: false, .. }
                | E::LetPattern { .. }
                | E::Effect { effect: EffectExpression::Bind { .. } } => true,
                _ => false,
            };

            if !candidate {
                break;
            }

            let evaluator = |expand_matches| Eval {
                context,
                defs: &defs,

                next: Cell::new(context.next_local),
                fuel: Cell::new(4096),
                depth: Cell::new(0),
                call_origin: Cell::new(None),
                forced: Cell::new(false),
                reductions: Cell::new(0),
                callbacks: Cell::new(0),
                reify_method: false,
                expand_matches,
                expanded_match: Cell::new(false),
                simplified_match: Cell::new(false),

                active: &active,
                level: Cell::new(0),
                shared: &shared,
                uses: &uses,
            };

            let mut eval = evaluator(true);
            let mut normal = eval.normal_form(id, round == 0, generated, position);
            if normal.is_none() && eval.expanded_match.get() {
                eval = evaluator(false);
                normal = eval.normal_form(id, round == 0, generated, position);
            }

            if let Some(error) = defs.error.take() {
                return Err(error.into());
            }
            let Some(normal) = normal else { break };

            context.next_local = eval.next.get();
            let origin = context.storage[id].origin;
            let replacement = context.with_origin(origin, |ctx| quote::emit(ctx, &normal))?;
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
        for_each_evaluated_child(kind, position, |child, evaluation| {
            let original = (child.into_raw().into_u32() as usize) < original_count;
            pending.push((
                child,
                if original { 0 } else { round },
                None,
                evaluation.effect_position,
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
            && crate::optimize::local_uses(storage, bind, local) == 1
        {
            storage.replace_expression(first, value);
            storage.replace_expression(id, bind);
        }
    }

    Ok(defs.foreign.into_inner())
}

impl<Q> Eval<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    fn storage<'a>(&'a self, env: &'a Env) -> &'a Storage {
        env.module.as_ref().map_or(&self.context.storage, |m| &m.storage)
    }

    fn tick(&self) -> Option<()> {
        self.fuel.set(self.fuel.get().checked_sub(1)?);
        Some(())
    }

    fn reduce(&self, value: V) -> V {
        self.reductions.set(self.reductions.get() + 1);
        value
    }

    fn fresh(&self, name: SmolStr, representation: Representation) -> Option<Parameter> {
        let id = self.next.get();
        self.next.set(id.checked_add(1)?);
        Some(Parameter { id: LocalId(id), name, representation })
    }

    fn module(&self, id: FileId) -> Option<Arc<Module>> {
        if let Some(module) = self.defs.modules.borrow().get(&id) {
            return module.clone();
        }
        if self.context.module_is_virtual(id) {
            return None;
        }

        let module = match self.context.queries.functional(id) {
            Ok(module) => module.ok(),
            Err(error) => {
                self.defs.error.replace(Some(error));
                return None;
            }
        };

        if let Some(module) = &module {
            self.defs
                .indices
                .borrow_mut()
                .extend(module.declarations.iter().enumerate().map(|(i, d)| (d.global.id, i)));
        }
        self.defs.modules.borrow_mut().insert(id, module.clone());
        module
    }

    fn definition(&self, global: &Global, arity: usize) -> Option<(Env, ExpressionId)> {
        let id = global.id;
        let module =
            if file(id) == self.context.file_id { None } else { Some(self.module(file(id))?) };
        let declarations = module.as_ref().map_or(self.defs.local, |m| m.declarations.as_ref());
        let decl = &declarations[*self.defs.indices.borrow().get(&id)?];
        if decl.recursive_group.is_some() {
            return None;
        }
        let DeclarationKind::Value(root) = decl.kind else { return None };

        let directives = module.as_ref().map_or(self.defs.directives, |m| &m.directives);
        if let Some(min) = directives.get(&id) {
            if arity < *min {
                return None;
            }
            self.forced.set(true);
        }

        Some((Env { module, bindings: vec![], unfolded: true }, root))
    }

    fn unfold(&self, global: &Global, arity: usize) -> Option<V> {
        let (env, root) = self.definition(global, arity)?;
        let storage = self.storage(&env);

        if let ExpressionKind::Application { function, arguments, .. } = &storage[root].kind
            && let ExpressionKind::Global { global: head } = &storage[*function].kind
            && let GlobalId::Term(file, term) = head.id
            && let Some(
                KnownTerm::DataFunctionUncurriedRunFn(n)
                | KnownTerm::ControlMonadSTUncurriedRunSTFn(n)
                | KnownTerm::EffectUncurriedRunEffectFn(n),
            ) = self.context.functional_core.known_terms.get(&(file, term))
            && *n == arity
            && let [arg] = arguments.as_ref()
            && let ExpressionKind::Global { global: target } = &storage[*arg].kind
        {
            return Some(Rc::new(Value::Call(
                Rc::new(Value::Global(head.clone())),
                vec![Rc::new(Value::Global(target.clone()))],
                false,
                false,
                self.call_origin.get(),
            )));
        }

        let result = match storage[root].kind {
            ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Literal { .. }
            | ExpressionKind::Global { .. } => self.eval(&env, root)?,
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
                let result = self.eval(&env, root);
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

    fn protect(&self, v: &V, level: usize) -> Option<()> {
        if !matches!(
            v.as_ref(),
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
        let Entry::Vacant(entry) = shared.entry(Rc::as_ptr(v)) else {
            return Some(());
        };
        entry.insert((v.clone(), level));
        drop(shared);

        match v.as_ref() {
            Value::Record(fields) => {
                for (_, item) in fields {
                    self.protect(item, level)?;
                }
            }
            Value::Construct(_, args) | Value::Array(args) => {
                for item in args {
                    self.protect(item, level)?;
                }
            }
            Value::Saved(_, inner) => self.protect(inner, usize::MAX)?,
            _ => (),
        }
        Some(())
    }

    fn stable(&self, v: &V) -> bool {
        let shared = || self.shared.borrow().contains_key(&Rc::as_ptr(v));
        match v.as_ref() {
            Value::Literal(..)
            | Value::Local(..)
            | Value::Closure(..)
            | Value::Evidence(_)
            | Value::Trivial
            | Value::Reflect(_)
            | Value::Void(None, _)
            | Value::Primitive(_)
            | Value::Getter(_) => true,
            Value::Global(g) => {
                file(g.id) != self.context.file_id
                    || self
                        .defs
                        .indices
                        .borrow()
                        .get(&g.id)
                        .is_some_and(|i| self.defs.local[*i].recursive_group.is_none())
            }
            Value::Saved(_, _) => true,
            Value::Record(fields) => shared() || fields.iter().all(|(_, v)| self.stable(v)),
            Value::Construct(_, args) | Value::Array(args) => {
                shared() || args.iter().all(|v| self.stable(v))
            }
            _ => false,
        }
    }

    fn strict(
        &self,
        mut v: V,
        name: &str,
        repr: Representation,
        origin: Option<Origin>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<V> {
        while let Value::Let(binding, body) = v.as_ref() {
            lets.push(binding.clone());
            v = body.clone();
        }

        if self.stable(&v) {
            self.protect(&v, self.level.get())?;
            return Some(v);
        }

        if let Some(fields) = v.dictionary() {
            let members = fields.iter().map(|(field, value)| {
                let member =
                    self.strict(value.clone(), &field.name, Representation::Uniform, origin, lets)?;
                Some((field.clone(), member))
            });
            let dictionary = Rc::new(Value::Record(members.collect::<Option<_>>()?));
            self.protect(&dictionary, self.level.get())?;
            return Some(dictionary);
        }

        let p = self.fresh(name.into(), repr)?;
        lets.push(LocalBinding { parameter: p.clone(), value: v, origin });
        Some(Rc::new(Value::Local(p, None)))
    }

    fn wrap(&self, lets: Vec<LocalBinding>, body: V) -> V {
        lets.into_iter().rev().fold(body, |body, binding| Rc::new(Value::Let(binding, body)))
    }

    fn eval(&self, env: &Env, id: ExpressionId) -> Option<V> {
        self.tick()?;
        let depth = self.depth.get();
        if depth >= 48 {
            return None;
        }

        self.depth.set(depth + 1);
        let result = self.expression(env, id);
        self.depth.set(depth);
        result
    }

    fn local_origin(&self, env: &Env, origin: Option<Origin>) -> Option<Origin> {
        let enclosing = self.call_origin.get();
        if env.module.is_some() || (env.unfolded && enclosing.is_some()) {
            return enclosing;
        }

        origin.or(enclosing)
    }

    fn expression(&self, env: &Env, id: ExpressionId) -> Option<V> {
        use ExpressionKind as E;

        let storage = self.storage(env);
        let input = env.module.is_none() && env.bindings.is_empty();
        let expression = &storage[id].kind;

        let term = match expression {
            E::Global { global } => Value::Global(global.clone()),
            E::Local { parameter } => {
                if let Some((_, v)) =
                    env.bindings.iter().rev().find(|(key, _)| *key == parameter.id)
                {
                    if let Value::Local(local, None) = v.as_ref()
                        && env.module.is_none()
                        && !env.unfolded
                    {
                        return Some(Rc::new(Value::Local(local.clone(), storage[id].origin)));
                    }

                    return Some(v.clone());
                }

                if env.module.is_some() {
                    return None;
                }

                Value::Local(parameter.clone(), self.local_origin(env, storage[id].origin))
            }
            E::Literal { literal: Literal::Integer(i) } if i32::try_from(*i).is_err() => {
                return None;
            }
            E::Literal { literal } => {
                Value::Literal(literal.clone(), self.local_origin(env, storage[id].origin))
            }
            E::TrivialEvidence => Value::Trivial,
            E::SynthesizedEvidence { evidence } => Value::Evidence(evidence.clone()),
            E::Abstraction { parameters, body, implicit } => Value::Closure(
                env.clone(),
                parameters.clone(),
                0,
                *body,
                if *implicit { Lambda::Implicit } else { Lambda::Curried },
            ),
            E::UncurriedAbstraction { parameters, body } => {
                Value::Closure(env.clone(), parameters.clone(), 0, *body, Lambda::Uncurried)
            }
            E::Application { synthetic, .. } | E::UncurriedApplication { synthetic, .. } => {
                let mut head = id;
                let mut args = [id; 16];
                let mut start = args.len();
                let uncurried = matches!(expression, E::UncurriedApplication { .. });
                while let E::Application { function, arguments, .. }
                | E::UncurriedApplication { function, arguments, .. } = &storage[head].kind
                {
                    if arguments.len() > start
                        || matches!(storage[head].kind, E::UncurriedApplication { .. }) != uncurried
                    {
                        break;
                    }

                    self.tick()?;
                    let end = start;
                    start -= arguments.len();
                    args[start..end].copy_from_slice(arguments);
                    head = *function;
                    if uncurried {
                        break;
                    }
                }
                if head == id {
                    return None;
                }

                let f = self.eval(env, head)?;
                let mut values = Vec::with_capacity(args.len() - start);
                for &a in &args[start..] {
                    let arg = if input { self.argument(env, a)? } else { self.eval(env, a)? };
                    values.push(arg);
                }

                let enclosing =
                    self.call_origin.replace(self.local_origin(env, storage[id].origin));
                let result = self.apply(f, values, uncurried, *synthetic);
                self.call_origin.set(enclosing);
                return result;
            }
            E::Project { record, field } => return self.project(self.eval(env, *record)?, field),
            E::Record { fields } => {
                let fields =
                    fields.iter().map(|f| Some((f.field.clone(), self.eval(env, f.expression)?)));
                Value::Record(fields.collect::<Option<_>>()?)
            }
            E::Construct { constructor, arguments } => {
                let args =
                    arguments.iter().map(|arg| self.eval(env, *arg)).collect::<Option<_>>()?;
                Value::Construct(storage.constructor_global(*constructor).clone(), args)
            }
            E::Array { elements } => Value::Array(
                elements.iter().map(|arg| self.eval(env, *arg)).collect::<Option<_>>()?,
            ),
            E::ArrayConcatenation { elements } => {
                let mut items = Vec::new();
                for element in elements.iter() {
                    let item = self.eval(env, element.expression())?;
                    match element {
                        ArrayElement::Value(_) => items.push(item),
                        ArrayElement::Spread(_) => {
                            let Value::Array(values) = item.as_ref() else { return None };
                            items.extend(values.iter().cloned());
                        }
                    }
                }
                return Some(self.reduce(Rc::new(Value::Array(items))));
            }
            E::RecordUpdate { record, updates } => {
                let record = self.eval(env, *record)?;
                let Value::Record(fields) = record.as_ref() else { return None };
                if !self.stable(&record) {
                    return None;
                }

                let mut fields = fields.clone();
                for update in updates.iter() {
                    let RecordUpdate::Leaf { field, expression } = update else { return None };
                    let value = self.eval(env, *expression)?;
                    if !self.stable(&value) {
                        return None;
                    }

                    let (_, old) =
                        fields.iter_mut().rev().find(|(f, _)| f.identity == field.identity)?;
                    *old = value;
                }
                return Some(self.reduce(Rc::new(Value::Record(fields))));
            }
            E::Index { value, index } => {
                let array = self.eval(env, *value)?;
                let index = self.eval(env, *index)?;
                if let (Value::Array(values), Value::Literal(Literal::Integer(i), _)) =
                    (array.as_ref(), index.as_ref())
                    && self.stable(&array)
                    && let Some(element) = values.get(*i as usize)
                {
                    return Some(self.reduce(element.clone()));
                }
                Value::Index(array, index)
            }
            E::Binary { operator, left, right } => {
                let left = self.eval(env, *left)?;
                if matches!(
                    (operator, left.as_ref()),
                    (BinaryOperator::BooleanAnd, Value::Literal(Literal::Boolean(false), _))
                        | (BinaryOperator::BooleanOr, Value::Literal(Literal::Boolean(true), _))
                ) {
                    return Some(self.reduce(left));
                }
                return Some(self.binary(*operator, left, self.eval(env, *right)?));
            }
            E::Unary { operator, value } => {
                return Some(self.unary(*operator, self.eval(env, *value)?));
            }
            E::IfThenElse { condition, then, else_ } => {
                let cond = self.eval(env, *condition)?;
                if let Value::Literal(Literal::Boolean(b), _) = cond.as_ref() {
                    let branch = if *b { *then } else { *else_ };
                    return Some(self.reduce(self.eval(env, branch)?));
                }

                let yes = self.eval(env, *then)?;
                let no = self.eval(env, *else_)?;
                match (yes.as_ref(), no.as_ref()) {
                    (
                        Value::Literal(Literal::Boolean(true), _),
                        Value::Literal(Literal::Boolean(false), _),
                    ) => return Some(self.reduce(cond)),
                    (
                        Value::Literal(Literal::Boolean(false), _),
                        Value::Literal(Literal::Boolean(true), _),
                    ) => return Some(self.reduce(self.unary(UnaryOperator::BooleanNot, cond))),
                    _ => Value::Branch(cond, yes, no),
                }
            }
            E::Let { recursive: true, bindings, body } => {
                let [binding] = bindings.as_ref() else { return None };
                if !matches!(
                    storage[binding.expression].kind,
                    E::Abstraction { .. } | E::UncurriedAbstraction { .. }
                ) {
                    return None;
                }

                let callback = env.bindings.iter().any(|(_, value)| {
                    let Value::Saved(_, inner) = value.as_ref() else { return false };
                    matches!(inner.as_ref(), Value::Closure(..))
                });
                if !callback && !self.reify_method {
                    return None;
                }

                let mut inner = env.nested(1);
                for (_, value) in &mut inner.bindings {
                    if let Value::Saved(original, _) = value.as_ref()
                        && let Value::Original(id) = original.as_ref()
                        && matches!(&self.context.storage[*id].kind, E::Construct { arguments, .. } if arguments.is_empty())
                    {
                        *value = original.clone();
                    }
                }

                let parameter = &binding.parameter;
                let worker = self.fresh(parameter.name.clone(), parameter.representation)?;
                inner.bindings.push((parameter.id, Rc::new(Value::Local(worker.clone(), None))));

                let binding = LocalBinding {
                    parameter: worker,
                    value: self.eval(&inner, binding.expression)?,
                    origin: self.local_origin(env, binding.origin),
                };
                Value::Recursive(binding, self.eval(&inner, *body)?)
            }
            E::Let { recursive: false, bindings, body } => {
                let mut inner = env.nested(bindings.len());
                let mut lets = Vec::new();
                for binding in bindings.iter() {
                    let p = &binding.parameter;
                    let v = self.strict(
                        self.eval(&inner, binding.expression)?,
                        &p.name,
                        p.representation,
                        self.local_origin(env, binding.origin),
                        &mut lets,
                    )?;
                    inner.bindings.push((p.id, v));
                }

                let body = self.eval(&inner, *body)?;
                return Some(self.wrap(lets, body));
            }
            E::LetPattern { pattern, value, body } => {
                let mut inner = env.nested(1);
                let mut lets = Vec::new();
                let v = self.strict(
                    self.eval(env, *value)?,
                    "value",
                    Representation::Uniform,
                    self.local_origin(env, storage[id].origin),
                    &mut lets,
                )?;
                if !self.match_pattern(self.storage(env), &mut inner.bindings, *pattern, &v)? {
                    return None;
                }
                return Some(self.reduce(self.wrap(lets, self.eval(&inner, *body)?)));
            }
            E::Case { scrutinees, alternatives } => {
                return self.case(env, scrutinees, alternatives);
            }
            E::Effect { effect: EffectExpression::Pure(v) } => Value::Pure(self.eval(env, *v)?),
            E::Effect { effect: EffectExpression::Bind { action, parameter, body } } => {
                let action = self.eval(env, *action)?;
                let p = self.fresh(parameter.name.clone(), parameter.representation)?;
                let mut inner = env.nested(1);
                inner.bindings.push((parameter.id, Rc::new(Value::Local(p.clone(), None))));

                let level = self.level.get();
                self.level.set(level + 1);
                let result = self.eval(&inner, *body);
                self.level.set(level);

                let result = result?;
                if let Value::Pure(value) = result.as_ref()
                    && let Value::Local(local, _) = value.as_ref()
                    && local.id == p.id
                {
                    return Some(self.reduce(action));
                }
                Value::Bind(action, p, result, self.local_origin(env, storage[id].origin))
            }
            E::Effect {
                effect: EffectExpression::UncurriedApplication { function, arguments },
            } if !input => {
                let f = self.eval(env, *function)?;
                let args = arguments.iter().map(|id| self.eval(env, *id)).collect::<Option<_>>()?;
                Value::EffectCall(f, args, self.local_origin(env, storage[id].origin))
            }
            _ if input => Value::Original(id),
            _ => return None,
        };

        Some(Rc::new(term))
    }

    fn argument(&self, env: &Env, id: ExpressionId) -> Option<V> {
        let kind = &self.storage(env)[id].kind;
        match kind {
            ExpressionKind::Local { .. }
            | ExpressionKind::Global { .. }
            | ExpressionKind::Literal { .. }
            | ExpressionKind::SynthesizedEvidence { .. }
            | ExpressionKind::TrivialEvidence => self.eval(env, id),
            ExpressionKind::Construct { .. }
            | ExpressionKind::Array { .. }
            | ExpressionKind::Record { .. }
            | ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Application { synthetic: true, .. }
            | ExpressionKind::UncurriedApplication { synthetic: true, .. } => {
                let original = Rc::new(Value::Original(id));
                let reductions = self.reductions.get();
                if let Some(v) = self.eval(env, id) {
                    if self.stable(&v) {
                        self.reductions.set(reductions);
                        return Some(Rc::new(Value::Saved(original, v)));
                    }

                    if v.dictionary().is_some() {
                        return Some(v);
                    }
                }

                self.reductions.set(reductions);
                Some(original)
            }
            _ => Some(Rc::new(Value::Original(id))),
        }
    }

    fn match_pattern(
        &self,
        storage: &Storage,
        bindings: &mut Vec<(LocalId, V)>,
        id: PatternId,
        v: &V,
    ) -> Option<bool> {
        self.tick()?;

        let value = match v.as_ref() {
            Value::Saved(_, value) => value,
            _ => v,
        };

        match &storage[id].kind {
            PatternKind::Wildcard => Some(true),
            PatternKind::Variable(p) => {
                bindings.push((p.id, v.clone()));
                Some(true)
            }
            PatternKind::Named { parameter, pattern } => {
                bindings.push((parameter.id, v.clone()));
                self.match_pattern(storage, bindings, *pattern, v)
            }
            PatternKind::Literal(lit) => {
                let Value::Literal(got, _) = value.as_ref() else { return None };
                if matches!(lit, Literal::Number(_))
                    || std::mem::discriminant(lit) != std::mem::discriminant(got)
                {
                    return None;
                }

                Some(lit == got)
            }
            PatternKind::Constructor { global, arguments } => {
                let Value::Construct(con, args) = value.as_ref() else { return None };
                if global.id != con.id {
                    return (global.item_name != con.item_name).then_some(false);
                }
                for (p, a) in arguments.iter().zip(args) {
                    if !self.match_pattern(storage, bindings, *p, a)? {
                        return Some(false);
                    }
                }
                Some(true)
            }
            PatternKind::Array(patterns) => {
                let Value::Array(items) = value.as_ref() else { return None };
                if patterns.len() != items.len() {
                    return Some(false);
                }
                for (p, a) in patterns.iter().zip(items) {
                    if !self.match_pattern(storage, bindings, *p, a)? {
                        return Some(false);
                    }
                }
                Some(true)
            }
            PatternKind::Record(fields) => {
                let Value::Record(items) = value.as_ref() else { return None };
                for f in fields.iter() {
                    let (_, a) =
                        items.iter().rev().find(|(field, _)| field.identity == f.field.identity)?;
                    if !self.match_pattern(storage, bindings, f.pattern, a)? {
                        return Some(false);
                    }
                }
                Some(true)
            }
        }
    }
}
