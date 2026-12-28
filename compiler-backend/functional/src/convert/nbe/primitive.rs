use super::super::application::{
    BINARY_FUNCTIONS, BINARY_INSTANCE_MEMBERS, EQ_INSTANCES, ORD_FUNCTIONS, ORD_INSTANCES,
};
use super::*;

impl<Q> Eval<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    pub(super) fn project(&self, record: V, field: &Field) -> Option<V> {
        self.tick()?;

        match record.as_ref() {
            Value::Saved(_, value) => return self.project(value.clone(), field),
            Value::Let(binding, body) => {
                let projected = self.project(body.clone(), field)?;
                return Some(Rc::new(Value::Let(binding.clone(), projected)));
            }
            Value::Global(g) => {
                if let GlobalId::Instance(instance) = g.id
                    && let FieldIdentity::Member(file, term) = field.identity
                    && let Some(member) =
                        self.context.functional_core.known_terms.get(&(file, term))
                    && let Some(known) = self.context.functional_core.known_instances.get(&instance)
                {
                    let op = if *member == KnownTerm::DataEqEq {
                        let &(_, operand) = EQ_INSTANCES.iter().find(|(i, _)| i == known)?;
                        BinaryOperator::Comparison { operand, comparison: Comparison::Equal }
                    } else {
                        let &(_, _, op) = BINARY_INSTANCE_MEMBERS
                            .iter()
                            .find(|(m, i, _)| m == member && i == known)?;
                        if matches!(op, BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr) {
                            return None;
                        }
                        op
                    };

                    return Some(self.reduce(Rc::new(Value::Primitive(op))));
                }

                if let Some(v) = self.unfold(g, 0)
                    && matches!(v.as_ref(), Value::Record(_) | Value::Global(_))
                {
                    let depth = self.depth.get();
                    if depth >= 48 {
                        return None;
                    }
                    self.depth.set(depth + 1);
                    let projected = self.project(v, field);
                    self.depth.set(depth);
                    return projected;
                }
            }
            Value::Record(fields) if self.stable(&record) => {
                let (_, val) = fields.iter().rev().find(|(f, _)| {
                    f.identity == field.identity
                        || (f.name == field.name && matches!(f.identity, FieldIdentity::Label(_)))
                })?;
                return Some(self.reduce(val.clone()));
            }
            Value::Evidence(SynthesizedEvidence::IsSymbol(symbol))
                if field.name == "reflectSymbol" =>
            {
                return Some(self.reduce(Rc::new(Value::Reflect(Literal::String(symbol.clone())))));
            }
            _ => (),
        }

        if !matches!(field.identity, FieldIdentity::Label(_)) {
            return None;
        }

