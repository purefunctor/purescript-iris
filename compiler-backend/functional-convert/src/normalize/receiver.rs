use files::FileId;
use functional::tree::{
    DeclarationKind, ExpressionId, ExpressionKind, Field, FieldIdentity, GlobalId, Guard, Literal,
    LocalId, Origin, Parameter, PatternId, PatternKind, Representation, Storage,
};
use la_arena::Arena;
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

use crate::normalize::{
    Environment, Evaluator, Lambda, LocalBinding, Value, ValueId, file, result,
};

#[derive(PartialEq)]
pub enum Receiver {
    Detached,
    Namespace(FileId),
    Record,
}

pub fn is_record_projection(values: &Arena<Value>, value: ValueId) -> bool {
    matches!(
        &values[result(values, value)],
        Value::Project { field: Field { identity: FieldIdentity::Label(_), .. }, .. }
    )
}

fn unnamed(storage: &Storage, mut pattern: PatternId) -> &PatternKind {
    while let PatternKind::Named { pattern: inner, .. } = storage[pattern].kind {
        pattern = inner;
    }

    &storage[pattern].kind
}

fn destructures(storage: &Storage, pattern: PatternId) -> bool {
    matches!(
        unnamed(storage, pattern),
        PatternKind::Constructor { .. } | PatternKind::Record(_) | PatternKind::Array(_)
    )
}

pub struct Immediate {
    pub tests: FxHashSet<ExpressionId>,
    pub calls: FxHashSet<ExpressionId>,
}

pub fn returned_calls(storage: &Storage) -> FxHashSet<ExpressionId> {
    let simple = |id: ExpressionId| {
        matches!(
            storage[id].kind,
            ExpressionKind::Local { .. }
                | ExpressionKind::Literal { .. }
                | ExpressionKind::Global { .. }
        )
    };
    let tested = |&id: &PatternId| {
        matches!(
            unnamed(storage, id),
            PatternKind::Literal(_) | PatternKind::Constructor { .. } | PatternKind::Array(_)
        )
    };

    let mut calls = FxHashSet::default();
    let mut pending = Vec::new();
    for (_, expression) in storage.expressions() {
        if let ExpressionKind::Abstraction { body, .. } = expression.kind {
            pending.push((body, true));
        }
    }

    while let Some((id, sole_return)) = pending.pop() {
        match &storage[id].kind {
            ExpressionKind::Application { function, arguments, .. }
                if sole_return
                    && arguments.len() == 1
                    && matches!(storage[*function].kind, ExpressionKind::Abstraction { .. }) =>
            {
                calls.insert(id);
            }
            ExpressionKind::Let { bindings, body, .. } => {
                let transparent = bindings.iter().all(|binding| simple(binding.expression));
                pending.push((*body, sole_return && transparent));
            }
            ExpressionKind::LetPattern { value, body, .. } => {
                pending.push((*body, sole_return && simple(*value)));
            }
            ExpressionKind::IfThenElse { then, else_, .. } => {
                pending.push((*then, true));
                pending.push((*else_, false));
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                let direct = sole_return && scrutinees.iter().copied().all(simple);
                for (index, arm) in alternatives.iter().enumerate() {
                    let separate = arm.patterns.iter().any(tested);
                    pending.push((arm.expression, separate || (index == 0 && direct)));
                }
            }
            ExpressionKind::Guarded { alternatives } => {
                pending.extend(alternatives.iter().map(|arm| (arm.expression, true)));
            }
            _ => (),
        }
    }

    calls
}

