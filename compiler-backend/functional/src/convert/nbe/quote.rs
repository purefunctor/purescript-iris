use super::*;

fn case_cost(arms: usize) -> usize {
    6 + 4 * arms
}

#[derive(Default)]
struct Cost {
    structure: usize,
    text: usize,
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

impl<Q> Eval<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    pub(super) fn normal_form(
        &mut self,
        id: ExpressionId,
        first: bool,
        generated: Option<GlobalId>,
        position: EffectPosition,
    ) -> Option<V> {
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
                    ExpressionKind::Literal { .. } => self.eval(&Env::default(), *test),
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

        let value = self.eval(&Env::default(), id)?;
        if self.reductions.get() == 0 {
            return None;
        }

        let mut score = Cost::default();
        if let Some(global) = generated
            && let Value::Closure(env, _, _, body, _) = value.as_ref()
            && env.module.is_some()
            && env.bindings.is_empty()
            && matches!(self.storage(env)[*body].kind, ExpressionKind::Let { recursive: true, .. })
            && self.can_extract_method(id, global, &value)
        {
            self.reify_method = true;
            self.shared.borrow_mut().remove(&Rc::as_ptr(&value));
            let normal = self.quote(&value, &mut score, 0)?;
            return (score.structure + score.text <= 60).then_some(normal);
        }

        let normal = self.quote(&value, &mut score, 0)?;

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

        if !first {
            let (score, original) = costs();
            return (score < original).then_some(normal);
        }

        let mut result = normal.as_ref();
        while let Value::Let(_, body) = result {
            result = body.as_ref();
        }

        let growth = if self.forced.get() {
            80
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
        } else {
            0
        };

        let (score, original) = costs();
        (score <= original + growth).then_some(normal)
    }

    fn removed_function_cost(&self, root: ExpressionId) -> usize {
        use ExpressionKind as E;

        let storage = &self.context.storage;
        let Some((head, _, _)) = super::super::inline::call(storage, root) else { return 0 };
        let E::Global { global } = &storage[head].kind else { return 0 };
        let Some(&index) = self.defs.indices.borrow().get(&global.id) else { return 0 };
        if file(global.id) != self.context.file_id {
            return 0;
        }

        let declaration = &self.defs.local[index];
        let DeclarationKind::Value(value) = declaration.kind else { return 0 };
        if declaration.exported
            || !matches!(storage[value].kind, E::Abstraction { .. })
            || !self.exclusive_use(root, global.id, None)
        {
            return 0;
        }

        cost(storage, value).structure
    }

    fn can_extract_method(&self, root: ExpressionId, method: GlobalId, value: &V) -> bool {
        use ExpressionKind as E;

        let storage = &self.context.storage;
        let E::Application { arguments, .. } = &storage[root].kind else { return false };
        let [argument] = arguments.as_ref() else { return false };
        let E::Global { global: dictionary } = &storage[*argument].kind else { return false };
        if !matches!(dictionary.id, GlobalId::Instance(_)) {
            return false;
        }

        let member = self.shared.borrow().values().any(|(record, _)| {
            let Some(fields) = record.dictionary() else { return false };
            fields.len() > 1 && fields.iter().any(|(_, v)| Rc::ptr_eq(v, value))
        });
        member && self.exclusive_use(root, dictionary.id, Some(method))
    }

    fn exclusive_use(
        &self,
        root: ExpressionId,
        target: GlobalId,
        method: Option<GlobalId>,
    ) -> bool {
        use ExpressionKind as E;

        let storage = &self.context.storage;
        let mut pending = Vec::new();
        for declaration in self.defs.local {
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
            if let E::Global { global } = kind
                && (Some(global.id) == method || global.id == target)
            {
                return false;
            }

            if let E::Application { function, arguments, .. } = kind
                && let E::Global { global } = &storage[*function].kind
                && Some(global.id) == method
            {
                pending.extend(arguments.iter().copied());
                continue;
            }

            for_each_expression_child(kind, |child| pending.push(child));
        }

        true
    }

    pub(super) fn visible(&self, g: &Global) -> Option<()> {
        let id = file(g.id);
        if id == self.context.file_id {
            return Some(());
        }

        let module = self.module(id)?;
        let index = *self.defs.indices.borrow().get(&g.id)?;
        let decl = &module.declarations[index];
        if decl.exported {
            return Some(());
        }

        if !matches!(decl.kind, DeclarationKind::Foreign { .. }) {
            return None;
        }

        match self.context.queries.foreign_constant(id, &decl.global.item_name) {
            Ok(true) => {
                self.defs.foreign.borrow_mut().insert(g.id);
                Some(())
            }
            Ok(false) => None,
            Err(error) => {
                self.defs.error.replace(Some(error));
                None
            }
        }
    }