        Some(Rc::new(Value::Project(record, field.clone())))
    }

    pub(super) fn apply(&self, f: V, args: Vec<V>, uncurried: bool, synthetic: bool) -> Option<V> {
        self.tick()?;
        let depth = self.depth.get();
        if depth >= 48 {
            return None;
        }

        let reductions = self.reductions.get();
        let callbacks = self.callbacks.get();
        self.depth.set(depth + 1);
        let result = self.apply_inner(&f, &args, uncurried, synthetic);
        self.depth.set(depth);

        if result.is_some() {
            return result;
        }

        self.reductions.set(reductions);
        self.callbacks.set(callbacks);
        if matches!(f.as_ref(), Value::Closure(..))
            && self.shared.borrow().contains_key(&Rc::as_ptr(&f))
        {
            return None;
        }

        Some(Rc::new(Value::Call(f, args, uncurried, synthetic, self.call_origin.get())))
    }

    fn apply_inner(&self, f: &V, args: &[V], uncurried: bool, synthetic: bool) -> Option<V> {
        let mut lets = Vec::new();
        let (value, used) = match f.as_ref() {
            Value::Saved(_, v) => {
                let result = self.apply_inner(v, args, uncurried, synthetic)?;
                if let Value::Closure(_, patterns, offset, ..) = v.as_ref()
                    && args.len() >= patterns.len() - offset
                {
                    self.callbacks.set(self.callbacks.get() + (patterns.len() - offset));
                }
                return Some(result);
            }
            Value::Let(binding, body) => {
                let value = self.apply(body.clone(), args.to_vec(), uncurried, synthetic)?;
                return Some(Rc::new(Value::Let(binding.clone(), value)));
            }
            Value::Recursive(binding, body) => {
                let value = self.apply(body.clone(), args.to_vec(), uncurried, synthetic)?;
                return Some(Rc::new(Value::Recursive(binding.clone(), value)));
            }
            Value::Global(g) => {
                if let GlobalId::Term(file, term) = g.id
                    && !uncurried
                    && let Some(known) = self.context.functional_core.known_terms.get(&(file, term))
                {
                    if let Some(v) = self.foreign(*known, args) {
                        return Some(self.reduce(v));
                    }

                    if matches!(known, KnownTerm::DataFunctionUncurriedRunFn(2..))
                        && let [arg] = args
                        && matches!(arg.as_ref(), Value::Global(_))
                        && self.stable(arg)
                    {
                        return Some(self.reduce(Rc::new(Value::Call(
                            f.clone(),
                            args.to_vec(),
                            false,
                            true,
                            self.call_origin.get(),
                        ))));
                    }
                }

                let v = self.unfold(g, args.len())?;
                match v.as_ref() {
                    Value::Global(_) => {
                        let call = self.apply(v, args.to_vec(), uncurried, synthetic)?;
                        return Some(self.reduce(call));
                    }
                    Value::Closure(..) => return self.apply_inner(&v, args, uncurried, synthetic),
                    Value::Call(head, prefix, false, ..) if !uncurried => {
                        let actual = prefix.iter().chain(args).cloned().collect();
                        return self.apply(head.clone(), actual, false, synthetic);
                    }
                    _ => return None,
                }
            }
            Value::Closure(env, patterns, offset, body, kind) => {
                let params = &patterns[*offset..];
                if (*kind == Lambda::Uncurried) != uncurried
                    || (uncurried && params.len() != args.len())
                {
                    return None;
                }

                if let [arg] = args
                    && params.len() == 1
                {
                    match arg.as_ref() {
                        Value::Case(value, arms) => {
                            let branches = arms.iter().map(|(pat, v, origin)| {
                                let result =
                                    self.apply(f.clone(), vec![v.clone()], uncurried, synthetic)?;
                                Some((pat.clone(), result, *origin))
                            });
                            let branches = branches.collect::<Option<_>>()?;
                            return Some(Rc::new(Value::Case(value.clone(), branches)));
                        }
                        Value::Branch(cond, yes, no) => {
                            let yes =
                                self.apply(f.clone(), vec![yes.clone()], uncurried, synthetic)?;
                            let no =
                                self.apply(f.clone(), vec![no.clone()], uncurried, synthetic)?;
                            return Some(Rc::new(Value::Branch(cond.clone(), yes, no)));
                        }
                        _ => (),
                    }
                }

                let storage = self.storage(env);
                let mut inner = env.nested(params.len().min(args.len()));
                for (&pat, arg) in params.iter().zip(args) {
                    let (name, repr) = match &storage[pat].kind {
                        PatternKind::Variable(p) => (p.name.as_str(), p.representation),
                        _ => ("arg", Representation::Uniform),
                    };
                    let v =
                        self.strict(arg.clone(), name, repr, self.call_origin.get(), &mut lets)?;
                    if !self.match_pattern(storage, &mut inner.bindings, pat, &v)? {
                        return None;
                    }
                }

                if args.len() < params.len() {
                    let partial =
                        Value::Closure(inner, patterns.clone(), offset + args.len(), *body, *kind);
                    return Some(self.reduce(self.wrap(lets, Rc::new(partial))));
                }

                (self.eval(&inner, *body)?, params.len())
            }
            Value::Getter(field) if !uncurried => (self.project(args.first()?.clone(), field)?, 1),
            Value::Void(None, _) if !uncurried && args.len() == 1 => {
                (Rc::new(Value::Void(Some(args[0].clone()), self.call_origin.get())), 1)
            }
            Value::Reflect(literal) if !uncurried => {
                self.strict(
                    args.first()?.clone(),
                    "proxy",
                    Representation::Heap,
                    self.call_origin.get(),
                    &mut lets,
                )?;
                (Rc::new(Value::Literal(literal.clone())), 1)
            }
            Value::Primitive(op) if !uncurried && args.len() >= 2 => {
                (self.binary(*op, args[0].clone(), args[1].clone()), 2)
            }
            _ => return None,
        };

        let result = if args.len() > used {
            self.apply(value, args[used..].to_vec(), false, synthetic)?
        } else {
            value
        };

        Some(self.reduce(self.wrap(lets, result)))
    }

    fn ordering_operand(&self, dictionary: &Global, remaining: usize) -> Option<PrimitiveType> {
        use super::super::inline::call;
        use ExpressionKind as E;

        let GlobalId::Instance(id) = dictionary.id else { return None };
        let core = &self.context.functional_core;
        if let Some(instance) = core.known_instances.get(&id) {
            return ORD_INSTANCES.iter().find_map(|(i, ty)| (i == instance).then_some(*ty));
        }

        let remaining = remaining.checked_sub(1)?;
        let InstanceIdentity::Derived(owner, _) = id else { return None };
        let (env, root) = self.definition(dictionary, 0)?;
        let storage = self.storage(&env);
        if let E::Global { global } = &storage[root].kind {
            return self.ordering_operand(global, remaining);
        }

        let E::Record { fields } = &storage[root].kind else { return None };
        let member = fields.iter().find(|f| {
            let FieldIdentity::Member(file, term) = f.field.identity else { return false };
            core.known_terms.get(&(file, term)) == Some(&KnownTerm::DataOrdCompare)
        })?;
        let E::Abstraction { parameters, body, implicit: false } = &storage[member.expression].kind
        else {
            return None;
        };

        let (head, args, _) = call(storage, *body)?;
        let [left, right] = parameters.as_ref() else { return None };
        let [prefix @ .., a, b] = args.as_ref() else { return None };
        for (pattern, arg) in [(*left, *a), (*right, *b)] {
            let PatternKind::Variable(p) = &storage[pattern].kind else { return None };
            let E::Local { parameter } = &storage[arg].kind else { return None };
            if parameter.id != p.id {
                return None;
            }
        }

        let (selector, dict) = match prefix {
            [dict] => (head, *dict),
            [] => {
                let E::Global { global } = &storage[head].kind else { return None };
                let GlobalId::Generated(file, _) = global.id else { return None };
                if owner != file {
                    return None;
                }

                let (_, root) = self.definition(global, 2)?;
                let (selector, args, _) = call(storage, root)?;
                let [dict] = args.as_ref() else { return None };
                (selector, *dict)
            }
            _ => return None,
        };

        let E::Global { global } = &storage[selector].kind else { return None };
        let GlobalId::Term(file, term) = global.id else { return None };
        if member.field.identity != FieldIdentity::Member(file, term) {
            return None;
        }

        let E::Global { global } = &storage[dict].kind else { return None };
        self.ordering_operand(global, remaining)
    }

    fn foreign(&self, known: KnownTerm, args: &[V]) -> Option<V> {
        use KnownTerm as K;

        if let [a, b] = args
            && let Some((_, op)) = BINARY_FUNCTIONS.iter().find(|(k, _)| *k == known)
        {
            return Some(self.binary(*op, a.clone(), b.clone()));
        }

        if let [dict, a, b] = args
            && let Value::Global(dictionary) = dict.as_ref()
            && (matches!(known, K::DataOrdMax | K::DataOrdMin)
                || ORD_FUNCTIONS.iter().any(|(k, _)| *k == known))
            && let Some(operand) = self.ordering_operand(dictionary, 8)
        {
            if matches!(known, K::DataOrdMax | K::DataOrdMin) {
                let mut lets = Vec::new();
                let origin = self.call_origin.get();
                let left =
                    self.strict(a.clone(), "left", Representation::Uniform, origin, &mut lets)?;
                let right =
                    self.strict(b.clone(), "right", Representation::Uniform, origin, &mut lets)?;
                let comparison = if known == K::DataOrdMax {
                    Comparison::LessThan
                } else {
                    Comparison::LessThanOrEqual
                };
                let op = BinaryOperator::Comparison { operand, comparison };
                let test = self.binary(op, left.clone(), right.clone());
                let (yes, no) = if known == K::DataOrdMax { (right, left) } else { (left, right) };
                return Some(self.wrap(lets, Rc::new(Value::Branch(test, yes, no))));
            }

            if operand == PrimitiveType::Number {
                return None;
            }
            let (_, comparison) = ORD_FUNCTIONS.iter().find(|(k, _)| *k == known)?;
            let op = BinaryOperator::Comparison { operand, comparison: *comparison };
            return Some(self.binary(op, a.clone(), b.clone()));
        }

        if matches!(known, K::DataFunctorVoid | K::ControlApplyApplySecond | K::ControlBindBind)
            && let [dictionary, rest @ ..] = args
            && let Value::Global(global) = dictionary.as_ref()
            && let GlobalId::Instance(InstanceIdentity::Declared(file, id)) = global.id
            && self.context.functional_core.known_thunk_instances.contains_key(&(file, id))
        {
            match (known, rest) {
                (K::DataFunctorVoid, [] | [_]) => {
                    self.context.functional_core.known_unit_term?;
                    return Some(Rc::new(Value::Void(
                        rest.first().cloned(),
                        self.call_origin.get(),
                    )));
                }
                (K::ControlBindBind, [action, continuation]) => {
                    let Value::Saved(original, _) = continuation.as_ref() else { return None };
                    let Value::Original(id) = original.as_ref() else { return None };
                    let (parameter, body) = self.context.effect_lambda(*id)?;
                    return Some(Rc::new(Value::Bind(
                        action.clone(),
                        parameter,
                        Rc::new(Value::Original(body)),
                        self.call_origin.get(),
                    )));
                }
                (K::ControlApplyApplySecond, [first, second])
                    if matches!(first.as_ref(), Value::Local(_))
                        && matches!(second.as_ref(), Value::Local(_)) =>
                {
                    let ignored = self.fresh("ignored".into(), Representation::Uniform)?;
                    return Some(Rc::new(Value::Bind(
                        first.clone(),
                        ignored,
                        second.clone(),
                        self.call_origin.get(),
                    )));
                }
                _ => (),
            }
        }

        match (known, args) {
            (K::RecordUnsafeUnsafeGet, [label, rest @ ..]) => {
                let Value::Literal(Literal::String(label)) = label.as_ref() else { return None };
                let field = self.context.label_field(label.to_utf8().ok()?.into());
                match rest {
                    [] => Some(Rc::new(Value::Getter(field))),
                    [value] => self.project(value.clone(), &field),
                    _ => None,
                }
            }
            (K::UnsafeCoerceUnsafeCoerce, [value]) => Some(value.clone()),
            (K::DataArrayLength, [value]) => {
                Some(self.unary(UnaryOperator::ArrayLength, value.clone()))
            }
            (K::DataFunctionUncurriedRunFn(n), [f, rest @ ..]) if n == rest.len() => {
                self.apply(f.clone(), rest.to_vec(), true, false)
            }
            (
                K::ControlMonadSTUncurriedRunSTFn(n) | K::EffectUncurriedRunEffectFn(n),
                [f, rest @ ..],
            ) if n > 0 && n == rest.len() => {
                Some(Rc::new(Value::EffectCall(f.clone(), rest.to_vec(), self.call_origin.get())))
            }
            (K::EffectUnsafePerformEffect, [action]) => match action.as_ref() {
                Value::Pure(v) => Some(v.clone()),
                Value::EffectCall(f, args, _) => self.apply(f.clone(), args.clone(), true, false),
                _ => Some(Rc::new(Value::Call(
                    action.clone(),
                    vec![],
                    true,
                    false,
                    self.call_origin.get(),
                ))),
            },
            _ => None,
        }
    }

    pub(super) fn unary(&self, op: UnaryOperator, value: V) -> V {
        use UnaryOperator as U;

        let result = match (op, value.as_ref()) {
            (U::BooleanNot, Value::Literal(Literal::Boolean(b))) => Literal::Boolean(!b),
            (U::IntegerNegate, Value::Literal(Literal::Integer(i))) => {
                Literal::Integer((*i as i32).wrapping_neg().into())
            }
            (U::IntegerComplement, Value::Literal(Literal::Integer(i))) => {
                Literal::Integer((!(*i as i32)).into())
            }
            (U::ArrayLength, Value::Array(items)) if self.stable(&value) => {
                Literal::Integer(items.len() as i64)
            }
            _ => return Rc::new(Value::Unary(op, value)),
        };

        self.reduce(Rc::new(Value::Literal(result)))
    }

    pub(super) fn binary(&self, op: BinaryOperator, left: V, right: V) -> V {
        use BinaryOperator as B;
        use Literal as L;

        if let (Value::Literal(a), Value::Literal(b)) = (left.as_ref(), right.as_ref()) {
            let literal = match (op, a, b) {
                (B::IntegerAdd, L::Integer(a), L::Integer(b)) => {
                    Some(L::Integer((*a as i32).wrapping_add(*b as i32).into()))
                }
                (B::IntegerSubtract, L::Integer(a), L::Integer(b)) => {
                    Some(L::Integer((*a as i32).wrapping_sub(*b as i32).into()))
                }
                (B::IntegerMultiply, L::Integer(a), L::Integer(b)) => {
                    let product = *a as f64 * *b as f64;
                    Some(L::Integer((product as i64 as i32).into()))
                }
                (B::StringAppend, L::String(a), L::String(b))
                    if a.as_utf16().len() + b.as_utf16().len() <= 256 =>
                {
                    Some(L::String(a.append(b)))
                }
                (B::Comparison { operand, comparison }, a, b)
                    if operand != PrimitiveType::Number =>
                {
                    let order = match (a, b) {
                        (L::String(a), L::String(b)) => Some(a.cmp(b)),
                        (L::Integer(a), L::Integer(b)) => Some(a.cmp(b)),
                        (L::Boolean(a), L::Boolean(b)) => Some(a.cmp(b)),
                        (L::Char(a), L::Char(b)) if a.len_utf16() == b.len_utf16() => {
                            Some(a.cmp(b))
                        }
                        _ => None,
                    };

                    order.map(|o| {
                        L::Boolean(match comparison {
                            Comparison::Equal => o.is_eq(),
                            Comparison::NotEqual => !o.is_eq(),
                            Comparison::LessThan => o.is_lt(),
                            Comparison::LessThanOrEqual => o.is_le(),
                            Comparison::GreaterThan => o.is_gt(),
                            Comparison::GreaterThanOrEqual => o.is_ge(),
                        })
                    })
                }
                _ => None,
            };

            if let Some(literal) = literal {
                return self.reduce(Rc::new(Value::Literal(literal)));
            }
        }

        if matches!(
            (op, left.as_ref()),
            (B::BooleanAnd, Value::Literal(L::Boolean(true)))
                | (B::BooleanOr, Value::Literal(L::Boolean(false)))
        ) {
            return self.reduce(right);
        }

        if matches!(
            (op, right.as_ref()),
            (B::BooleanAnd, Value::Literal(L::Boolean(true)))
                | (B::BooleanOr, Value::Literal(L::Boolean(false)))
        ) {
            return self.reduce(left);
        }

        Rc::new(Value::Binary(op, left, right))
    }
}
