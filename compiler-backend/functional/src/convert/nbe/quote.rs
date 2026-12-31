use std::rc::Rc;

use rustc_hash::FxHashSet;
use smol_str::SmolStr;

use crate::optimize::{EffectPosition, ExpressionReachability, for_each_expression_child};
use crate::tree::{
    BinaryOperator, DeclarationKind, ExpressionId, ExpressionKind, Field, FieldIdentity, Global,
    GlobalId, Guard, Literal, Parameter, PatternKind, Representation, Storage,
};

use super::super::inline::call;
use super::{
    Environment, Evaluator, InlineHint, Lambda, LocalBinding, Receiver, SharedValue, Value, file,
};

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

fn cost(storage: &Storage, root: ExpressionId) -> Cost {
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

        if cost.structure >= 96 {
            cost.structure = 96;
            break;
        }

        for_each_expression_child(kind, |child| pending.push(child));
    }

    cost
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    pub fn normal_form(
        &mut self,
        id: ExpressionId,
        first: bool,
        generated: Option<GlobalId>,
        position: EffectPosition,
    ) -> Option<SharedValue> {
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

                let body = Rc::new(Value::Original(arm.expression));
                match known.as_deref() {
                    Some(Value::Literal(Literal::Boolean(false), _)) => continue,
                    Some(Value::Literal(Literal::Boolean(true), _)) => {
                        let mut result = body;
                        for (test, value) in branches.into_iter().rev() {
                            result = Rc::new(Value::Branch(test, value, result));
                        }
                        return Some(result);
                    }
                    _ => branches.push((Rc::new(Value::Original(*test)), body)),
                }
            }
            return None;
        }

        let value = self.evaluate(&Environment::default(), id)?;
        if self.reductions.get() == 0 {
            return None;
        }

        if generated.is_some()
            && let Value::Project(_, field) = value.as_ref()
            && matches!(field.identity, FieldIdentity::Member(..))
        {
            return None;
        }

        let mut score = Cost::default();
        if let Some(global) = generated
            && let Value::Closure(environment, _, _, body, _) = value.as_ref()
            && environment.module.is_some()
            && environment.bindings.is_empty()
            && matches!(
                self.storage(environment)[*body].kind,
                ExpressionKind::Let { recursive: true, .. }
            )
            && self.can_extract_method(id, global, &value)
        {
            self.reify_method = true;
            self.shared.borrow_mut().remove(&Rc::as_ptr(&value));
            let normal = self.quote(&value, &mut score, 0)?;
            return (score.structure + score.text <= 60).then_some(normal);
        }

        if let Some(uses) = generated.and_then(|id| self.definitions.closure_uses.get(&id))
            && let Value::Closure(environment, _, _, body, Lambda::Curried) = value.as_ref()
            && environment.module.is_some()
            && matches!(
                self.storage(environment)[*body].kind,
                ExpressionKind::Let { recursive: true, .. }
            )
            && let ExpressionKind::Application { arguments, .. } = &storage[id].kind
            && let &[argument] = arguments.as_ref()
            && let ExpressionKind::Global { global } = &storage[argument].kind
            && let Some(operand) = self.ordering_operand(global, 8)
        {
            self.ordering = Some((global.id, operand));
            let normal = self.quote(&value, &mut score, 0)?;
            if score.structure + score.text > (uses * 5).min(60) {
                return None;
            }

            let evidence = LocalBinding {
                parameter: self.fresh("ordering".into(), Representation::Heap)?,
                value: Rc::new(Value::Original(argument)),
                origin: storage[argument].origin,
            };
            return Some(Rc::new(Value::Let(evidence, normal)));
        }

        let preferred = self.preferred.get();
        let normal = self.quote(&value, &mut score, 0)?;

        if self.built_record.get() || score.updates {
            self.preserve_initializers(id, &score.globals)?;
        }

        if position == EffectPosition::Executed && matches!(normal.as_ref(), Value::EffectCall(..))
        {
            score.structure = score.structure.saturating_sub(2);
        }

        let costs = || {
            let original = cost(storage, id);
            let extra_text = score.text.saturating_sub(original.text);
            (score.structure + extra_text, original.structure)
        };

        if let ExpressionKind::Case { alternatives, .. } = &storage[id].kind {
            if !self.simplified_match.get() {
                return None;
            }

            let (score, original) = costs();
            return (score < original - 1 + case_cost(alternatives.len())).then_some(normal);
        }

        let partial = matches!(value.as_ref(), Value::Closure(_, _, offset, ..) if *offset > 0);
        let preferred =
            preferred && !self.expanded_match.get() && matches!(normal.as_ref(), Value::Lambda(..));

        if !first || (partial && !self.forced.get() && !preferred && !self.built_record.get()) {
            let (score, original) = costs();
            return (score < original).then_some(normal);
        }

        let mut result = normal.as_ref();
        while let Value::Let(_, body) = result {
            result = body.as_ref();
        }

        if generated.is_some()
            && let Value::Lambda(_, body, _) = result
            && matches!(body.as_ref(), Value::Recursive(..))
        {
            return (score.structure + score.text <= 60).then_some(normal);
        }

        let growth = if self.forced.get() {
            80
        } else if self.built_record.get() {
            32
        } else if matches!(result, Value::Lambda(_, _, Lambda::Uncurried))
            && self.simplified_match.get()
            && !self.expanded_match.get()
        {
            24 + 12 * self.callbacks.get().min(4)
        } else if matches!(result, Value::Recursive(..)) {
            let savings = 12 * self.callbacks.get() + 2 * self.reductions.get().min(6);
            (savings + self.removed_function_cost(id)).min(64)
        } else if self.reductions.get() >= 16
            && let Value::Binary(_, _, right) = result
            && (self.stable(right)
                || (!self.expanded_match.get()
                    && matches!(
                        right.as_ref(),
                        Value::Binary(BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr, ..)
                    )))
        {
            60
        } else if self.expanded_match.get() {
            return None;
        } else if preferred {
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
                    ExpressionKind::Construct { arguments, .. } if arguments.is_empty() => (),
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

        cost(storage, value).structure
    }

    fn can_extract_method(
        &self,
        root: ExpressionId,
        method: GlobalId,
        value: &SharedValue,
    ) -> bool {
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

        let member = self.shared.borrow().values().any(|(record, _)| {
            let Some(fields) = record.dictionary() else { return false };
            fields.len() > 1 && fields.iter().any(|(_, field)| Rc::ptr_eq(field, value))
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

        match self.context.queries.foreign_constant(id, &declaration.global.item_name) {
            Ok(true) => {
                self.definitions.foreign.borrow_mut().insert(global.id);
                Some(())
            }
            Ok(false) => None,
            Err(error) => {
                self.definitions.error.replace(Some(error));
                None
            }
        }
    }

    pub fn is_qualified(&self, value: &SharedValue) -> bool {
        self.qualified.borrow().iter().any(|head| Rc::ptr_eq(head, value))
    }

    pub fn needs_detachment(&self, value: &SharedValue) -> bool {
        let Value::Global(global) = value.as_ref() else { return false };
        file(global.id) != self.context.file_id
            && !self.is_qualified(value)
            && self.changes_receiver(global, Receiver::Detached)
    }

    pub fn changes_receiver(&self, global: &Global, receiver: Receiver) -> bool {
        let mut id = global.id;
        for _ in self.depth.get()..48 {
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
                return match self.context.queries.foreign_ignores_receiver(file(id), name) {
                    Ok(independent) => !independent,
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

    fn detach_call(&self, mut call: Value) -> Option<Value> {
        let (function, origin) = match &mut call {
            Value::Call { function, origin, .. } | Value::EffectCall(function, _, origin) => {
                (function, *origin)
            }
            _ => return Some(call),
        };
        if !self.needs_detachment(function) {
            return Some(call);
        }

        let Value::Global(global) = function.as_ref() else { return None };
        let parameter = self.fresh(SmolStr::clone(&global.item_name), Representation::Heap)?;
        let local = Rc::new(Value::Local(Parameter::clone(&parameter), origin));
        let value = std::mem::replace(function, local);
        let binding = LocalBinding { parameter, value, origin };

        Some(Value::Let(binding, Rc::new(call)))
    }

    fn can_substitute_callee(&self, value: &Value) -> bool {
        match value {
            Value::Original(id) => {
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
            Value::DirectProjection(_) => true,
            Value::Project(_, field) => matches!(field.identity, FieldIdentity::Member(..)),
            _ => false,
        }
    }

    fn quote(&self, value: &SharedValue, score: &mut Cost, depth: usize) -> Option<SharedValue> {
        self.tick()?;
        if depth > 48 || score.structure > 176 {
            return None;
        }

        if let Some((_, level)) = self.shared.borrow_mut().get_mut(&Rc::as_ptr(value)) {
            if self.level.get() != *level {
                return None;
            }
            *level = usize::MAX;
        }

        let initial_score = score.structure;
        let mut child = |value: &SharedValue| self.quote(value, score, depth + 1);
        let (normal, cost) = match value.as_ref() {
            Value::Method(hint, member) if *hint != InlineHint::Explicit(usize::MAX) => {
                return child(member);
            }
            Value::Saved(original, _) | Value::DirectProjection(original) => {
                return child(original);
            }
            Value::Original(id) => {
                let original = cost(&self.context.storage, *id);
                score.structure += original.structure;
                score.text += original.text;
                return Some(Rc::clone(value));
            }
            Value::Global(global) => {
                self.visible(global)?;
                score.globals.push(global.id);
                score.structure += 1;
                return Some(Rc::clone(value));
            }
            Value::Local(parameter, _) => {
                *self.uses.borrow_mut().entry(parameter.id).or_default() += 1;
                score.structure += 1;
                return Some(Rc::clone(value));
            }
            Value::Literal(literal, _) => {
                score.add_literal(literal);
                return Some(Rc::clone(value));
            }
            Value::Trivial | Value::Evidence(_) => {
                score.structure += 1;
                return Some(Rc::clone(value));
            }
            Value::Closure(environment, patterns, offset, body, kind) => {
                let storage = self.storage(environment);
                let patterns = patterns.get(*offset..)?;
                let mut inner = environment.nested(patterns.len());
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

                    let local = Rc::new(Value::Local(Parameter::clone(&fresh), None));
                    if !self.match_pattern(storage, &mut inner.bindings, *pattern, &local)? {
                        return None;
                    }
                    parameters.push(fresh);
                }

                let level = self.level.get();
                self.level.set(level + 1);
                let body = child(&self.evaluate(&inner, *body)?)?;
                self.level.set(level);

                (Value::Lambda(parameters, body, *kind), 3 * patterns.len())
            }
            Value::Recursive(binding, body) => {
                let callbacks = self.callbacks.get();
                let value = child(&binding.value)?;
                if !self.reify_method && self.callbacks.get() == callbacks {
                    return None;
                }

                let binding = LocalBinding { value, ..LocalBinding::clone(binding) };
                (Value::Recursive(binding, child(body)?), 4)
            }
            Value::Let(binding, body) => {
                let LocalBinding { parameter, value: rhs, origin } = binding;
                let bound = |value: &SharedValue| {
                    let Value::Local(local, _) = value.as_ref() else { return false };
                    local.id == parameter.id
                };

                if bound(body) {
                    return child(rhs);
                }

                let substitute_callee = self.can_substitute_callee(rhs);
                let (rhs, mut body) = if let Some((callback, ..)) = self.stable_adapter(rhs) {
                    let body = child(body)?;
                    if self.uses.borrow().get(&parameter.id) == Some(&0) {
                        self.detach_callback(callback);
                        return Some(body);
                    }

                    (child(rhs)?, body)
                } else {
                    (child(rhs)?, child(body)?)
                };

                let substitute_callee =
                    substitute_callee && !self.new_detached.borrow().contains(&parameter.id);
                let mut binding_cost = 4;

                if self.uses.borrow().get(&parameter.id) == Some(&1) {
                    let small_bind = score.structure - initial_score <= 32;
                    let demanded = |value: &&mut SharedValue| bound(value) || !self.stable(value);
                    let effect = |value: &SharedValue| match value.as_ref() {
                        Value::Original(id) => {
                            matches!(self.context.storage[*id].kind, ExpressionKind::Effect { .. })
                        }
                        Value::EffectCall(..) | Value::Bind(..) => true,
                        _ => false,
                    };

                    let mut in_argument = false;
                    let mut position = &mut body;

                    loop {
                        if bound(position) {
                            *position = rhs;
                            score.structure -= 1;
                            return Some(body);
                        }

                        if in_argument
                            && !substitute_callee
                            && let Value::Call { function, .. } = position.as_ref()
                            && bound(function)
                        {
                            self.new_detached.borrow_mut().push(parameter.id);
                            let binding =
                                LocalBinding { value: rhs, ..LocalBinding::clone(binding) };
                            *position = Rc::new(Value::Let(binding, Rc::clone(position)));
                            score.structure += binding_cost;
                            return Some(body);
                        }

                        let Some(value) = Rc::get_mut(position) else { break };
                        let next = match value {
                            Value::Void(Some(first), call)
                                if call == origin || (bound(first) && effect(&rhs)) =>
                            {
                                Some(first)
                            }
                            Value::Bind(first, _, then, call)
                                if bound(first)
                                    && (effect(&rhs)
                                        || (call == origin && (effect(then) || small_bind))) =>
                            {
                                Some(first)
                            }
                            Value::Let(binding, body) => match binding.value.as_ref() {
                                Value::Global(global)
                                    if file(global.id) != self.context.file_id =>
                                {
                                    Some(body)
                                }
                                _ => Some(&mut binding.value),
                            },
                            Value::Project(first, _)
                            | Value::Unary(_, first)
                            | Value::Branch(first, _, _)
                            | Value::Binary(
                                BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr,
                                first,
                                _,
                            ) => Some(first),
                            Value::Binary(_, left, right) | Value::Index(left, right) => {
                                [left, right].into_iter().find(demanded)
                            }
                            Value::Call { function, arguments, uncurried, .. } => {
                                if bound(function) && (*uncurried || !substitute_callee) {
                                    let projection = match rhs.as_ref() {
                                        Value::Original(id) => matches!(
                                            self.context.storage[*id].kind,
                                            ExpressionKind::Project { .. }
                                        ),
                                        value => value.is_record_projection(),
                                    };
                                    if projection {
                                        binding_cost = 1;
                                    }

                                    break;
                                }

                                let count = if *uncurried { arguments.len() } else { 1 };
                                in_argument = self.stable(function);

                                std::iter::once(function)
                                    .chain(arguments.iter_mut().take(count))
                                    .find(demanded)
                            }
                            Value::Case(values, _)
                            | Value::Construct(_, values)
                            | Value::Array(values) => values.iter_mut().find(demanded),
                            Value::Record(fields) | Value::Update(None, fields) => {
                                fields.iter_mut().map(|(_, value)| value).find(demanded)
                            }
                            _ => None,
                        };
                        let Some(next) = next else { break };
                        position = next;
                    }
                }

                if !substitute_callee {
                    self.new_detached.borrow_mut().push(parameter.id);
                }

                let binding = LocalBinding {
                    parameter: Parameter::clone(parameter),
                    value: rhs,
                    origin: *origin,
                };
                (Value::Let(binding, body), binding_cost)
            }
            Value::Call { function, arguments, uncurried, synthetic, origin } => {
                let function = child(function)?;
                let cost = if *uncurried && !synthetic { 1 } else { arguments.len().max(1) * 2 };
                let arguments = arguments.iter().map(child).collect::<Option<_>>()?;

                let call = Value::Call {
                    function,
                    arguments,
                    uncurried: *uncurried,
                    synthetic: *synthetic,
                    origin: *origin,
                };

                (self.detach_call(call)?, cost)
            }
            Value::Construct(global, arguments) => {
                self.visible(global)?;
                (
                    Value::Construct(
                        Global::clone(global),
                        arguments.iter().map(child).collect::<Option<_>>()?,
                    ),
                    2,
                )
            }
            Value::Array(items) => {
                (Value::Array(items.iter().map(child).collect::<Option<_>>()?), 1)
            }
            Value::Record(fields) | Value::Update(_, fields) => {
                let base = match value.as_ref() {
                    Value::Update(Some(record), _) => Some(child(record)?),
                    _ => None,
                };
                let fields =
                    fields.iter().map(|(field, value)| Some((Field::clone(field), child(value)?)));
                let fields: Vec<_> = fields.collect::<Option<_>>()?;
                let size = 1 + fields.len() * 3;
                match value.as_ref() {
                    Value::Update(..) => {
                        score.updates = true;
                        (Value::Update(base, fields), size)
                    }
                    _ => (Value::Record(fields), size),
                }
            }
            Value::Write(record, field, value) => {
                (Value::Write(child(record)?, Field::clone(field), child(value)?), 3)
            }
            Value::Project(record, field) => {
                (Value::Project(child(record)?, Field::clone(field)), 1 + field.name.len() / 3)
            }
            Value::Index(array, index) => (Value::Index(child(array)?, child(index)?), 1),
            Value::Branch(condition, then, else_) => {
                (Value::Branch(child(condition)?, child(then)?, child(else_)?), 2)
            }
            Value::Case(values, arms) => {
                let values = values.iter().map(&mut child).collect::<Option<_>>()?;
                let branches = arms.iter().map(|(pattern, value, origin)| {
                    Some((pattern.clone(), child(value)?, *origin))
                });
                (Value::Case(values, branches.collect::<Option<_>>()?), case_cost(arms.len()))
            }
            Value::Unary(operator, value) => (Value::Unary(*operator, child(value)?), 1),
            Value::Binary(operator, left, right) => {
                (Value::Binary(*operator, child(left)?, child(right)?), 1)
            }
            Value::Pure(value) => (Value::Pure(child(value)?), 2),
            Value::Void(Some(action), origin) => (Value::Void(Some(child(action)?), *origin), 3),
            Value::Void(None, _) => return None,
            Value::BindWith(action, continuation, origin) => {
                let action = child(action)?;
                let continuation = child(continuation)?;
                let (parameter, body, cost) = match continuation.as_ref() {
                    Value::Original(id)
                        if let Some((parameter, body)) = self.context.effect_lambda(*id) =>
                    {
                        (parameter, Rc::new(Value::Original(body)), 1)
                    }
                    Value::Original(id) => {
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

                        let body = Value::LetPattern(
                            pattern,
                            Parameter::clone(&parameter),
                            *body,
                            lambda.origin,
                        );
                        (parameter, Rc::new(body), 1)
                    }
                    Value::Lambda(parameters, body, Lambda::Curried) => {
                        let [parameter] = parameters.as_slice() else { return None };
                        (Parameter::clone(parameter), Rc::clone(body), 1)
                    }
                    Value::Global(_) | Value::Local(..) => {
                        let parameter = self.fresh("bindValue".into(), Representation::Uniform)?;
                        let value = Rc::new(Value::Local(Parameter::clone(&parameter), None));
                        let body = Value::Call {
                            function: continuation,
                            arguments: vec![value],
                            uncurried: false,
                            synthetic: false,
                            origin: *origin,
                        };

                        (parameter, Rc::new(self.detach_call(body)?), 4)
                    }
                    _ => return None,
                };

                (Value::Bind(action, parameter, body, *origin), cost)
            }
            Value::Bind(action, parameter, body, origin) => {
                let action = child(action)?;
                let level = self.level.get();
                self.level.set(level + 1);
                let body = child(body)?;
                self.level.set(level);

                (Value::Bind(action, Parameter::clone(parameter), body, *origin), 4)
            }
            Value::EffectCall(function, arguments, origin) => {
                let function = child(function)?;
                let actual = arguments.iter().map(child).collect::<Option<_>>()?;
                (self.detach_call(Value::EffectCall(function, actual, *origin))?, 3)
            }
            Value::Reflect(_)
            | Value::Building(..)
            | Value::Method(..)
            | Value::Getter(_)
            | Value::Primitive(_)
            | Value::Lambda(..)
            | Value::LetPattern(..) => {
                return None;
            }
        };

        score.structure += cost;
        Some(Rc::new(normal))
    }
}