    fn quote(&self, v: &V, score: &mut Cost, depth: usize) -> Option<V> {
        self.tick()?;
        if depth > 48 || score.structure > 176 {
            return None;
        }

        if let Some((_, level)) = self.shared.borrow_mut().get_mut(&Rc::as_ptr(v)) {
            if self.level.get() != *level {
                return None;
            }
            *level = usize::MAX;
        }

        let initial_score = score.structure;
        let mut child = |v: &V| self.quote(v, score, depth + 1);
        let (normal, cost) = match v.as_ref() {
            Value::Saved(original, _) => return child(original),
            Value::Original(id) => {
                let original = cost(&self.context.storage, *id);
                score.structure += original.structure;
                score.text += original.text;
                return Some(v.clone());
            }
            Value::Global(g) => {
                self.visible(g)?;
                score.structure += 1;
                return Some(v.clone());
            }
            Value::Local(p, _) => {
                *self.uses.borrow_mut().entry(p.id).or_default() += 1;
                score.structure += 1;
                return Some(v.clone());
            }
            Value::Literal(literal, _) => {
                score.add_literal(literal);
                return Some(v.clone());
            }
            Value::Trivial | Value::Evidence(_) => {
                score.structure += 1;
                return Some(v.clone());
            }
            Value::Closure(env, patterns, offset, body, kind) => {
                let storage = self.storage(env);
                let patterns = &patterns[*offset..];
                let mut inner = env.nested(patterns.len());
                let mut parameters = Vec::with_capacity(patterns.len());
                for pat in patterns {
                    let param = match &storage[*pat].kind {
                        PatternKind::Variable(p) => self.fresh(p.name.clone(), p.representation)?,
                        PatternKind::Wildcard => {
                            self.fresh("arg".into(), Representation::Uniform)?
                        }
                        _ => return None,
                    };

                    let local = Rc::new(Value::Local(param.clone(), None));
                    self.match_pattern(storage, &mut inner.bindings, *pat, &local)?;
                    parameters.push(param);
                }

                let level = self.level.get();
                self.level.set(level + 1);
                let body = child(&self.eval(&inner, *body)?)?;
                self.level.set(level);

                (Value::Lambda(parameters, body, *kind), 3 * patterns.len())
            }
            Value::Recursive(binding, body) => {
                let callbacks = self.callbacks.get();
                let value = child(&binding.value)?;
                if !self.reify_method && self.callbacks.get() == callbacks {
                    return None;
                }

                let binding = LocalBinding { value, ..binding.clone() };
                (Value::Recursive(binding, child(body)?), 4)
            }
            Value::Let(binding, body) => {
                let LocalBinding { parameter: p, value: rhs, origin } = binding;
                let bound =
                    |value: &V| matches!(value.as_ref(), Value::Local(x, _) if x.id == p.id);
                if bound(body) {
                    return child(rhs);
                }

                let rhs = child(rhs)?;
                let mut body = child(body)?;

                if self.uses.borrow().get(&p.id) == Some(&1) {
                    let small_bind = score.structure - initial_score <= 32;
                    let demanded = |v: &&mut V| bound(v) || !self.stable(v);
                    let effect = |v: &V| match v.as_ref() {
                        Value::Original(id) => {
                            matches!(self.context.storage[*id].kind, ExpressionKind::Effect { .. })
                        }
                        Value::EffectCall(..) | Value::Bind(..) => true,
                        _ => false,
                    };

                    let mut position = &mut body;
                    loop {
                        if bound(position) {
                            *position = rhs;
                            score.structure -= 1;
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
                            Value::Let(LocalBinding { value: first, .. }, _)
                            | Value::Project(first, _)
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
                            Value::Call(f, args, uncurried, ..) => {
                                let count = if *uncurried { args.len() } else { 1 };
                                std::iter::once(f).chain(args.iter_mut().take(count)).find(demanded)
                            }
                            Value::Case(values, _)
                            | Value::Construct(_, values)
                            | Value::Array(values) => values.iter_mut().find(demanded),
                            Value::Record(fields) => {
                                fields.iter_mut().map(|(_, v)| v).find(demanded)
                            }
                            _ => None,
                        };
                        let Some(next) = next else { break };
                        position = next;
                    }
                }

                let binding = LocalBinding { parameter: p.clone(), value: rhs, origin: *origin };
                (Value::Let(binding, body), 4)
            }
            Value::Call(f, args, uncurried, synthetic, origin) => {
                let f = child(f)?;
                let actual = args.iter().map(child).collect::<Option<_>>()?;
                let cost = if *uncurried && !synthetic { 1 } else { args.len().max(1) * 2 };
                (Value::Call(f, actual, *uncurried, *synthetic, *origin), cost)
            }
            Value::Construct(g, args) => {
                self.visible(g)?;
                (Value::Construct(g.clone(), args.iter().map(child).collect::<Option<_>>()?), 2)
            }
            Value::Array(items) => {
                (Value::Array(items.iter().map(child).collect::<Option<_>>()?), 1)
            }
            Value::Record(fields) => {
                let fields = fields.iter().map(|(k, v)| Some((k.clone(), child(v)?)));
                let fields: Vec<_> = fields.collect::<Option<_>>()?;
                let size = 1 + fields.len() * 3;
                (Value::Record(fields), size)
            }
            Value::Project(record, field) => {
                (Value::Project(child(record)?, field.clone()), 1 + field.name.len() / 3)
            }
            Value::Index(a, b) => (Value::Index(child(a)?, child(b)?), 1),
            Value::Branch(a, b, c) => (Value::Branch(child(a)?, child(b)?, child(c)?), 2),
            Value::Case(values, arms) => {
                let values = values.iter().map(&mut child).collect::<Option<_>>()?;
                let branches =
                    arms.iter().map(|(pat, v, origin)| Some((pat.clone(), child(v)?, *origin)));
                (Value::Case(values, branches.collect::<Option<_>>()?), case_cost(arms.len()))
            }
            Value::Unary(op, a) => (Value::Unary(*op, child(a)?), 1),
            Value::Binary(op, a, b) => (Value::Binary(*op, child(a)?, child(b)?), 1),
            Value::Pure(a) => (Value::Pure(child(a)?), 2),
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
                                (parameter.clone(), *pattern)
                            }
                            _ => {
                                (self.fresh("bindValue".into(), Representation::Uniform)?, *pattern)
                            }
                        };

