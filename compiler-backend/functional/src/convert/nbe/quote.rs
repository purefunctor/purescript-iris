use super::*;

fn cost(storage: &Storage, root: ExpressionId) -> usize {
    let mut pending = vec![root];
    let mut cost = 0;
    while let Some(id) = pending.pop() {
        let kind = &storage[id].kind;
        cost += match kind {
            ExpressionKind::Application { arguments, .. } => 2 * arguments.len().max(1),
            ExpressionKind::Abstraction { parameters, .. } => 3 * parameters.len(),
            ExpressionKind::Let { bindings, .. } => 4 * bindings.len(),
            ExpressionKind::Project { field, .. } => 1 + field.name.len() / 3,
            ExpressionKind::SynthesizedEvidence { .. } => 8,
            _ => 1,
        };

        if cost >= 96 {
            return 96;
        }

        for_each_expression_child(kind, |child| pending.push(child));
    }

    cost
}

impl<Q> Eval<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    pub(super) fn normal_form(&self, id: ExpressionId) -> Option<V> {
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
                    Some(Value::Literal(Literal::Boolean(false))) => continue,
                    Some(Value::Literal(Literal::Boolean(true))) => {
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

        let initial = cost(storage, id);
        let mut score = 0;
        let normal = self.quote(&value, &mut score, 0)?;

        let mut result = normal.as_ref();
        while let Value::Let(_, _, body) = result {
            result = body.as_ref();
        }

        let growth = if self.forced.get() {
            80
        } else if self.reductions.get() >= 16 && matches!(result, Value::Binary(..)) {
            60
        } else {
            0
        };
        if score > initial + growth {
            return None;
        }

        Some(normal)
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

        if matches!(decl.kind, DeclarationKind::Foreign { .. }) {
            self.defs.foreign.borrow_mut().insert(g.id);
            return Some(());
        }

        None
    }