pub fn immediate_tests(storage: &Storage) -> FxHashSet<ExpressionId> {
    let mut aliases = FxHashMap::<LocalId, Vec<LocalId>>::default();
    let mut pending = Vec::new();

    let mut bind = |local: LocalId, mut value: ExpressionId| {
        while let ExpressionKind::IfThenElse { condition, then, .. } = storage[value].kind {
            match (&storage[condition].kind, &storage[then].kind) {
                (ExpressionKind::Literal { literal: Literal::Boolean(true) }, _) => value = then,
                (
                    ExpressionKind::Local { parameter },
                    ExpressionKind::Local { parameter: next },
                ) if parameter.id == next.id => value = then,
                _ => return,
            }
        }

        match &storage[value].kind {
            ExpressionKind::Literal { literal: Literal::Boolean(true) } => pending.push(local),
            ExpressionKind::Local { parameter } => {
                aliases.entry(parameter.id).or_default().push(local)
            }
            _ => (),
        }
    };

    let binder = |pattern: PatternId| match &storage[pattern].kind {
        PatternKind::Variable(parameter) | PatternKind::Named { parameter, .. } => {
            Some(parameter.id)
        }
        _ => None,
    };

    for (_, expression) in storage.expressions() {
        match &expression.kind {
            ExpressionKind::Let { recursive: false, bindings, .. } => {
                for binding in bindings.iter() {
                    bind(binding.parameter.id, binding.expression);
                }
            }
            ExpressionKind::LetPattern { pattern, value, .. } => {
                if let Some(local) = binder(*pattern) {
                    bind(local, *value);
                }
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                for arm in alternatives.iter() {
                    for (&pattern, &value) in arm.patterns.iter().zip(scrutinees.iter()) {
                        if let Some(local) = binder(pattern) {
                            bind(local, value);
                        }
                    }
                }
            }
            ExpressionKind::Application { function, arguments, .. } => {
                let [argument] = arguments.as_ref() else { continue };
                if !matches!(
                    storage[*argument].kind,
                    ExpressionKind::Local { .. }
                        | ExpressionKind::Literal { literal: Literal::Boolean(true) }
                        | ExpressionKind::IfThenElse { .. }
                ) {
                    continue;
                }

                let Some(target) = direct_target(storage, *function, None) else {
                    continue;
                };
                let ExpressionKind::Abstraction { parameters, body, .. } = &storage[target].kind
                else {
                    continue;
                };
                let [pattern] = parameters.as_ref() else { continue };
                if matches!(storage[*body].kind, ExpressionKind::Abstraction { .. }) {
                    continue;
                }

                if let Some(local) = binder(*pattern) {
                    bind(local, *argument);
                }
            }
            _ => (),
        }
    }

    if pending.is_empty() {
        return FxHashSet::default();
    }

    let mut binders = FxHashSet::default();
    while let Some(local) = pending.pop() {
        if binders.insert(local)
            && let Some(next) = aliases.get(&local)
        {
            pending.extend(next);
        }
    }

    let tests = storage.expressions().filter_map(|(id, expression)| {
        let ExpressionKind::Local { parameter } = &expression.kind else { return None };
        binders.contains(&parameter.id).then_some(id)
    });
    tests.collect()
}

pub fn direct_projection(storage: &Storage, id: ExpressionId) -> bool {
    direct_target(storage, id, None)
        .is_some_and(|target| matches!(storage[target].kind, ExpressionKind::Project { .. }))
}

