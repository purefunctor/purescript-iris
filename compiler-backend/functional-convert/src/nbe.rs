mod apply;
mod branch;
mod builder;
mod emit;
mod evaluate;
mod place;
mod policy;
mod primitive;
mod quote;

use std::cell::{Cell, RefCell};
use std::collections::hash_map::Entry;
use std::sync::Arc;

use building_types::QueryError;
use files::FileId;
use functional::optimize::{
    EffectPosition, ExpressionVisitation, for_each_evaluated_child, local_uses,
};
use functional::tree::{
    BinaryOperator, Declaration, DeclarationKind, EffectExpression, ExpressionId, ExpressionKind,
    Field, FieldIdentity, Global, GlobalId, InlineHint, InstanceIdentity, Literal, LocalId, Module,
    Origin, Parameter, PatternId, PatternKind, PrimitiveType, Representation, Storage,
    SynthesizedEvidence, UnaryOperator,
};
use la_arena::{Arena, Idx};
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

use crate::inline::Directives;
use crate::known::KnownTerm;
use crate::nbe::branch::Match;
use crate::nbe::emit::emit;
use crate::{Context, ConversionResult};

type ValueId = Idx<Value>;

impl KnownTerm {
    fn unfold_as_method(self) -> bool {
        matches!(self, KnownTerm::ControlCategoryIdentity | KnownTerm::ControlBindDiscard)
    }

    fn function_adapter(self) -> Option<(usize, bool)> {
        match self {
            KnownTerm::DataFunctionUncurriedMkFn(arity @ 2..) => Some((arity, true)),
            KnownTerm::DataFunctionUncurriedRunFn(arity @ 2..) => Some((arity, false)),
            _ => None,
        }
    }
}

#[derive(Clone, Default)]
struct Environment {
    module: Option<Arc<Module>>,
    bindings: Vec<(LocalId, ValueId)>,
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
    value: ValueId,
    origin: Option<Origin>,
}

#[derive(Clone)]
enum Value {
    Original {
        expression: ExpressionId,
    },
    Global {
        global: Global,
    },
    Local {
        parameter: Parameter,
        origin: Option<Origin>,
    },
    Literal {
        literal: Literal,
        origin: Option<Origin>,
    },
    Evidence {
        evidence: SynthesizedEvidence,
    },
    Trivial,
    Closure {
        environment: Environment,
        patterns: Arc<[PatternId]>,
        offset: usize,
        body: ExpressionId,
        kind: Lambda,
    },
    Lambda {
        parameters: Vec<Parameter>,
        body: ValueId,
        kind: Lambda,
    },
    Let {
        binding: LocalBinding,
        body: ValueId,
    },
    LetPattern {
        pattern: PatternId,
        parameter: Parameter,
        body: ExpressionId,
        origin: Option<Origin>,
    },
    Recursive {
        binding: LocalBinding,
        body: ValueId,
    },
    Call {
        function: ValueId,
        arguments: Vec<ValueId>,
        uncurried: bool,
        synthetic: bool,
        origin: Option<Origin>,
    },
    Record {
        fields: Vec<(Field, ValueId)>,
    },
    Building {
        record: ValueId,
    },
    Update {
        base: Option<ValueId>,
        fields: Vec<(Field, ValueId)>,
    },
    Write {
        record: ValueId,
        field: Field,
        value: ValueId,
    },
    Array {
        items: Vec<ValueId>,
    },
    Construct {
        constructor: Global,
        arguments: Vec<ValueId>,
    },
    Project {
        record: ValueId,
        field: Field,
    },
    Index {
        array: ValueId,
        index: ValueId,
    },
    Unary {
        operator: UnaryOperator,
        value: ValueId,
    },
    Binary {
        operator: BinaryOperator,
        left: ValueId,
        right: ValueId,
    },
    Branch {
        condition: ValueId,
        then: ValueId,
        else_: ValueId,
    },
    Case {
        scrutinees: Vec<ValueId>,
        arms: Vec<(Vec<Match>, ValueId, Option<Origin>)>,
    },
    Pure {
        value: ValueId,
    },
    Void {
        action: Option<ValueId>,
        origin: Option<Origin>,
    },
    BindWith {
        action: ValueId,
        continuation: ValueId,
        origin: Option<Origin>,
    },
    Bind {
        action: ValueId,
        parameter: Parameter,
        body: ValueId,
        origin: Option<Origin>,
    },
    EffectCall {
        function: ValueId,
        arguments: Vec<ValueId>,
        origin: Option<Origin>,
    },
    Getter {
        field: Field,
    },
    Method {
        hint: InlineHint,
        member: ValueId,
    },
    DirectProjection {
        value: ValueId,
    },
    Reflect {
        literal: Literal,
    },
    Primitive {
        operator: BinaryOperator,
    },
    Saved {
        original: ValueId,
        inner: ValueId,
    },
}