    fn quote(&self, v: &V, score: &mut usize, depth: usize) -> Option<V> {
        self.tick()?;
        if depth > 48 || *score > 176 {
            return None;
        }

        if let Some((_, level)) = self.shared.borrow_mut().get_mut(&Rc::as_ptr(v)) {
            if self.level.get() != *level {
                return None;
            }
            *level = usize::MAX;
        }

        let mut child = |v: &V| self.quote(v, score, depth + 1);
        let (normal, cost) = match v.as_ref() {
            Value::Saved(original, _) => return child(original),
            Value::Original(id) => {
                *score += cost(&self.context.storage, *id);
                return Some(v.clone());
            }
            Value::Global(g) => {
                self.visible(g)?;
                *score += 1;
                return Some(v.clone());
            }
            Value::Local(p) => {
                *self.uses.borrow_mut().entry(p.id).or_default() += 1;
                *score += 1;
                return Some(v.clone());
            }
            Value::Literal(_) | Value::Trivial | Value::Evidence(_) => {
                *score += 1;
                return Some(v.clone());
            }
            Value::Closure(env, patterns, body, kind) => {
                let mut inner = env.clone();
                let mut parameters = Vec::new();
                for pat in patterns {
                    let param = match &self.storage(env)[*pat].kind {
                        PatternKind::Variable(p) => self.fresh(p.name.clone(), p.representation)?,
                        PatternKind::Wildcard => {
                            self.fresh("arg".into(), Representation::Uniform)?
                        }
                        _ => return None,
                    };

                    let local = Rc::new(Value::Local(param.clone()));
                    self.match_pattern(&mut inner, *pat, &local)?;
                    parameters.push(param);
                }

                let level = self.level.get();
                self.level.set(level + 1);
                let body = child(&self.eval(&inner, *body)?)?;
                self.level.set(level);

                (Value::Lambda(parameters, body, *kind), 3 * patterns.len())
            }
            Value::Let(p, rhs, body) => {
                let bound = |value: &V| matches!(value.as_ref(), Value::Local(x) if x.id == p.id);
                if bound(body) {
                    return child(rhs);
                }

                let rhs = child(rhs)?;
                let body = child(body)?;

                if self.uses.borrow().get(&p.id) == Some(&1) {
                    match body.as_ref() {
                        Value::Bind(first, param, rest) if bound(first) => {
                            return Some(Rc::new(Value::Bind(rhs, param.clone(), rest.clone())));
                        }
                        Value::Pure(first) if bound(first) => {
                            return Some(Rc::new(Value::Pure(rhs)));
                        }
                        Value::Project(first, field) if bound(first) => {
                            return Some(Rc::new(Value::Project(rhs, field.clone())));
                        }
                        Value::Unary(op, first) if bound(first) => {
                            return Some(Rc::new(Value::Unary(*op, rhs)));
                        }
                        Value::Binary(op, first, right) if bound(first) => {
                            return Some(Rc::new(Value::Binary(*op, rhs, right.clone())));
                        }
                        Value::Call(first, args, unc, syn) if bound(first) => {
                            return Some(Rc::new(Value::Call(rhs, args.clone(), *unc, *syn)));
                        }
                        Value::Call(f, args, unc, syn)
                            if self.stable(f) && args.first().is_some_and(bound) =>
                        {
                            let mut args = args.clone();
                            args[0] = rhs;
                            return Some(Rc::new(Value::Call(f.clone(), args, *unc, *syn)));
                        }
                        _ => (),
                    }
                }

                (Value::Let(p.clone(), rhs, body), 4)
            }
            Value::Call(f, args, uncurried, synthetic) => {
                let f = child(f)?;
                let actual = args.iter().map(child).collect::<Option<_>>()?;
                (
                    Value::Call(f, actual, *uncurried, *synthetic),
                    if *uncurried { 1 } else { args.len() * 2 },
                )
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
            Value::Case(value, arms) => {
                let value = child(value)?;
                let branches = arms.iter().map(|(pat, v)| Some((pat.clone(), child(v)?)));
                (Value::Case(value, branches.collect::<Option<_>>()?), 5 + arms.len() * 3)
            }
            Value::Unary(op, a) => (Value::Unary(*op, child(a)?), 1),
            Value::Binary(op, a, b) => (Value::Binary(*op, child(a)?, child(b)?), 1),
            Value::Pure(a) => (Value::Pure(child(a)?), 2),
            Value::Bind(action, p, body) => {
                let action = child(action)?;
                let level = self.level.get();
                self.level.set(level + 1);
                let body = child(body)?;
                self.level.set(level);

                (Value::Bind(action, p.clone(), body), 4)
            }
            Value::EffectCall(f, args) => {
                (Value::EffectCall(child(f)?, args.iter().map(child).collect::<Option<_>>()?), 3)
            }
            Value::Reflect(_) | Value::Getter(_) | Value::Primitive(_) | Value::Lambda(..) => {
                return None;
            }
        };

        *score += cost;
        Some(Rc::new(normal))
    }
}

pub(super) fn emit<Q>(context: &mut Context<'_, Q>, v: &V) -> ConversionResult<ExpressionId>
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
        Value::Local(p) => E::Local { parameter: p.clone() },
        Value::Literal(literal) => E::Literal { literal: literal.clone() },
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
        Value::Let(p, rhs, body) => {
            let expression = emit(context, rhs)?;
            let binding = Binding {
                parameter: p.clone(),
                expression,
                source_order: 0,
                origin: context.origin,
            };
            E::Let { recursive: false, bindings: Arc::from([binding]), body: emit(context, body)? }
        }
        Value::Call(f, args, uncurried, synthetic) => {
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
        Value::Case(value, arms) => {
            let scrutinees = Arc::from([emit(context, value)?]);
            let alternatives = arms.iter().map(|(pat, v)| {
                Ok(CaseAlternative {
                    patterns: Arc::from([pat.emit(context)?]),
                    expression: emit(context, v)?,
                    origin: context.origin,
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
        Value::Bind(action, parameter, body) => E::Effect {
            effect: EffectExpression::Bind {
                action: emit(context, action)?,
                parameter: parameter.clone(),
                body: emit(context, body)?,
            },
        },
        Value::EffectCall(f, args) => E::Effect {
            effect: EffectExpression::UncurriedApplication {
                function: emit(context, f)?,
                arguments: args
                    .iter()
                    .map(|arg| emit(context, arg))
                    .collect::<ConversionResult<_>>()?,
            },
        },
        Value::Closure(..)
        | Value::Saved(..)
        | Value::Getter(_)
        | Value::Reflect(_)
        | Value::Primitive(_) => unreachable!(),
    };

    Ok(context.expression(kind))
}
