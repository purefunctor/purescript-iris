mod apply;
mod branch;
mod builder;
mod definitions;
mod emit;
mod evaluate;
mod place;
mod policy;
mod primitive;
mod quote;
mod receiver;
mod worker;

use std::cell::Cell;
use std::collections::hash_map::Entry;
use std::sync::Arc;

pub use receiver::{direct_projection, immediate};

use files::FileId;
use functional::optimize::{
    EffectPosition, ExpressionVisitation, call_target, for_each_evaluated_child, local_uses,
};
use functional::tree::{
    BinaryOperator, Declaration, DeclarationKind, EffectExpression, ExpressionId, ExpressionKind,
    Field, FieldIdentity, Global, GlobalId, InlineHint, InstanceIdentity, Literal, LocalId, Module,
    Origin, Parameter, PatternId, PatternKind, Representation, Storage, SynthesizedEvidence,
    UnaryOperator,
};
use itertools::Either;
use la_arena::{Arena, Idx};
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

use crate::inline::Directives;
use crate::known::KnownTerm;
use crate::normalize::branch::Match;
use crate::normalize::definitions::Definitions;
use crate::normalize::emit::emit;
use crate::normalize::policy::{Expansion, Specialization};
use crate::{Context, ConversionResult};

type ValueId = Idx<Value>;