impl Value {
    fn dictionary(&self) -> Option<&[(Field, ValueId)]> {
        let Value::Record { fields } = self else { return None };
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

#[derive(PartialEq)]
enum Receiver {
    Detached,
    Namespace(FileId),
    Record,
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

fn substitutable_projection(storage: &Storage, id: ExpressionId) -> bool {
    if matches!(storage[id].kind, ExpressionKind::Let { .. }) {
        return false;
    }

    let ExpressionKind::Project { mut record, .. } = storage[id].kind else {
        return direct_projection(storage, id);
    };

    while let ExpressionKind::Project { record: inner, .. } = storage[record].kind {
        record = inner;
    }

    matches!(storage[record].kind, ExpressionKind::Local { .. } | ExpressionKind::Global { .. })
}

pub fn direct_projection(storage: &Storage, id: ExpressionId) -> bool {
    direct_target(storage, id)
        .is_some_and(|target| matches!(storage[target].kind, ExpressionKind::Project { .. }))
}

fn direct_target(storage: &Storage, mut id: ExpressionId) -> Option<ExpressionId> {
    loop {
        id = match &storage[id].kind {
            ExpressionKind::LetPattern { body, .. } => *body,
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let mut pending: Vec<_> =
                    bindings.iter().map(|binding| binding.expression).collect();
                while let Some(value) = pending.pop() {
                    match &storage[value].kind {
                        ExpressionKind::Literal { .. } | ExpressionKind::Local { .. } => {}
                        ExpressionKind::Application { function, arguments, synthetic: true }
                            if matches!(storage[*function].kind, ExpressionKind::Global { .. }) =>
                        {
                            pending.extend(arguments.iter().copied());
                        }
                        ExpressionKind::Project { record, .. } => pending.push(*record),
                        ExpressionKind::Let { recursive: false, bindings, body } => {
                            pending.extend(bindings.iter().map(|binding| binding.expression));
                            pending.push(*body);
                        }
                        _ => return None,
                    }
                }

                *body
            }
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                match storage[*condition].kind {
                    ExpressionKind::Literal { literal: Literal::Boolean(true) } => *then,
                    ExpressionKind::Literal { literal: Literal::Boolean(false) } => *else_,
                    _ => return None,
                }
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                let [scrutinee] = scrutinees.as_ref() else { return None };

                let selected = alternatives.iter().find(|arm| {
                    let [pattern] = arm.patterns.as_ref() else { return false };

                    match (&storage[*pattern].kind, &storage[*scrutinee].kind) {
                        (PatternKind::Literal(expected), ExpressionKind::Literal { literal }) => {
                            expected == literal
                        }
                        _ => true,
                    }
                });

                selected?.expression
            }
            _ => return Some(id),
        };
    }
}

struct Definitions<'a> {
    local: &'a [Declaration],
    directives: &'a Directives<'a>,
    closure_uses: &'a FxHashMap<GlobalId, usize>,
    modules: RefCell<FxHashMap<FileId, Option<Arc<Module>>>>,
    indices: RefCell<FxHashMap<GlobalId, usize>>,
    foreign: RefCell<FxHashSet<GlobalId>>,
    error: RefCell<Option<QueryError>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Strategy {
    Ordinary,
    Worker,
    Builder,
}

#[derive(Clone, Copy, Default)]
struct Progress {
    reductions: usize,
    callbacks: usize,
    preferred: bool,
    built_record: bool,
    split_fields: bool,
}

#[derive(Clone, Copy, Default)]
struct Observations {
    forced: bool,
    builder_seen: bool,
    merged_worker: bool,
    folded_projection: bool,
    expanded_match: bool,
    simplified_match: bool,
}

struct Evaluator<'a, 'c, Q> {
    context: &'a Context<'c, Q>,
    definitions: &'a Definitions<'a>,
    strategy: Strategy,
    expand_matches: bool,
    propagate_facts: bool,
    recursive_worker: bool,
    progress: Progress,
    observed: Observations,