                        let body =
                            Value::LetPattern(pattern, parameter.clone(), *body, lambda.origin);
                        (parameter, Rc::new(body), 1)
                    }
                    Value::Lambda(parameters, body, Lambda::Curried) => {
                        let [parameter] = parameters.as_slice() else { return None };
                        (parameter.clone(), body.clone(), 1)
                    }
                    Value::Global(_) | Value::Local(..) => {
                        let parameter = self.fresh("bindValue".into(), Representation::Uniform)?;
                        let value = Rc::new(Value::Local(parameter.clone(), None));
                        let body = Value::Call(continuation, vec![value], false, false, *origin);
                        (parameter, Rc::new(body), 4)
                    }
                    _ => return None,
                };

                (Value::Bind(action, parameter, body, *origin), cost)
            }
            Value::Bind(action, p, body, origin) => {
                let action = child(action)?;
                let level = self.level.get();
                self.level.set(level + 1);
                let body = child(body)?;
                self.level.set(level);

                (Value::Bind(action, p.clone(), body, *origin), 4)
            }
            Value::EffectCall(f, args, origin) => {
                let f = child(f)?;
                let actual = args.iter().map(child).collect::<Option<_>>()?;
                (Value::EffectCall(f, actual, *origin), 3)
            }
            Value::Reflect(_)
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

