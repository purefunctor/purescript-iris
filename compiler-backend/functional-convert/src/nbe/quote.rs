use std::sync::Arc;

use functional::optimize::{EffectPosition, ExpressionReachability, for_each_expression_child};
use functional::tree::{
    BinaryOperator, DeclarationKind, ExpressionId, ExpressionKind, FieldIdentity, Global, GlobalId,
    Guard, Literal, Parameter, PatternKind, Representation, Storage,
};
use rustc_hash::FxHashSet;
use smol_str::SmolStr;

use crate::inline::call;
use crate::nbe::{
    Environment, Evaluator, InlineHint, Lambda, LocalBinding, Receiver, Value, ValueId, file,
};

const COST_LIMIT: usize = 96;
const QUOTE_LIMIT: usize = 176;

fn case_cost(arms: usize) -> usize {
    6 + 4 * arms
}

#[derive(Default)]
struct Cost {
    structure: usize,
    text: usize,
    updates: bool,
    globals: Vec<GlobalId>,
}

impl Cost {
    fn add_literal(&mut self, literal: &Literal) {
        self.structure += 1;
        if let Literal::String(text) = literal {
            self.text += text.as_utf16().len().saturating_sub(16) / 3;
        }
    }
}

fn cost(storage: &Storage, root: ExpressionId, limit: usize) -> Cost {
    let mut pending = vec![root];
    let mut cost = Cost::default();
    while let Some(id) = pending.pop() {
        let kind = &storage[id].kind;
        match kind {
            ExpressionKind::Application { arguments, .. }
            | ExpressionKind::UncurriedApplication { arguments, synthetic: true, .. } => {
                cost.structure += 2 * arguments.len().max(1);
            }
            ExpressionKind::Abstraction { parameters, .. } => {
                cost.structure += 3 * parameters.len()
            }
            ExpressionKind::Let { bindings, .. } => cost.structure += 4 * bindings.len(),
            ExpressionKind::Literal { literal } => cost.add_literal(literal),
            ExpressionKind::Record { fields } => cost.structure += 1 + fields.len() * 3,
            ExpressionKind::Project { field, .. } => cost.structure += 1 + field.name.len() / 3,
            ExpressionKind::SynthesizedEvidence { .. } => cost.structure += 8,
            _ => cost.structure += 1,
        }

        if cost.structure >= limit {
            cost.structure = limit;
            break;
        }

        for_each_expression_child(kind, |child| pending.push(child));
    }

    cost
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn normal_form(
        &mut self,
        id: ExpressionId,
        first: bool,
        generated: Option<GlobalId>,
        position: EffectPosition,
    ) -> Option<ValueId> {
        debug_assert!(self.active.borrow().is_empty());
        self.shared.borrow_mut().clear();
        self.uses.borrow_mut().clear();

        let storage = &self.context.storage;
        if let ExpressionKind::Guarded { alternatives } = &storage[id].kind {
            let mut branches = Vec::new();
            for arm in alternatives.iter().take(32) {
                let [Guard::Boolean(test)] = arm.guards.as_ref() else { return None };
                let known = match &storage[*test].kind {
                    ExpressionKind::Global { global } => self.unfold(global, 0),
                    ExpressionKind::Literal { .. } => self.evaluate(&Environment::default(), *test),
                    _ => None,
                };

                let body = self.values.alloc(Value::Original { expression: arm.expression });
                match known.map(|id| &self.values[id]) {
                    Some(Value::Literal { literal: Literal::Boolean(false), .. }) => continue,
                    Some(Value::Literal { literal: Literal::Boolean(true), .. }) => {
                        let mut result = body;
                        for (test, value) in branches.into_iter().rev() {
                            result = self.values.alloc(Value::Branch {
                                condition: test,
                                then: value,
                                else_: result,
                            });
                        }
                        return Some(result);
                    }
                    _ => branches
                        .push((self.values.alloc(Value::Original { expression: *test }), body)),
                }
            }
            return None;
        }

        let value = self.evaluate(&Environment::default(), id)?;
        if self.reductions == 0 {
            return None;
        }

        if generated.is_some()
            && let Value::Project { field, .. } = &self.values[value]
            && matches!(field.identity, FieldIdentity::Member(..))
        {
            return None;
        }

        let mut score = Cost::default();
        if let Some(global) = generated
            && let Value::Closure { environment, body, .. } = &self.values[value]
            && environment.module.is_some()
            && environment.bindings.is_empty()
            && matches!(
                self.storage(environment.module.as_deref())[*body].kind,
                ExpressionKind::Let { recursive: true, .. }
            )
            && self.can_extract_method(id, global, value)
        {
            self.reify_method = true;
            self.shared.borrow_mut().remove(&value);
            let normal = self.quote(value, &mut score, 0)?;
            return (score.structure + score.text <= 60).then_some(normal);
        }

        if let Some(uses) = generated.and_then(|id| self.definitions.closure_uses.get(&id))
            && let Value::Closure { environment, body, kind: Lambda::Curried, .. } =
                &self.values[value]
            && environment.module.is_some()
            && matches!(
                self.storage(environment.module.as_deref())[*body].kind,
                ExpressionKind::Let { recursive: true, .. }
            )
            && let ExpressionKind::Application { arguments, .. } = &storage[id].kind
            && let &[argument] = arguments.as_ref()
            && let ExpressionKind::Global { global } = &storage[argument].kind
            && let Some(operand) = self.ordering_operand(global, 8)
        {
            self.ordering = Some((global.id, operand));
            let normal = self.quote(value, &mut score, 0)?;
            if score.structure + score.text > (uses * 5).min(60) {
                return None;
            }

            let evidence = LocalBinding {
                parameter: self.fresh("ordering".into(), Representation::Heap)?,
                value: self.values.alloc(Value::Original { expression: argument }),
                origin: storage[argument].origin,
            };
            return Some(self.values.alloc(Value::Let { binding: evidence, body: normal }));
        }

        let preferred = self.preferred;
        let normal = self.quote(value, &mut score, 0)?;

        if self.built_record
            || score.updates
            || self.specialize_workers
            || self.folded_projection
            || self.split_fields
        {
            self.preserve_initializers(id, &score.globals)?;
        }

        if position == EffectPosition::Executed
            && matches!(&self.values[normal], Value::EffectCall { .. })
        {
            score.structure = score.structure.saturating_sub(2);
        }

        let costs = || {
            let limit = if self.specialize_workers { QUOTE_LIMIT } else { COST_LIMIT };
            let original = cost(storage, id, limit);
            let extra_text = score.text.saturating_sub(original.text);
            (score.structure + extra_text, original.structure)
        };

        if let ExpressionKind::Case { alternatives, .. } = &storage[id].kind {
            if !self.simplified_match {
                return None;
            }

            let (score, original) = costs();
            return (score < original - 1 + case_cost(alternatives.len())).then_some(normal);
        }

        let partial = matches!(&self.values[value], Value::Closure { offset, .. } if *offset > 0);
        let preferred = preferred
            && !self.expanded_match
            && matches!(&self.values[normal], Value::Lambda { .. });

        if !first || (partial && !self.forced && !preferred && !self.built_record) {
            let (score, original) = costs();
            return (score < original).then_some(normal);
        }

        let mut result = &self.values[normal];
        while let Value::Let { body, .. } = result {
            result = &self.values[*body];
        }

        if generated.is_some()
            && let Value::Lambda { body, .. } = result
            && matches!(&self.values[*body], Value::Recursive { .. })
        {
            return (score.structure + score.text <= 60).then_some(normal);
        }

        let growth = if self.forced {
            80
        } else if self.built_record {
            32
        } else if matches!(result, Value::Lambda { kind: Lambda::Uncurried, .. })
            && self.simplified_match
            && !self.expanded_match
        {
            24 + 12 * self.callbacks.min(4)
        } else if matches!(result, Value::Recursive { .. }) {
            let savings = 12 * self.callbacks + 2 * self.reductions.min(6);
            (savings + self.removed_function_cost(id)).min(64)
        } else if self.reductions >= 16
            && let Value::Binary { right, .. } = result
            && (self.stable(*right)
                || (!self.expanded_match
                    && matches!(
                        &self.values[*right],
                        Value::Binary {
                            operator: BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr,
                            ..
                        }
                    )))
        {
            60
        } else if self.expanded_match {
            return None;
        } else if preferred || self.split_fields {
            6
        } else {
            0
        };

        let (score, original) = costs();
        (score <= original + growth).then_some(normal)
    }

    fn preserve_initializers(&self, id: ExpressionId, globals: &[GlobalId]) -> Option<()> {
        let mut seen = FxHashSet::default();
        let mut expressions = ExpressionReachability::default();
        let mut visit = |storage: &Storage, root, pending: &mut Vec<_>| {
            expressions.visit(storage, [root], |kind| {
                if let ExpressionKind::Global { global } = kind
                    && !globals.contains(&global.id)
                {
                    pending.push((global.id, 0));
                }
            });
        };

        let mut pending = Vec::new();
        visit(&self.context.storage, id, &mut pending);

        while let Some((id, arity)) = pending.pop() {
            if !seen.insert((id, arity)) {
                continue;
            }

            let module =
                if file(id) == self.context.file_id { None } else { Some(self.module(file(id))?) };
            let (declarations, storage) = match &module {
                Some(module) => (module.declarations.as_ref(), &module.storage),
                None => (self.definitions.local, &self.context.storage),
            };

            let index = *self.definitions.indices.borrow().get(&id)?;
            let declaration = declarations.get(index)?;
            let root = match declaration.kind {
                DeclarationKind::Value(root) => root,
                _ if arity == 0 => continue,
                _ => return None,
            };

            if declaration.recursive_group.is_some()
                && !matches!(
                    storage[root].kind,
                    ExpressionKind::Abstraction { .. }
                        | ExpressionKind::UncurriedAbstraction { .. }
                )
            {
                return None;
            }

            let mut remaining = arity;
            let mut value = root;
            while remaining > 0 {
                let ExpressionKind::Abstraction { parameters, body, .. } = &storage[value].kind
                else {
                    return None;
                };

                for parameter in parameters.iter().take(remaining) {
                    if !matches!(
                        storage[*parameter].kind,
                        PatternKind::Variable(_) | PatternKind::Wildcard
                    ) {
                        return None;
                    }
                }

                if remaining < parameters.len() {
                    break;
                }

                remaining -= parameters.len();
                value = *body;
            }

            let mut values = vec![value];
            while let Some(value) = values.pop() {
                match &storage[value].kind {
                    ExpressionKind::Abstraction { .. }
                    | ExpressionKind::UncurriedAbstraction { .. }
                    | ExpressionKind::Global { .. }
                    | ExpressionKind::TrivialEvidence
                    | ExpressionKind::Literal { .. }
                    | ExpressionKind::Constructor { .. } => (),
                    ExpressionKind::Array { elements }
                    | ExpressionKind::Construct { arguments: elements, .. } => {
                        values.extend(elements.iter().copied());
                    }
                    ExpressionKind::Record { fields } => {
                        values.extend(fields.iter().map(|field| field.expression));
                    }
                    ExpressionKind::Project { record, field } => {
                        if !matches!(field.identity, FieldIdentity::Member(..))
                            || !matches!(storage[*record].kind, ExpressionKind::Local { .. })
                        {
                            return None;
                        }
                    }
                    ExpressionKind::Application { .. } if arity == 0 => {
                        let (head, arguments, _) = call(storage, value)?;
                        let ExpressionKind::Global { global } = &storage[head].kind else {
                            return None;
                        };

                        pending.push((global.id, arguments.len()));
                        values.extend(arguments.iter().copied());
                    }
                    _ => return None,
                }
            }

            visit(storage, root, &mut pending);
        }

        Some(())
    }

    fn removed_function_cost(&self, root: ExpressionId) -> usize {
        let storage = &self.context.storage;
        let Some((head, _, _)) = call(storage, root) else { return 0 };
        let ExpressionKind::Global { global } = &storage[head].kind else { return 0 };
        let Some(&index) = self.definitions.indices.borrow().get(&global.id) else { return 0 };
        if file(global.id) != self.context.file_id {
            return 0;
        }

        let Some(declaration) = self.definitions.local.get(index) else { return 0 };
        let DeclarationKind::Value(value) = declaration.kind else { return 0 };
        if declaration.exported
            || !matches!(storage[value].kind, ExpressionKind::Abstraction { .. })
            || !self.exclusive_use(root, global.id, None)
        {
            return 0;
        }

        cost(storage, value, COST_LIMIT).structure
    }

    fn can_extract_method(&self, root: ExpressionId, method: GlobalId, value: ValueId) -> bool {
        let storage = &self.context.storage;
        let ExpressionKind::Application { arguments, .. } = &storage[root].kind else {
            return false;
        };
        let [argument] = arguments.as_ref() else { return false };
        let ExpressionKind::Global { global: dictionary } = &storage[*argument].kind else {
            return false;
        };
        if !matches!(dictionary.id, GlobalId::Instance(_)) {
            return false;
        }

        let member = self.shared.borrow().keys().any(|&record| {
            let Some(fields) = self.values[record].dictionary() else { return false };
            fields.len() > 1 && fields.iter().any(|(_, field)| *field == value)
        });

        member && self.exclusive_use(root, dictionary.id, Some(method))
    }

    fn exclusive_use(
        &self,
        root: ExpressionId,
        target: GlobalId,
        method: Option<GlobalId>,
    ) -> bool {
        let storage = &self.context.storage;
        let mut pending = Vec::new();
        for declaration in self.definitions.local {
            if let DeclarationKind::Value(id) = declaration.kind {
                pending.push(id);
            }
        }

        let mut seen = FxHashSet::default();
        while let Some(id) = pending.pop() {
            if id == root || !seen.insert(id) {
                continue;
            }
            let kind = &storage[id].kind;
            if let ExpressionKind::Global { global } = kind
                && (Some(global.id) == method || global.id == target)
            {
                return false;
            }

            if let ExpressionKind::Application { function, arguments, .. } = kind
                && let ExpressionKind::Global { global } = &storage[*function].kind
                && Some(global.id) == method
            {
                pending.extend(arguments.iter().copied());
                continue;
            }

            for_each_expression_child(kind, |child| pending.push(child));
        }

        true
    }

    pub fn visible(&self, global: &Global) -> Option<()> {
        let id = file(global.id);
        if id == self.context.file_id {
            return Some(());
        }

        let module = self.module(id)?;
        let index = *self.definitions.indices.borrow().get(&global.id)?;
        let declaration = module.declarations.get(index)?;
        if declaration.exported {
            return Some(());
        }

        if !matches!(declaration.kind, DeclarationKind::Foreign { .. }) {
            return None;
        }

        match self.context.queries.foreign_binding(id, &declaration.global.item_name) {
            Ok(binding) if binding.stable => {
                self.definitions.foreign.borrow_mut().insert(global.id);
                Some(())
            }
            Ok(_) => None,
            Err(error) => {
                self.definitions.error.replace(Some(error));
                None
            }
        }
    }

    pub fn is_qualified(&self, value: ValueId) -> bool {
        self.qualified.contains(&value)
    }

    pub fn needs_detachment(&self, value: ValueId) -> bool {
        let Value::Global { global } = &self.values[value] else { return false };
        file(global.id) != self.context.file_id
            && !self.is_qualified(value)
            && self.changes_receiver(global, Receiver::Detached)
    }

    pub fn changes_receiver(&self, global: &Global, receiver: Receiver) -> bool {
        let mut id = global.id;
        for _ in self.depth..48 {
            let module = if file(id) == self.context.file_id {
                None
            } else {
                let Some(module) = self.module(file(id)) else { return true };
                Some(module)
            };
            let (declarations, storage) = match &module {
                Some(module) => (module.declarations.as_ref(), &module.storage),
                None => (self.definitions.local, &self.context.storage),
            };
            let indices = self.definitions.indices.borrow();
            let Some(declaration) = indices.get(&id).and_then(|&index| declarations.get(index))
            else {
                return true;
            };

            if id == global.id {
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
                        self.definitions.error.replace(Some(error));
                        true
                    }
                };
            }

            let DeclarationKind::Value(root) = declaration.kind else { return true };
            match &storage[root].kind {
                ExpressionKind::Abstraction { .. }
                | ExpressionKind::UncurriedAbstraction { .. } => return false,
                ExpressionKind::Global { global } => id = global.id,
                _ => return true,
            }
        }

        true
    }

    fn detach_call(&mut self, mut call: Value) -> Option<Value> {
        let (function, origin) = match &mut call {
            Value::Call { function, origin, .. } | Value::EffectCall { function, origin, .. } => {
                (function, *origin)
            }
            _ => return Some(call),
        };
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

    fn can_substitute_callee(&self, value: ValueId) -> bool {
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

    fn merge_worker(&mut self, outer: &Parameter, worker: ValueId) {
        let Value::Lambda { parameters, body, kind: Lambda::Curried } = &self.values[worker] else {
            return;
        };
        let Value::Recursive { binding, body: entry } = &self.values[*body] else { return };
        let Value::Lambda { parameters: inner, body, kind: Lambda::Curried } =
            &self.values[binding.value]
        else {
            return;
        };
        let Value::Call { function, arguments, uncurried: false, .. } = &self.values[*entry] else {
            return;
        };

        let ([state, rest @ ..], [next], [initial]) =
            (parameters.as_slice(), inner.as_slice(), arguments.as_slice())
        else {
            return;
        };

        let local = |value, id| matches!(&self.values[value], Value::Local { parameter, .. } if parameter.id == id);
        let target = binding.parameter.id;
        let mut uses = self.uses.borrow_mut();
        if !local(*function, target)
            || !local(*initial, state.id)
            || state.representation != next.representation
            || uses.get(&state.id) != Some(&1)
        {
            return;
        }

        let mut pending = vec![*body];
        let mut calls = Vec::new();
        while let Some(id) = pending.pop() {
            match &self.values[id] {
                Value::Branch { then, else_, .. } => pending.extend([*then, *else_]),
                Value::Case { arms, .. } => pending.extend(arms.iter().map(|(_, body, _)| *body)),
                Value::Let { body, .. } => pending.push(*body),
                Value::Call { function, arguments, uncurried: false, .. }
                    if local(*function, target) && arguments.len() == 1 =>
                {
                    calls.push(id);
                }
                _ => (),
            }
        }

        if calls.is_empty() || uses.get(&target) != Some(&(calls.len() + 1)) {
            return;
        }

        let body = *body;
        let parameters = std::iter::once(next).chain(rest).cloned().collect::<Vec<_>>();
        *uses.entry(outer.id).or_default() += calls.len();

        let function = self.values.alloc(Value::Local { parameter: outer.clone(), origin: None });
        let extra = parameters.iter().skip(1).map(|parameter| {
            *uses.entry(parameter.id).or_default() += calls.len();
            self.values.alloc(Value::Local { parameter: parameter.clone(), origin: None })
        });
        let extra = extra.collect::<Vec<_>>();

        for id in calls {
            if let Value::Call { function: callee, arguments, .. } = &mut self.values[id] {
                *callee = function;
                arguments.extend_from_slice(&extra);
            }
        }

        self.values[worker] = Value::Lambda { parameters, body, kind: Lambda::Curried };
        self.merged_worker = true;
    }

    fn quote_values(
        &mut self,
        values: &mut [ValueId],
        score: &mut Cost,
        depth: usize,
    ) -> Option<()> {
        for value in values {
            *value = self.quote(*value, score, depth)?;
        }

        Some(())
    }

    fn quote(&mut self, value: ValueId, score: &mut Cost, depth: usize) -> Option<ValueId> {
        self.tick()?;
        if depth > 48 || score.structure > QUOTE_LIMIT {
            return None;
        }

        if let Some(level) = self.shared.borrow_mut().get_mut(&value) {
            if self.level != *level {
                return None;
            }
            *level = usize::MAX;
        }

        let initial_score = score.structure;
        let depth = depth + 1;
        let (normal, cost) = match self.values[value] {
            Value::Method { hint, member } if hint != InlineHint::Explicit(usize::MAX) => {
                return self.quote(member, score, depth);
            }
            Value::Saved { original, .. } | Value::DirectProjection { value: original } => {
                return self.quote(original, score, depth);
            }
            Value::Original { expression: id } => {
                let original = cost(&self.context.storage, id, COST_LIMIT);
                score.structure += original.structure;
                score.text += original.text;
                return Some(value);
            }
            Value::Global { ref global } => {
                self.visible(global)?;
                score.globals.push(global.id);
                score.structure += 1;
                return Some(value);
            }
            Value::Local { ref parameter, origin } => {
                *self.uses.borrow_mut().entry(parameter.id).or_default() += 1;
                score.structure += 1;
                return Some(
                    self.values.alloc(Value::Local { parameter: parameter.clone(), origin }),
                );
            }
            Value::Literal { ref literal, .. } => {
                score.add_literal(literal);
                return Some(value);
            }
            Value::Trivial | Value::Evidence { .. } => {
                score.structure += 1;
                return Some(value);
            }
            Value::Closure { ref environment, ref patterns, offset, body, kind } => {
                let patterns = Arc::clone(patterns);
                let patterns = patterns.get(offset..)?;
                let mut inner = environment.nested(patterns.len());
                let storage = self.storage(inner.module.as_deref());
                let mut parameters = Vec::with_capacity(patterns.len());
                for pattern in patterns {
                    let fresh = match &storage[*pattern].kind {
                        PatternKind::Variable(parameter) | PatternKind::Named { parameter, .. } => {
                            self.fresh(SmolStr::clone(&parameter.name), parameter.representation)?
                        }
                        PatternKind::Wildcard => {
                            self.fresh("arg".into(), Representation::Uniform)?
                        }
                        _ => return None,
                    };

                    let local = self
                        .values
                        .alloc(Value::Local { parameter: Parameter::clone(&fresh), origin: None });
                    if !self.match_pattern(storage, &mut inner.bindings, *pattern, local)? {
                        return None;
                    }
                    parameters.push(fresh);
                }

                let level = self.level;
                self.level = level + 1;
                let body = self.evaluate(&inner, body)?;
                let body = self.quote(body, score, depth)?;
                self.level = level;

                (Value::Lambda { parameters, body, kind }, 3 * patterns.len())
            }
            Value::Recursive { ref binding, body } => {
                let callbacks = self.callbacks;
                let mut binding = binding.clone();
                binding.value = self.quote(binding.value, score, depth)?;
                if !self.reify_method && self.callbacks == callbacks {
                    return None;
                }

                if self.specialize_workers {
                    self.merge_worker(&binding.parameter, binding.value);
                }

                (Value::Recursive { binding, body: self.quote(body, score, depth)? }, 4)
            }
            Value::Let { ref binding, body } => {
                let LocalBinding { parameter, value: rhs, origin } = binding.clone();
                let bound = |value: &Value| {
                    let Value::Local { parameter: local, .. } = value else { return false };
                    local.id == parameter.id
                };

                if bound(&self.values[body]) {
                    return self.quote(rhs, score, depth);
                }

                let substitute_callee = self.can_substitute_callee(rhs);
                let (rhs, body) = if let Some((callback, ..)) = self.stable_adapter(rhs) {
                    let body = self.quote(body, score, depth)?;
                    if self.uses.borrow().get(&parameter.id) == Some(&0) {
                        self.detach_callback(callback);
                        return Some(body);
                    }

                    (self.quote(rhs, score, depth)?, body)
                } else {
                    (self.quote(rhs, score, depth)?, self.quote(body, score, depth)?)
                };

                let substitute_callee =
                    substitute_callee && !self.new_detached.contains(&parameter.id);
                let mut binding_cost = 4;

                if self.uses.borrow().get(&parameter.id) == Some(&1) {
                    let small_bind = score.structure - initial_score <= 32;
                    let bound = |id: &ValueId| bound(&self.values[*id]);
                    let demanded = |value: &&ValueId| bound(value) || !self.stable(**value);
                    let effect = |value: &ValueId| match &self.values[*value] {
                        Value::Original { expression: id } => {
                            matches!(self.context.storage[*id].kind, ExpressionKind::Effect { .. })
                        }
                        Value::EffectCall { .. } | Value::Bind { .. } => true,
                        _ => false,
                    };

                    let mut in_argument = false;
                    let mut position = body;

                    loop {
                        if bound(&position) {
                            if position != body {
                                self.values[position] = self.values[rhs].clone();
                            }
                            score.structure -= 1;
                            return Some(if position == body { rhs } else { body });
                        }

                        if in_argument
                            && !substitute_callee
                            && let Value::Call { function, .. } = &self.values[position]
                            && bound(function)
                        {
                            self.new_detached.push(parameter.id);
                            let binding = LocalBinding { parameter, value: rhs, origin };
                            let call =
                                std::mem::replace(&mut self.values[position], Value::Trivial);
                            let call = self.values.alloc(call);
                            self.values[position] = Value::Let { binding, body: call };
                            score.structure += binding_cost;
                            return Some(body);
                        }

                        let next = match &self.values[position] {
                            Value::Void { action: Some(first), origin: call }
                                if *call == origin || (bound(first) && effect(&rhs)) =>
                            {
                                Some(first)
                            }
                            Value::Bind { action: first, body: then, origin: call, .. }
                                if bound(first)
                                    && (effect(&rhs)
                                        || (*call == origin && (effect(then) || small_bind))) =>
                            {
                                Some(first)
                            }
                            Value::Let { binding, body } => match &self.values[binding.value] {
                                Value::Global { global }
                                    if file(global.id) != self.context.file_id =>
                                {
                                    Some(body)
                                }
                                _ => Some(&binding.value),
                            },
                            Value::Project { record: first, .. }
                            | Value::Unary { value: first, .. }
                            | Value::Branch { condition: first, .. }
                            | Value::Binary {
                                operator: BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr,
                                left: first,
                                ..
                            } => Some(first),
                            Value::Binary { left, right, .. }
                            | Value::Index { array: left, index: right } => {
                                [left, right].into_iter().find(demanded)
                            }
                            Value::Call { function, arguments, uncurried, .. } => {
                                if bound(function) && (*uncurried || !substitute_callee) {
                                    let projection = match &self.values[rhs] {
                                        Value::Original { expression: id } => matches!(
                                            self.context.storage[*id].kind,
                                            ExpressionKind::Project { .. }
                                        ),
                                        _ => self.is_record_projection(rhs),
                                    };
                                    if projection {
                                        binding_cost = 1;
                                    }

                                    break;
                                }

                                let count = if *uncurried { arguments.len() } else { 1 };
                                in_argument = self.stable(*function);

                                std::iter::once(function)
                                    .chain(arguments.iter().take(count))
                                    .find(demanded)
                            }
                            Value::Case { scrutinees: values, .. }
                            | Value::Construct { arguments: values, .. }
                            | Value::Array { items: values } => values.iter().find(demanded),
                            Value::Record { fields } | Value::Update { base: None, fields } => {
                                fields.iter().map(|(_, value)| value).find(demanded)
                            }
                            _ => None,
                        };
                        let Some(next) = next else { break };
                        position = *next;
                    }
                }

                if !substitute_callee {
                    self.new_detached.push(parameter.id);
                }

                let binding = LocalBinding { parameter, value: rhs, origin };
                (Value::Let { binding, body }, binding_cost)
            }
            Value::Call { function, ref arguments, uncurried, synthetic, origin } => {
                let mut arguments = arguments.clone();
                let function = self.quote(function, score, depth)?;
                let cost = if uncurried && !synthetic { 1 } else { arguments.len().max(1) * 2 };
                self.quote_values(&mut arguments, score, depth)?;

                let call = Value::Call { function, arguments, uncurried, synthetic, origin };

                (self.detach_call(call)?, cost)
            }
            Value::Construct { ref constructor, ref arguments } => {
                self.visible(constructor)?;
                let constructor = constructor.clone();
                let mut arguments = arguments.clone();
                self.quote_values(&mut arguments, score, depth)?;
                (Value::Construct { constructor, arguments }, 2)
            }
            Value::Array { ref items } => {
                let mut items = items.clone();
                self.quote_values(&mut items, score, depth)?;
                (Value::Array { items }, 1)
            }
            Value::Record { ref fields } | Value::Update { ref fields, .. } => {
                let mut fields = fields.clone();
                let base = match self.values[value] {
                    Value::Update { base: Some(record), .. } => {
                        Some(self.quote(record, score, depth)?)
                    }
                    _ => None,
                };
                for (_, field) in &mut fields {
                    *field = self.quote(*field, score, depth)?;
                }

                let size = 1 + fields.len() * 3;
                match &self.values[value] {
                    Value::Update { .. } => {
                        score.updates = true;
                        (Value::Update { base, fields }, size)
                    }
                    _ => (Value::Record { fields }, size),
                }
            }
            Value::Write { record, ref field, value } => {
                let field = field.clone();
                let record = self.quote(record, score, depth)?;
                (Value::Write { record, field, value: self.quote(value, score, depth)? }, 3)
            }
            Value::Project { record, ref field } => {
                let field = field.clone();
                let size = 1 + field.name.len() / 3;
                (Value::Project { record: self.quote(record, score, depth)?, field }, size)
            }
            Value::Index { array, index } => (
                Value::Index {
                    array: self.quote(array, score, depth)?,
                    index: self.quote(index, score, depth)?,
                },
                1,
            ),
            Value::Branch { condition, then, else_ } => (
                Value::Branch {
                    condition: self.quote(condition, score, depth)?,
                    then: self.quote(then, score, depth)?,
                    else_: self.quote(else_, score, depth)?,
                },
                2,
            ),
            Value::Case { ref scrutinees, ref arms } => {
                let mut scrutinees = scrutinees.clone();
                let mut arms = arms.clone();
                let cost = case_cost(arms.len());
                self.quote_values(&mut scrutinees, score, depth)?;
                for (_, body, _) in &mut arms {
                    *body = self.quote(*body, score, depth)?;
                }

                (Value::Case { scrutinees, arms }, cost)
            }
            Value::Unary { operator, value } => {
                (Value::Unary { operator, value: self.quote(value, score, depth)? }, 1)
            }
            Value::Binary { operator, left, right } => (
                Value::Binary {
                    operator,
                    left: self.quote(left, score, depth)?,
                    right: self.quote(right, score, depth)?,
                },
                1,
            ),
            Value::Pure { value } => (Value::Pure { value: self.quote(value, score, depth)? }, 2),
            Value::Void { action: Some(action), origin } => {
                (Value::Void { action: Some(self.quote(action, score, depth)?), origin }, 3)
            }
            Value::Void { action: None, .. } => return None,
            Value::BindWith { action, continuation, origin } => {
                let action = self.quote(action, score, depth)?;
                let continuation = self.quote(continuation, score, depth)?;
                let (parameter, body, cost) = match &self.values[continuation] {
                    Value::Original { expression: id }
                        if let Some((parameter, body)) = self.context.effect_lambda(*id) =>
                    {
                        (parameter, self.values.alloc(Value::Original { expression: body }), 1)
                    }
                    Value::Original { expression: id } => {
                        let lambda = &self.context.storage[*id];
                        let ExpressionKind::Abstraction { parameters, body, .. } = &lambda.kind
                        else {
                            return None;
                        };
                        let [pattern] = parameters.as_ref() else { return None };

                        let (parameter, pattern) = match &self.context.storage[*pattern].kind {
                            PatternKind::Named { parameter, pattern } => {
                                (Parameter::clone(parameter), *pattern)
                            }
                            _ => {
                                (self.fresh("bindValue".into(), Representation::Uniform)?, *pattern)
                            }
                        };

                        let body = Value::LetPattern {
                            pattern,
                            parameter: Parameter::clone(&parameter),
                            body: *body,
                            origin: lambda.origin,
                        };
                        (parameter, self.values.alloc(body), 1)
                    }
                    Value::Lambda { parameters, body, kind: Lambda::Curried } => {
                        let [parameter] = parameters.as_slice() else { return None };
                        (Parameter::clone(parameter), *body, 1)
                    }
                    Value::Global { .. } | Value::Local { .. } => {
                        let parameter = self.fresh("bindValue".into(), Representation::Uniform)?;
                        let value = self.values.alloc(Value::Local {
                            parameter: Parameter::clone(&parameter),
                            origin: None,
                        });
                        let body = Value::Call {
                            function: continuation,
                            arguments: vec![value],
                            uncurried: false,
                            synthetic: false,
                            origin,
                        };

                        let body = self.detach_call(body)?;
                        (parameter, self.values.alloc(body), 4)
                    }
                    _ => return None,
                };

                (Value::Bind { action, parameter, body, origin }, cost)
            }
            Value::Bind { action, ref parameter, body, origin } => {
                let parameter = parameter.clone();
                let action = self.quote(action, score, depth)?;
                let level = self.level;
                self.level = level + 1;
                let body = self.quote(body, score, depth)?;
                self.level = level;

                (Value::Bind { action, parameter, body, origin }, 4)
            }
            Value::EffectCall { function, ref arguments, origin } => {
                let mut actual = arguments.clone();
                let function = self.quote(function, score, depth)?;
                self.quote_values(&mut actual, score, depth)?;
                (self.detach_call(Value::EffectCall { function, arguments: actual, origin })?, 3)
            }
            Value::Reflect { .. }
            | Value::Building { .. }
            | Value::Method { .. }
            | Value::Getter { .. }
            | Value::Primitive { .. }
            | Value::Lambda { .. }
            | Value::LetPattern { .. } => {
                return None;
            }
        };

        score.structure += cost;
        Some(self.values.alloc(normal))
    }
}