    values: Arena<Value>,
    aggregates: FxHashMap<LocalId, ValueId>,
    detached: &'a FxHashSet<LocalId>,
    new_detached: Vec<LocalId>,
    qualified: Vec<ValueId>,
    next: u32,
    fuel: Cell<usize>,
    depth: usize,
    call_origin: Option<Origin>,
    reify_method: bool,
    ordering: Option<(GlobalId, PrimitiveType)>,

    active: &'a RefCell<FxHashSet<GlobalId>>,
    level: usize,
    shared: &'a RefCell<FxHashMap<ValueId, usize>>,
    uses: &'a RefCell<FxHashMap<LocalId, usize>>,
}

struct PendingExpression {
    id: ExpressionId,
    round: u8,
    generated: Option<GlobalId>,
    position: EffectPosition,
    recursive_worker: bool,
    callee: bool,
}

pub fn normalize<Q>(
    context: &mut Context<'_, Q>,
    declarations: &[Declaration],
    directives: &Directives<'_>,
    closure_uses: &FxHashMap<GlobalId, usize>,
) -> ConversionResult<FxHashSet<GlobalId>>
where
    Q: crate::ExternalQueries,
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
    let mut initializers = FxHashMap::default();

    for declaration in declarations {
        if let DeclarationKind::Value(root) = declaration.kind
            && (declaration.recursive_group.is_none() || worker(root, &context.storage))
        {
            let id = declaration.global.id;
            let generated =
                (!declaration.exported && matches!(id, GlobalId::Generated(..))).then_some(id);

            let entry = PendingExpression {
                id: root,
                round: 0,
                generated,
                position: EffectPosition::Constructed,
                recursive_worker: declaration.recursive_group.is_some(),
                callee: false,
            };

            if let GlobalId::Term(_, term) = id
                && matches!(directives.local.get(&id), Some(InlineHint::Explicit(n)) if *n < usize::MAX)
                && !worker(root, &context.storage)
            {
                initializers.insert(term, entry);
            } else {
                pending.push(entry);
            }
        }
    }

    if !initializers.is_empty() {
        let grouped = context.queries.grouped(context.file_id)?;
        let terms = grouped.term_scc.iter().rev().flat_map(|group| group.as_slice());
        pending.extend(terms.filter_map(|term| initializers.remove(term)));
    }

    let original_count = context.storage.expression_count();
    let mut visited = ExpressionVisitation::default();
    visited.reset();

    let mut values = Arena::new();
    let active = RefCell::default();
    let shared = RefCell::default();
    let uses = RefCell::default();
    let mut captures = Vec::new();
    let mut detached = FxHashSet::default();