fn unnamed(storage: &Storage, mut pattern: PatternId) -> &PatternKind {
    while let PatternKind::Named { pattern: inner, .. } = storage[pattern].kind {
        pattern = inner;
    }

    &storage[pattern].kind
}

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

    fn effect_runner(self) -> Option<usize> {
        match self {
            KnownTerm::ControlMonadSTUncurriedRunSTFn(arity @ 1..)
            | KnownTerm::EffectUncurriedRunEffectFn(arity @ 1..) => Some(arity),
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
    fn binding(&self, id: LocalId) -> Option<ValueId> {
        let (_, value) = self.bindings.iter().rev().find(|(key, _)| *key == id)?;
        Some(*value)
    }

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
    Modify {
        function: ValueId,
        reference: ValueId,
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
        left: Option<ValueId>,
    },
    Saved {
        original: ValueId,
        inner: ValueId,
    },
}

fn result(values: &Arena<Value>, mut value: ValueId) -> ValueId {
    while let Value::Let { body, .. } = values[value] {
        value = body;
    }

    value
}

fn known(values: &Arena<Value>, value: ValueId) -> ValueId {
    match values[value] {
        Value::Saved { inner, .. } => inner,
        _ => value,
    }
}

impl Value {
    fn boolean(&self) -> Option<bool> {
        match self {
            Value::Literal { literal: Literal::Boolean(boolean), .. } => Some(*boolean),
            _ => None,
        }
    }

    fn is_local(&self, id: LocalId) -> bool {
        matches!(self, Value::Local { parameter, .. } if parameter.id == id)
    }

    fn branches(&mut self) -> Option<impl Iterator<Item = &mut ValueId>> {
        Some(match self {
            Value::Branch { then, else_, .. } => Either::Left([then, else_].into_iter()),
            Value::Case { arms, .. } => Either::Right(arms.iter_mut().map(|(_, body, _)| body)),
            _ => return None,
        })
    }

    fn elements(&self) -> Option<impl Iterator<Item = &ValueId>> {
        match self {
            Value::Array { items } | Value::Construct { arguments: items, .. } => {
                Some(Either::Left(items.iter()))
            }
            _ => Some(Either::Right(self.fields()?.iter().map(|(_, value)| value))),
        }
    }

    fn dictionary(&self) -> Option<&[(Field, ValueId)]> {
        let Value::Record { fields } = self else { return None };
        let member =
            fields.iter().any(|(field, _)| matches!(field.identity, FieldIdentity::Member(..)));
        member.then_some(fields)
    }

    fn fields(&self) -> Option<&[(Field, ValueId)]> {
        match self {
            Value::Record { fields } | Value::Update { base: None, fields } => Some(fields),
            _ => None,
        }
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
    formed_loop: bool,
    folded_projection: bool,
    expanded_match: bool,
    simplified_match: bool,
}

#[derive(Default)]
struct Scratch {
    fuel: Cell<usize>,
    active: FxHashSet<GlobalId>,
    shared: FxHashMap<ValueId, usize>,
    uses: FxHashMap<LocalId, usize>,
    aggregates: FxHashMap<LocalId, ValueId>,
    records: FxHashMap<GlobalId, ValueId>,
}

impl Scratch {
    fn reset(&mut self) {
        debug_assert!(self.active.is_empty());
        self.shared.clear();
        self.uses.clear();
        self.aggregates.clear();
        self.records.clear();
        self.fuel.set(4096);
    }

    fn tick(&self) -> Option<()> {
        self.fuel.set(self.fuel.get().checked_sub(1)?);
        Some(())
    }
}

fn protect(
    values: &Arena<Value>,
    scratch: &mut Scratch,
    value: ValueId,
    level: usize,
) -> Option<()> {
    let mut mark = || {
        scratch.tick()?;
        let Entry::Vacant(entry) = scratch.shared.entry(value) else { return Some(false) };
        entry.insert(level);
        Some(true)
    };

    match &values[value] {
        Value::Method { member, .. } => return protect(values, scratch, *member, level),
        Value::Saved { original, inner } => {
            if !matches!(values[*original], Value::Local { .. }) && mark()? {
                protect(values, scratch, *inner, usize::MAX)?;
            }
        }
        Value::Closure { .. }
        | Value::Primitive { .. }
        | Value::Trivial
        | Value::Evidence { .. } => {
            mark()?;
        }
        aggregate if let Some(elements) = aggregate.elements() => {
            if !mark()? {
                return Some(());
            }

            for &element in elements {
                protect(values, scratch, element, level)?;
            }
        }
        _ => (),
    }

    Some(())
}

#[derive(Default)]
struct Candidate {
    normal: Option<ValueId>,
    next: u32,
    detached: Vec<LocalId>,
    qualified: Vec<ValueId>,
    observed: Observations,
    progress: Progress,
}

struct Evaluator<'a, 'd, Q> {
    context: &'a Context<'a, Q>,
    definitions: &'a mut Definitions<'d>,
    values: &'a mut Arena<Value>,
    scratch: &'a mut Scratch,
    detached: &'a FxHashSet<LocalId>,
    immediate: &'a receiver::Immediate,
    candidate: Candidate,

    strategy: Strategy,
    expansion: Expansion,
    recursive_worker: bool,
    specialization: Option<Specialization>,

    depth: usize,
    level: usize,
    call_origin: Option<Origin>,
}

#[derive(Clone, Copy, PartialEq)]
enum Site {
    Declaration,
    Callee,
    Nested,
}

struct PendingExpression {
    id: ExpressionId,
    round: u8,
    generated: Option<GlobalId>,
    position: EffectPosition,
    recursive_worker: bool,
    site: Site,
}

pub fn declarations<Q>(
    context: &mut Context<'_, Q>,
    declarations: &[Declaration],
    directives: &Directives<'_>,
    closure_uses: &FxHashMap<GlobalId, usize>,
    immediate: receiver::Immediate,
) -> ConversionResult<FxHashSet<GlobalId>>
where
    Q: crate::ExternalQueries,
{
    let mut definitions = Definitions::new(declarations, directives, closure_uses);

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
                site: Site::Declaration,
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
    let mut scratch = Scratch::default();
    let mut captures = Vec::new();
    let mut detached = FxHashSet::default();

    while let Some(mut entry) = pending.pop() {
        let PendingExpression { id, position, .. } = entry;

        if !visited.insert(&context.storage, id) {
            continue;
        }

        if let ExpressionKind::Let { recursive: true, bindings, .. } = &context.storage[id].kind
            && !bindings.iter().all(|binding| worker(binding.expression, &context.storage))
        {
            continue;
        }

        while entry.round < 4 && policy::can_reduce(&context.storage, id) {
            values.clear();
            let candidate = policy::select(|strategy, expansion| {
                scratch.reset();
                let mut evaluator = Evaluator {
                    context,
                    definitions: &mut definitions,
                    values: &mut values,
                    scratch: &mut scratch,
                    detached: &detached,
                    immediate: &immediate,
                    candidate: Candidate { next: context.next_local, ..Candidate::default() },
                    strategy,
                    expansion,
                    recursive_worker: entry.recursive_worker,
                    specialization: None,
                    depth: 0,
                    level: 0,
                    call_origin: None,
                };

                evaluator.candidate.normal = evaluator.normal_form(&entry).filter(|&value| {
                    entry.site != Site::Callee || evaluator.preserves_receiver(id, value)
                });
                evaluator.candidate
            });

            if let Some(error) = definitions.error.take() {
                return Err(error.into());
            }

            let Some(normal) = candidate.normal else { break };
            detached.extend(candidate.detached);
            context.next_local = candidate.next;

            let origin = context.storage[id].origin;
            let replacement = context.with_origin(origin, |ctx| emit(ctx, &values, normal))?;
            context.storage.replace_expression(id, replacement);
            entry.round += 1;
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
        let callee = call_target(kind);

        for_each_evaluated_child(kind, position, |child, evaluation| {
            let original = (child.into_raw().into_u32() as usize) < original_count;
            pending.push(PendingExpression {
                id: child,
                round: if original { 0 } else { entry.round },
                generated: None,
                position: evaluation.effect_position,
                recursive_worker: entry.recursive_worker
                    || recursive_binding.is_some_and(|body| child != body),
                site: if callee == Some(child) { Site::Callee } else { Site::Nested },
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

    Ok(definitions.foreign)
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

    fn enter(&mut self) -> Option<()> {
        self.scratch.tick()?;
        if self.depth >= 48 {
            return None;
        }

        self.depth += 1;
        Some(())
    }

    fn reduce(&mut self, value: ValueId) -> ValueId {
        self.candidate.progress.reductions += 1;
        value
    }

    fn alloc_reduced(&mut self, value: Value) -> ValueId {
        let id = self.values.alloc(value);
        self.reduce(id)
    }

    fn fresh(&mut self, name: SmolStr, representation: Representation) -> Option<Parameter> {
        let id = self.candidate.next;
        self.candidate.next = id.checked_add(1)?;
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

    fn known_term(&self, global: &Global) -> Option<KnownTerm> {
        let GlobalId::Term(file, term) = global.id else { return None };
        self.context.functional_core.known_terms.get(&(file, term)).copied()
    }

    fn stable(&self, value: ValueId) -> bool {
        self.stable_except(value, None)
    }

    fn stable_except(&self, value: ValueId, pending: Option<LocalId>) -> bool {
        match &self.values[value] {
            Value::Local { parameter, .. } => pending != Some(parameter.id),
            Value::Literal { .. }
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
                        .local_declaration(global.id)
                        .is_some_and(|declaration| declaration.recursive_group.is_none())
            }
            Value::Saved { .. } => true,
            Value::Method { member, .. } => self.stable_except(*member, pending),
            Value::Update { .. } if self.strategy != Strategy::Builder => false,
            aggregate => aggregate.elements().is_some_and(|mut elements| {
                (pending.is_none() && self.scratch.shared.contains_key(&value))
                    || elements.all(|&element| self.stable_except(element, pending))
            }),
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

    fn collect_lets(&self, mut value: ValueId, lets: &mut Vec<LocalBinding>) -> ValueId {
        while let Value::Let { binding, body } = &self.values[value] {
            lets.push(LocalBinding::clone(binding));
            value = *body;
        }

        value
    }

    fn strict(
        &mut self,
        value: ValueId,
        name: &str,
        representation: Representation,
        origin: Option<Origin>,
        lets: &mut Vec<LocalBinding>,
    ) -> Option<ValueId> {
        let value = self.collect_lets(value, lets);
        if matches!(&self.values[value], Value::Building { .. }) {
            return Some(value);
        }

        if self.stable(value) {
            protect(self.values, self.scratch, value, self.level)?;
            return Some(value);
        }

        if self.stable_adapter(value).is_some() {
            let local = self.capture(value, name, representation, origin, lets)?;
            return Some(self.values.alloc(Value::Saved { original: local, inner: value }));
        }

        let dictionary = self.values[value].dictionary().is_some();
        let aggregate = match &self.values[value] {
            Value::Construct { constructor, arguments } if self.expansion.facts => {
                let constructor = constructor.clone();
                let mut arguments = arguments.clone();
                for argument in &mut arguments {
                    self.scratch.tick()?;
                    *argument =
                        self.strict(*argument, "field", Representation::Uniform, origin, lets)?;
                }
                Value::Construct { constructor, arguments }
            }
            Value::Record { fields } if dictionary || self.expansion.facts => {
                if fields.iter().any(|(field, _)| field.name == "__proto__") {
                    return self.capture(value, name, representation, origin, lets);
                }

                let mut fields = fields.clone();
                self.strict_fields(&mut fields, origin, lets)?;
                Value::Record { fields }
            }
            _ => return self.capture(value, name, representation, origin, lets),
        };

        self.candidate.progress.split_fields |= !dictionary;
        let value = self.values.alloc(aggregate);
        protect(self.values, self.scratch, value, self.level)?;
        Some(value)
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
        if self.expansion.facts
            && matches!(self.values[value], Value::Array { .. } | Value::Record { .. })
        {
            self.scratch.aggregates.insert(parameter.id, value);
        }

        let local = self.reflect(&parameter);
        lets.push(LocalBinding { parameter, value, origin });
        Some(local)
    }

    fn array_items(&self, value: ValueId) -> Option<&[ValueId]> {
        let known = match &self.values[value] {
            Value::Local { parameter, .. } => *self.scratch.aggregates.get(&parameter.id)?,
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