pub(super) fn emit<Q>(context: &mut Context<'_, Q>, v: &V) -> ConversionResult<ExpressionId>
where
    Q: checking::ExternalQueries,
{
    let origin = match v.as_ref() {
        Value::Local(_, origin)
        | Value::Literal(_, origin)
        | Value::Call(_, _, _, _, origin)
        | Value::EffectCall(_, _, origin)
        | Value::LetPattern(_, _, _, origin)
        | Value::Void(_, origin)
        | Value::Bind(_, _, _, origin) => *origin,
        _ => None,
    };
    context.with_origin(origin, |context| emit_expression(context, v))
}

fn emit_expression<Q>(context: &mut Context<'_, Q>, v: &V) -> ConversionResult<ExpressionId>
where
    Q: checking::ExternalQueries,
{
    use ExpressionKind as E;

    let kind = match v.as_ref() {
        Value::Original(id) => return Ok(*id),
        Value::Global(global) => {
            context.register_dependency(file(global.id), None)?;
            E::Global { global: global.clone() }
        }
        Value::Local(p, _) => E::Local { parameter: p.clone() },
        Value::LetPattern(pattern, parameter, body, _) => E::LetPattern {
            pattern: *pattern,
            value: context.expression(E::Local { parameter: parameter.clone() }),
            body: *body,
        },
        Value::Literal(literal, _) => E::Literal { literal: literal.clone() },
        Value::Evidence(evidence) => E::SynthesizedEvidence { evidence: evidence.clone() },
        Value::Trivial => E::TrivialEvidence,
        Value::Lambda(params, body, kind) => {
            let parameters =
                params.iter().map(|p| context.pattern(PatternKind::Variable(p.clone()))).collect();
            let body = emit(context, body)?;

            match kind {
                Lambda::Uncurried => E::UncurriedAbstraction { parameters, body },
                _ => E::Abstraction { parameters, body, implicit: *kind == Lambda::Implicit },
            }
        }
        Value::Let(local, body) | Value::Recursive(local, body) => {
            let recursive = matches!(v.as_ref(), Value::Recursive(..));
            let expression = context.with_origin(local.origin, |ctx| emit(ctx, &local.value))?;
            let binding = Binding {
                parameter: local.parameter.clone(),
                expression,
                source_order: 0,
                origin: local.origin.or(context.origin),
            };
            E::Let { recursive, bindings: Arc::from([binding]), body: emit(context, body)? }
        }
        Value::Call(f, args, uncurried, synthetic, _) => {
            let function = emit(context, f)?;
            let arguments =
                args.iter().map(|v| emit(context, v)).collect::<ConversionResult<_>>()?;

            if *uncurried {
                E::UncurriedApplication { function, arguments, synthetic: *synthetic }
            } else {
                E::Application { function, arguments, synthetic: *synthetic }
            }
        }
        Value::Construct(g, args) => {
            context.register_dependency(file(g.id), None)?;
            let constructor = context.expression(E::Constructor { global: g.clone() });
            let arguments =
                args.iter().map(|v| emit(context, v)).collect::<ConversionResult<_>>()?;
            E::Construct { constructor, arguments }
        }
        Value::Record(fields) => {
            let fields = fields.iter().map(|(field, v)| {
                Ok(RecordField { field: field.clone(), expression: emit(context, v)? })
            });
            E::Record { fields: fields.collect::<ConversionResult<_>>()? }
        }
        Value::Array(items) => E::Array {
            elements: items.iter().map(|v| emit(context, v)).collect::<ConversionResult<_>>()?,
        },
        Value::Project(v, field) => E::Project { record: emit(context, v)?, field: field.clone() },
        Value::Index(a, b) => E::Index { value: emit(context, a)?, index: emit(context, b)? },
        Value::Case(values, arms) => {
            let scrutinees =
                values.iter().map(|v| emit(context, v)).collect::<ConversionResult<_>>()?;
            let alternatives = arms.iter().map(|(patterns, v, origin)| {
                context.with_origin(*origin, |context| {
                    let patterns = patterns.iter().map(|p| p.emit(context));
                    Ok(CaseAlternative {
                        patterns: patterns.collect::<ConversionResult<_>>()?,
                        expression: emit(context, v)?,
                        origin: context.origin,
                    })
                })
            });
            E::Case { scrutinees, alternatives: alternatives.collect::<ConversionResult<_>>()? }
        }
        Value::Branch(a, b, c) => E::IfThenElse {
            condition: emit(context, a)?,
            then: emit(context, b)?,
            else_: emit(context, c)?,
        },
        Value::Unary(op, a) => E::Unary { operator: *op, value: emit(context, a)? },
        Value::Binary(op, a, b) => {
            E::Binary { operator: *op, left: emit(context, a)?, right: emit(context, b)? }
        }
        Value::Pure(a) => E::Effect { effect: EffectExpression::Pure(emit(context, a)?) },
        Value::Void(Some(action), _) => {
            let action = match action.as_ref() {
                Value::Local(..) => emit_expression(context, action)?,
                _ => emit(context, action)?,
            };
            let unit = context.unit_value()?.expect("void requires a known unit term");

            if context.storage[action].origin != context.origin
                && !matches!(context.storage[action].kind, E::Effect { .. })
            {
                let mut bindings = Vec::new();
                let local = context.let_bound_local(
                    action,
                    "action",
                    Representation::Heap,
                    &mut bindings,
                )?;
                let effect = context.void_effect(local, unit)?;
                let body = context.expression(E::Effect { effect });
                return Ok(context.expression(E::Let {
                    recursive: false,
                    bindings: bindings.into(),
                    body,
                }));
            }

            E::Effect { effect: context.void_effect(action, unit)? }
        }
        Value::Bind(action, parameter, body, _) => E::Effect {
            effect: EffectExpression::Bind {
                action: emit(context, action)?,
                parameter: parameter.clone(),
                body: emit(context, body)?,
            },
        },
        Value::EffectCall(f, args, _) => E::Effect {
            effect: EffectExpression::UncurriedApplication {
                function: emit(context, f)?,
                arguments: args
                    .iter()
                    .map(|arg| emit(context, arg))
                    .collect::<ConversionResult<_>>()?,
            },
        },
        Value::Closure(..)
        | Value::BindWith(..)
        | Value::Void(None, _)
        | Value::Saved(..)
        | Value::Getter(_)
        | Value::Reflect(_)
        | Value::Primitive(_) => unreachable!(),
    };

    Ok(context.expression(kind))
}