    while let Some(entry) = pending.pop() {
        let PendingExpression { id, mut round, generated, position, .. } = entry;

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

            let evaluate = |values, strategy, expand_matches, propagate_facts| {
                let mut evaluator = Evaluator {
                    values,
                    context,
                    definitions: &definitions,
                    detached: &detached,
                    new_detached: Vec::new(),
                    qualified: Vec::new(),
                    aggregates: FxHashMap::default(),
                    strategy,
                    expand_matches,
                    propagate_facts,
                    progress: Progress::default(),
                    observed: Observations::default(),

                    next: context.next_local,
                    fuel: Cell::new(4096),
                    depth: 0,
                    call_origin: None,
                    recursive_worker: entry.recursive_worker,
                    reify_method: false,
                    ordering: None,

                    active: &active,
                    level: 0,
                    shared: &shared,
                    uses: &uses,
                };
                let normal = evaluator.normal_form(id, round == 0, generated, position);
                (evaluator, normal)
            };

            let attempt = |values, strategy| {
                let (evaluator, normal) = evaluate(values, strategy, true, true);
                if normal.is_none()
                    && (evaluator.observed.folded_projection || evaluator.progress.split_fields)
                {
                    return evaluate(evaluator.values, strategy, true, false);
                }

                (evaluator, normal)
            };

            values.clear();
            let (mut evaluator, mut normal) = attempt(values, Strategy::Ordinary);

            if normal.is_none() && evaluator.observed.expanded_match {
                evaluator.values.clear();
                (evaluator, normal) = evaluate(evaluator.values, Strategy::Ordinary, false, false);
            }

            for strategy in [Strategy::Worker, Strategy::Builder] {
                let (candidate, result) = match strategy {
                    Strategy::Worker if evaluator.observed.forced && round == 0 => {
                        attempt(evaluator.values, strategy)
                    }
                    Strategy::Builder if evaluator.observed.builder_seen => {
                        evaluate(evaluator.values, strategy, evaluator.expand_matches, true)
                    }
                    _ => continue,
                };

                if result.is_some()
                    && (candidate.observed.merged_worker || candidate.progress.built_record)
                {
                    evaluator = candidate;
                    normal = result;
                } else {
                    evaluator.values = candidate.values;
                }
            }

            if entry.callee
                && let Some(value) = normal
            {
                let changes_receiver = evaluator.projects_field(value)
                    && (matches!(evaluator.values[value], Value::Let { .. })
                        || !direct_projection(storage, id));

                if evaluator.needs_detachment(value) || changes_receiver {
                    normal = None;
                }
            }

            if let Some(error) = definitions.error.take() {
                return Err(error.into());
            }

            values = evaluator.values;
            let Some(normal) = normal else { break };

            let next_local = evaluator.next;
            detached.extend(evaluator.new_detached);
            context.next_local = next_local;

            let origin = context.storage[id].origin;
            let replacement = context.with_origin(origin, |ctx| emit(ctx, &values, normal))?;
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
        let callee = match kind {
            ExpressionKind::Application { function, .. }
            | ExpressionKind::UncurriedApplication { function, .. } => Some(*function),
            _ => None,
        };

        for_each_evaluated_child(kind, position, |child, evaluation| {
            let original = (child.into_raw().into_u32() as usize) < original_count;
            pending.push(PendingExpression {
                id: child,
                round: if original { 0 } else { round },
                generated: None,
                position: evaluation.effect_position,
                recursive_worker: entry.recursive_worker
                    || recursive_binding.is_some_and(|body| child != body),
                callee: callee == Some(child),
            });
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

impl<'a, Q> Evaluator<'a, '_, Q>
where
    Q: crate::ExternalQueries,
{
    fn storage<'b>(&self, module: Option<&'b Module>) -> &'b Storage
    where
        'a: 'b,
    {
        module.map_or(&self.context.storage, |module| &module.storage)
    }

    fn tick(&self) -> Option<()> {
        self.fuel.set(self.fuel.get().checked_sub(1)?);
        Some(())
    }

    fn enter(&mut self) -> Option<()> {
        self.tick()?;
        if self.depth >= 48 {
            return None;
        }

        self.depth += 1;
        Some(())
    }

    fn reduce(&mut self, value: ValueId) -> ValueId {
        self.progress.reductions += 1;
        value
    }

    fn alloc_reduced(&mut self, value: Value) -> ValueId {
        let id = self.values.alloc(value);
        self.reduce(id)
    }

    fn fresh(&mut self, name: SmolStr, representation: Representation) -> Option<Parameter> {
        let id = self.next;
        self.next = id.checked_add(1)?;
        Some(Parameter { id: LocalId(id), name, representation })
    }

    fn reflect(&mut self, parameter: &Parameter) -> ValueId {
        self.values.alloc(Value::Local { parameter: parameter.clone(), origin: None })
    }

    fn bind_fresh(
        &mut self,
        environment: &mut Environment,
        parameter: &Parameter,
    ) -> Option<Parameter> {
        let fresh = self.fresh(parameter.name.clone(), parameter.representation)?;
        environment.bindings.push((parameter.id, self.reflect(&fresh)));
        Some(fresh)
    }

    fn known(&self, value: ValueId) -> ValueId {
        match self.values[value] {
            Value::Saved { inner, .. } => inner,
            _ => value,
        }
    }

    fn known_term(&self, global: &Global) -> Option<KnownTerm> {
        let GlobalId::Term(file, term) = global.id else { return None };
        self.context.functional_core.known_terms.get(&(file, term)).copied()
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

    fn lookup(&self, global: &Global) -> Option<(Environment, ExpressionId, Option<InlineHint>)> {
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
        let directives = self.definitions.directives;
        let hint = match &module {
            Some(module) => directives.imported(module, global),
            None => directives.local.get(&id).copied(),
        };

        Some((Environment { module, bindings: vec![], unfolded: true }, root, hint))
    }

    fn definition(&mut self, global: &Global, arity: usize) -> Option<(Environment, ExpressionId)> {
        let (environment, root, hint) = self.lookup(global)?;

        match hint {
            Some(InlineHint::Explicit(minimum)) if arity < minimum => return None,
            Some(InlineHint::Explicit(_)) => self.observed.forced = true,
            _ if self.strategy == Strategy::Worker
                && arity > 0
                && !matches!(
                    self.storage(environment.module.as_deref())[root].kind,
                    ExpressionKind::Global { .. }
                ) =>
            {
                return None;
            }
            Some(InlineHint::Preferred(minimum)) if arity >= minimum => {
                self.progress.preferred = true
            }
            _ => (),
        }

        Some((environment, root))
    }

    fn methods(&mut self, global: &Global, arguments: &[ValueId], value: ValueId) -> ValueId {
        let GlobalId::Instance(_) = global.id else { return value };
        let applied = !arguments.is_empty();

        let module = self.definitions.modules.borrow().get(&file(global.id)).cloned().flatten();
        let module = module.as_deref();
        let name = module.map_or(&self.context.module_name, |module| &module.name);
        let local = self.definitions.directives.methods.as_slice();
        let exports = module.map_or(local, |module| &module.method_directives);
        let exported = exports.iter().filter(|rule| rule.module.is_none());
        let overrides = local.iter().filter(|rule| rule.module.as_ref() == Some(name));
        let rules = exported
            .chain(overrides)
            .filter(|rule| rule.instance == global.item_name && rule.applied == applied);

        let mut rules = rules.peekable();
        let shared = matches!(
            &self.values[value],
            Value::Global { global: Global { id: GlobalId::Generated(..), .. } }
        );
        if !shared && rules.peek().is_none() {
            return value;
        }

        let mut record = value;
        for depth in self.depth..48 {
            let Value::Global { global: target } = &self.values[record] else { break };
            if self.tick().is_none() {
                return value;
            }

            let target = target.clone();
            let previous = self.depth;
            self.depth = depth + 1;
            let inner = self.unfold(&target, 0);
            self.depth = previous;

            let Some(inner) = inner else { return value };
            record = inner;
        }

        if rules.peek().is_none() {
            return record;
        }

        let record = match &self.values[record] {
            Value::Saved { inner, .. } => &self.values[*inner],
            other => other,
        };
        let Value::Record { fields } = record else { return value };
        let mut fields = fields.clone();

        for rule in rules {
            if let Some((_, member)) =
                fields.iter_mut().find(|(field, _)| field.name == rule.member)
            {
                let inner = match self.values[*member] {
                    Value::Method { member: value, .. } => value,
                    _ => *member,
                };
                *member = match rule.hint {
                    InlineHint::Default => inner,
                    hint => self.values.alloc(Value::Method { hint, member: inner }),
                };
            }
        }

        let retain = applied
            && fields.iter().any(|(_, member)| {
                matches!(
                    &self.values[*member],
                    Value::Method { hint: InlineHint::Explicit(usize::MAX), .. }
                )
            });
        let record = self.values.alloc(Value::Record { fields });

        if retain && self.stable(record) && arguments.iter().all(|value| self.stable(*value)) {
            let call = Value::Call {
                function: self.values.alloc(Value::Global { global: Global::clone(global) }),
                arguments: arguments.to_vec(),
                uncurried: false,
                synthetic: true,
                origin: self.call_origin,
            };
            let call = self.values.alloc(call);
            return self.values.alloc(Value::Saved { original: call, inner: record });
        }

        record
    }

    fn unfold(&mut self, global: &Global, arity: usize) -> Option<ValueId> {
        let (environment, root) = self.definition(global, arity)?;
        let storage = self.storage(environment.module.as_deref());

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
            && matches!(storage[*argument].kind, ExpressionKind::Global { .. })
        {
            let function = self.values.alloc(Value::Global { global: Global::clone(head) });
            let argument = self.evaluate(&environment, *argument)?;
            return Some(self.values.alloc(Value::Call {
                function,
                arguments: vec![argument],
                uncurried: false,
                synthetic: false,
                origin: self.call_origin,
            }));
        }

        let selection = match &storage[root].kind {
            ExpressionKind::Project { field, .. } => {
                arity > 0
                    && matches!(global.id, GlobalId::Term(..))
                    && matches!(field.identity, FieldIdentity::Member(..))
            }
            ExpressionKind::Application { function, arguments, synthetic: true } => {
                arity > 0
                    && matches!(global.id, GlobalId::Term(..))
                    && arguments.len() == 1
                    && matches!(storage[*function].kind, ExpressionKind::Global { .. })
            }
            _ => false,
        };

        let result = match storage[root].kind {
            ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Literal { .. }
            | ExpressionKind::Global { .. } => self.evaluate(&environment, root)?,
            ref kind
                if selection
                    || matches!(
                        global.id,
                        GlobalId::Generated(..) | GlobalId::Instance(InstanceIdentity::Derived(..))
                    )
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

        if selection {
            let Value::Method { hint, member } = &self.values[result] else { return None };
            if let InlineHint::Explicit(minimum) = hint {
                if arity < *minimum {
                    return None;
                }

                if matches!(&self.values[*member], Value::Global { .. }) && self.stable(*member) {
                    self.observed.forced = true;
                    return Some(*member);
                }
            }
        }

        if self.definitions.closure_uses.contains_key(&global.id)
            && let Value::Call { function, arguments, uncurried: false, .. } = &self.values[result]
            && let Value::Global { global: head } = &self.values[*function]
            && let Some(module) = self.module(file(head.id))
            && let Some(InlineHint::Explicit(minimum) | InlineHint::Preferred(minimum)) =
                self.definitions.directives.imported(&module, head)
            && arguments.len() < minimum
            && arguments.len() + arity >= minimum
            && arguments.iter().all(|argument| self.stable(*argument))
        {
            return Some(result);
        }

        if !self.stable(result) {
            return None;
        }

        let result = match &self.values[result] {
            Value::Saved { inner, .. }
                if matches!(&self.values[*inner], Value::Record { .. } | Value::Closure { .. }) =>
            {
                *inner
            }
            _ => result,
        };
        let result = self.methods(global, &[], result);
        self.protect(result, usize::MAX)?;

        Some(result)
    }

    fn protect(&self, value: ValueId, level: usize) -> Option<()> {
        if let Value::Method { member, .. } = &self.values[value] {
            return self.protect(*member, level);
        }

        if let Value::Saved { original, .. } = &self.values[value]
            && matches!(&self.values[*original], Value::Local { .. })
        {
            return Some(());
        }

        if !matches!(
            &self.values[value],
            Value::Saved { .. }
                | Value::Closure { .. }
                | Value::Construct { .. }
                | Value::Array { .. }
                | Value::Record { .. }
                | Value::Update { base: None, .. }
                | Value::Trivial
                | Value::Evidence { .. }
        ) {
            return Some(());
        }

        self.tick()?;
        let mut shared = self.shared.borrow_mut();
        let Entry::Vacant(entry) = shared.entry(value) else {
            return Some(());
        };
        entry.insert(level);
        drop(shared);

        match &self.values[value] {
            Value::Record { fields } | Value::Update { base: None, fields } => {
                for (_, item) in fields {
                    self.protect(*item, level)?;
                }
            }
            Value::Construct { arguments, .. } | Value::Array { items: arguments } => {
                for item in arguments {
                    self.protect(*item, level)?;
                }
            }
            Value::Saved { inner, .. } => self.protect(*inner, usize::MAX)?,
            _ => (),
        }

        Some(())
    }

    fn adapter_call(&self, value: ValueId) -> Option<(&[ValueId], usize, bool)> {
        let Value::Call { function, arguments, uncurried: false, .. } = &self.values[value] else {
            return None;
        };

        let Value::Global { global } = &self.values[*function] else { return None };
        let (arity, uncurried) = self.known_term(global)?.function_adapter()?;

        Some((arguments, arity, uncurried))
    }

    fn is_record_projection(&self, mut value: ValueId) -> bool {
        while let Value::Let { body, .. } = self.values[value] {
            value = body;
        }

        matches!(
            &self.values[value],
            Value::Project { field: Field { identity: FieldIdentity::Label(_), .. }, .. }
        )
    }

    fn projects_field(&self, value: ValueId) -> bool {
        match &self.values[value] {
            Value::Original { expression: id } => direct_projection(&self.context.storage, *id),
            _ => self.is_record_projection(value),
        }
    }

    fn adapts_record_field(&self, mut value: ValueId) -> bool {
        while let Value::Let { body, .. } = self.values[value] {
            value = body;
        }

        let Some(([callback, ..], _, false)) = self.adapter_call(value) else {
            return false;
        };

        self.projects_field(*callback)
    }

    fn stable_adapter(&self, value: ValueId) -> Option<(ValueId, usize, bool)> {
        let ([callback], arity, uncurried) = self.adapter_call(value)? else { return None };

        match &self.values[*callback] {
            Value::Local { .. } => {}
            Value::Saved { original, .. }
                if matches!(&self.values[*original], Value::Local { .. }) => {}
            Value::Saved { inner, .. } => {
                let Value::Closure { patterns, offset: 0, kind: Lambda::Curried, .. } =
                    &self.values[*inner]
                else {
                    return None;
                };

                if patterns.len() < arity {
                    return None;
                }
            }
            Value::Call { .. } => {
                self.stable_adapter(*callback)?;
            }
            _ => return None,
        }

        Some((*callback, arity, uncurried))
    }

    fn detach_callback(&mut self, mut callback: ValueId) {
        while let Some(([inner], ..)) = self.adapter_call(callback) {
            callback = *inner;
        }

        if let Value::Local { parameter, .. } = &self.values[callback] {
            self.new_detached.push(parameter.id);
        }
    }

    fn stable(&self, value: ValueId) -> bool {
        let shared = || self.shared.borrow().contains_key(&value);
        match &self.values[value] {
            Value::Literal { .. }
            | Value::Local { .. }
            | Value::Closure { .. }
            | Value::Evidence { .. }
            | Value::Trivial
            | Value::Reflect { .. }
            | Value::Void { action: None, .. }
            | Value::Primitive { .. }
            | Value::Getter { .. } => true,
            Value::Global { global } => {
                file(global.id) != self.context.file_id
                    || self
                        .definitions
                        .indices
                        .borrow()
                        .get(&global.id)
                        .and_then(|&index| self.definitions.local.get(index))
                        .is_some_and(|declaration| declaration.recursive_group.is_none())
            }
            Value::Saved { .. } => true,
            Value::Method { member, .. } => self.stable(*member),
            Value::Update { base: None, fields } if self.strategy == Strategy::Builder => {
                shared() || fields.iter().all(|(_, value)| self.stable(*value))
            }
            Value::Record { fields } => {
                shared() || fields.iter().all(|(_, value)| self.stable(*value))
            }
            Value::Construct { arguments, .. } | Value::Array { items: arguments } => {
                shared() || arguments.iter().all(|value| self.stable(*value))
            }
            _ => false,
        }
    }

    fn strict_fields(
        &mut self,
        fields: &mut [(Field, ValueId)],
        origin: Option<Origin>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<()> {
        for (field, member) in fields {
            *member = self.strict(*member, &field.name, Representation::Uniform, origin, lets)?;
        }

        Some(())
    }

    fn strict(
        &mut self,
        mut value: ValueId,
        name: &str,
        representation: Representation,
        origin: Option<Origin>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        while let Value::Let { binding, body } = &self.values[value] {
            lets.push(LocalBinding::clone(binding));
            value = *body;
        }

        if matches!(&self.values[value], Value::Building { .. }) {
            return Some(value);
        }

        if self.stable(value) {
            self.protect(value, self.level)?;
            return Some(value);
        }

        if self.stable_adapter(value).is_some() {
            let local = self.capture(value, name, representation, origin, lets)?;
            return Some(self.values.alloc(Value::Saved { original: local, inner: value }));
        }

        if let Some(fields) = self.values[value].dictionary() {
            let mut members = fields.to_vec();
            self.strict_fields(&mut members, origin, lets)?;
            let record = self.values.alloc(Value::Record { fields: members });
            self.protect(record, self.level)?;
            return Some(record);
        }

        self.capture(value, name, representation, origin, lets)
    }

    fn capture(
        &mut self,
        value: ValueId,
        name: &str,
        representation: Representation,
        origin: Option<Origin>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        let parameter = self.fresh(name.into(), representation)?;
        if self.propagate_facts
            && matches!(self.values[value], Value::Array { .. } | Value::Record { .. })
        {
            self.aggregates.insert(parameter.id, value);
        }

        let local = self.reflect(&parameter);
        lets.push(LocalBinding { parameter, value, origin });
        Some(local)
    }

    fn array_items(&self, value: ValueId) -> Option<&[ValueId]> {
        let known = match &self.values[value] {
            Value::Local { parameter, .. } => *self.aggregates.get(&parameter.id)?,
            Value::Array { .. } if self.stable(value) => value,
            _ => return None,
        };

        let Value::Array { items } = &self.values[known] else { return None };
        Some(items)
    }

    fn wrap(&mut self, lets: Vec<LocalBinding>, body: ValueId) -> ValueId {
        lets.into_iter()
            .rev()
            .fold(body, |body, binding| self.values.alloc(Value::Let { binding, body }))
    }
}