fn direct_target(
    storage: &Storage,
    mut id: ExpressionId,
    tests: Option<&FxHashSet<ExpressionId>>,
) -> Option<ExpressionId> {
    let literal_true = |test: ExpressionId| match &storage[test].kind {
        ExpressionKind::Literal { literal: Literal::Boolean(true) } => true,
        ExpressionKind::Local { .. } => tests.is_some_and(|tests| tests.contains(&test)),
        _ => false,
    };

    let literal_branch = |mut id: ExpressionId| {
        while let ExpressionKind::IfThenElse { condition, then, else_ } = storage[id].kind {
            id = match storage[condition].kind {
                ExpressionKind::Literal { literal: Literal::Boolean(false) } => else_,
                _ if literal_true(condition) => then,
                _ => return None,
            };
        }

        Some(id)
    };

    loop {
        id = literal_branch(id)?;
        id = match &storage[id].kind {
            ExpressionKind::LetPattern { pattern, body, .. } => {
                if destructures(storage, *pattern) {
                    return None;
                }
                *body
            }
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
            ExpressionKind::Guarded { alternatives } => {
                let first = alternatives.first()?;
                let [Guard::Boolean(test)] = first.guards.as_ref() else { return None };
                if !literal_true(literal_branch(*test)?) {
                    return None;
                }

                first.expression
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                let first = alternatives.first()?;
                for (&pattern, &scrutinee) in first.patterns.iter().zip(scrutinees.iter()) {
                    if destructures(storage, pattern) {
                        return None;
                    }
                    if let PatternKind::Literal(expected) = unnamed(storage, pattern)
                        && (*expected != Literal::Boolean(true) || !literal_true(scrutinee))
                    {
                        return None;
                    }
                }

                first.expression
            }
            _ => return Some(id),
        };
    }
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn call_target(&self, environment: &Environment, id: ExpressionId) -> Option<ExpressionId> {
        let storage = self.storage(environment.module.as_deref());
        let local = environment.module.is_none() && !environment.unfolded;
        direct_target(storage, id, local.then_some(&self.immediate.tests))
    }

    pub fn is_qualified(&self, value: ValueId) -> bool {
        self.candidate.qualified.contains(&value)
    }

    pub fn substitutable_projection(&self, environment: &Environment, id: ExpressionId) -> bool {
        let storage = self.storage(environment.module.as_deref());
        if matches!(storage[id].kind, ExpressionKind::Let { .. }) {
            return false;
        }

        let ExpressionKind::Project { mut record, .. } = storage[id].kind else {
            return self.call_target(environment, id).is_some_and(|target| {
                matches!(storage[target].kind, ExpressionKind::Project { .. })
            });
        };

        while let ExpressionKind::Project { record: inner, .. } = storage[record].kind {
            record = inner;
        }

        matches!(storage[record].kind, ExpressionKind::Local { .. } | ExpressionKind::Global { .. })
    }

    pub fn preserves_receiver(&mut self, source: ExpressionId, value: ValueId) -> bool {
        if self.needs_detachment(value) {
            return false;
        }

        !self.projects_field(value)
            || (!matches!(self.values[value], Value::Let { .. })
                && direct_projection(&self.context.storage, source))
    }

    fn needs_detachment(&mut self, value: ValueId) -> bool {
        let Value::Global { global } = &self.values[value] else { return false };
        file(global.id) != self.context.file_id
            && !self.is_qualified(value)
            && self.changes_receiver(global.id, Receiver::Detached)
    }

    pub fn changes_receiver(&mut self, global: GlobalId, receiver: Receiver) -> bool {
        let mut id = global;
        for _ in self.depth..48 {
            let Some((declaration, module)) = self.definitions.resolve(self.context, id) else {
                return true;
            };

            if id == global {
                let target = if module.is_some() && declaration.exported {
                    Receiver::Namespace(file(id))
                } else {
                    Receiver::Detached
                };
                if receiver == target {
                    return false;
                }
            }

            if let DeclarationKind::Foreign { .. } = declaration.kind {
                let name = &declaration.global.item_name;
                return match self.context.queries.foreign_binding(file(id), name) {
                    Ok(binding) => !binding.receiver_independent,
                    Err(error) => {
                        self.definitions.error = Some(error);
                        true
                    }
                };
            }

            let DeclarationKind::Value(root) = declaration.kind else { return true };
            let storage = module.map_or(&self.context.storage, |module| &module.storage);
            match &storage[root].kind {
                ExpressionKind::Abstraction { .. }
                | ExpressionKind::UncurriedAbstraction { .. } => return false,
                ExpressionKind::Global { global } => id = global.id,
                _ => return true,
            }
        }

        true
    }

    pub fn detach_call(&mut self, mut call: Value) -> Option<Value> {
        let (Value::Call { function, origin, .. } | Value::EffectCall { function, origin, .. }) =
            &mut call
        else {
            return Some(call);
        };
        let origin = *origin;
        if !self.needs_detachment(*function) {
            return Some(call);
        }

        let Value::Global { global } = &self.values[*function] else { return None };
        let parameter = self.fresh(SmolStr::clone(&global.item_name), Representation::Heap)?;
        let local =
            self.values.alloc(Value::Local { parameter: Parameter::clone(&parameter), origin });
        let value = std::mem::replace(function, local);
        let binding = LocalBinding { parameter, value, origin };

        Some(Value::Let { binding, body: self.values.alloc(call) })
    }

    pub fn can_substitute_callee(&self, value: ValueId) -> bool {
        match &self.values[value] {
            Value::Original { expression: id } => {
                let storage = &self.context.storage;
                let mut kind = &storage[*id].kind;
                if matches!(kind, ExpressionKind::Application { .. }) {
                    return true;
                }

                loop {
                    kind = match kind {
                        ExpressionKind::Let { recursive: false, body, .. } => &storage[*body].kind,
                        ExpressionKind::Case { alternatives, .. } => {
                            let [arm] = alternatives.as_ref() else { return false };
                            &storage[arm.expression].kind
                        }
                        ExpressionKind::IfThenElse { condition, then, else_ } => {
                            let ExpressionKind::Literal { literal: Literal::Boolean(test) } =
                                storage[*condition].kind
                            else {
                                return false;
                            };
                            &storage[if test { *then } else { *else_ }].kind
                        }
                        ExpressionKind::Abstraction { .. }
                        | ExpressionKind::UncurriedAbstraction { .. } => return true,
                        _ => return false,
                    };
                }
            }
            Value::Call { .. } => !self.adapts_record_field(value),
            Value::DirectProjection { .. } => true,
            Value::Project { field, .. } => matches!(field.identity, FieldIdentity::Member(..)),
            _ => false,
        }
    }

    fn adapter_call(&self, value: ValueId) -> Option<(&[ValueId], usize, bool)> {
        let Value::Call { function, arguments, uncurried: false, .. } = &self.values[value] else {
            return None;
        };

        let Value::Global { global } = &self.values[*function] else { return None };
        let (arity, uncurried) = self.known_term(global)?.function_adapter()?;

        Some((arguments, arity, uncurried))
    }

    fn projects_field(&self, value: ValueId) -> bool {
        match &self.values[value] {
            Value::Original { expression: id } => direct_projection(&self.context.storage, *id),
            _ => is_record_projection(self.values, value),
        }
    }

    pub fn adapts_record_field(&self, value: ValueId) -> bool {
        let Some(([callback, ..], _, false)) = self.adapter_call(result(self.values, value)) else {
            return false;
        };

        self.projects_field(*callback)
    }

    pub fn stable_adapter(&self, value: ValueId) -> Option<(ValueId, usize, bool)> {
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

    pub fn match_result(
        &mut self,
        storage: &Storage,
        patterns: &[PatternId],
        mut body: ValueId,
        origin: Option<Origin>,
    ) -> Option<ValueId> {
        if !patterns.iter().any(|&pattern| destructures(storage, pattern)) {
            return Some(body);
        }

        let mut lets = Vec::new();
        if is_record_projection(self.values, body) {
            body = self.strict(body, "result", Representation::Uniform, origin, &mut lets)?;
        }

        self.detach_callback(result(self.values, body));
        Some(self.wrap(lets, body))
    }

    pub fn detach_callback(&mut self, mut callback: ValueId) {
        while let Some(([inner], ..)) = self.adapter_call(callback) {
            callback = *inner;
        }

        if let Value::Local { parameter, .. } = &self.values[callback] {
            self.candidate.detached.push(parameter.id);
        }
    }
}
