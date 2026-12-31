use std::rc::Rc;

use crate::tree::{
    BinaryOperator, Comparison, ExpressionKind, Field, FieldIdentity, Global, GlobalId,
    InstanceIdentity, Literal, PatternKind, PrimitiveType, Representation, SynthesizedEvidence,
    UnaryOperator,
};

use super::super::application::{
    BINARY_FUNCTIONS, BINARY_INSTANCE_MEMBERS, EQ_INSTANCES, ORD_FUNCTIONS, ORD_INSTANCES,
};
use super::super::inline::call;
use super::super::known::KnownInstance;
use super::{Evaluator, InlineHint, KnownTerm, LocalBinding, SharedValue, Value};

impl<Q> Evaluator<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    pub fn project(&self, record: SharedValue, field: &Field) -> Option<SharedValue> {
        self.tick()?;

        match record.as_ref() {
            Value::Local(..)
                if self.recursive_worker && matches!(field.identity, FieldIdentity::Member(..)) =>
            {
                return Some(Rc::new(Value::Project(record, Field::clone(field))));
            }
            Value::Saved(_, value) => {
                let projected = self.project(Rc::clone(value), field)?;
                if matches!(projected.as_ref(), Value::Method(InlineHint::Explicit(usize::MAX), _))
                {
                    return Some(Rc::new(Value::Project(record, Field::clone(field))));
                }

                return Some(projected);
            }
            Value::Let(binding, body) => {
                let projected = self.project(Rc::clone(body), field)?;
                return Some(Rc::new(Value::Let(LocalBinding::clone(binding), projected)));
            }
            Value::Global(global) => {
                if let GlobalId::Instance(instance) = global.id
                    && let FieldIdentity::Member(file, term) = field.identity
                    && let Some(member) =
                        self.context.functional_core.known_terms.get(&(file, term))
                    && !member.unfold_as_method()
                    && let Some(known) = self.context.functional_core.known_instances.get(&instance)
                    && !(self.specialize_builders
                        && matches!(
                            known,
                            KnownInstance::SemigroupoidBuilder
                                | KnownInstance::SemigroupoidFunction
                        ))
                {
                    let operator = if *member == KnownTerm::DataEqEq {
                        let &(_, operand) = EQ_INSTANCES.iter().find(|(i, _)| i == known)?;
                        BinaryOperator::Comparison { operand, comparison: Comparison::Equal }
                    } else {
                        let &(_, _, operator) = BINARY_INSTANCE_MEMBERS
                            .iter()
                            .find(|(m, i, _)| m == member && i == known)?;
                        if matches!(
                            operator,
                            BinaryOperator::BooleanAnd | BinaryOperator::BooleanOr
                        ) {
                            return None;
                        }
                        operator
                    };

                    return Some(self.reduce(Rc::new(Value::Primitive(operator))));
                }

                if let Some(value) = self.unfold(global, 0)
                    && matches!(value.as_ref(), Value::Record(_) | Value::Global(_))
                {
                    let depth = self.depth.get();
                    if depth >= 48 {
                        return None;
                    }
                    self.depth.set(depth + 1);
                    let projected = self.project(value, field);
                    self.depth.set(depth);

                    if matches!(
                        projected.as_deref(),
                        Some(Value::Method(InlineHint::Explicit(usize::MAX), _))
                    ) {
                        return Some(Rc::new(Value::Project(record, Field::clone(field))));
                    }

                    return projected;
                }
            }
            Value::Record(fields) if self.stable(&record) => {
                let (_, member) = fields.iter().rev().find(|(f, _)| {
                    f.identity == field.identity
                        || (f.name == field.name && matches!(f.identity, FieldIdentity::Label(_)))
                })?;

                if let Value::Method(InlineHint::Preferred(0), value) = member.as_ref() {
                    self.preferred.set(true);
                    return Some(self.reduce(Rc::clone(value)));
                }

                if let Value::Method(InlineHint::Explicit(0), value) = member.as_ref() {
                    self.forced.set(true);
                    if !matches!(value.as_ref(), Value::Closure(..) | Value::Global(_)) {
                        return Some(self.reduce(Rc::clone(value)));
                    }
                }

                return Some(self.reduce(Rc::clone(member)));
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

        Some(Rc::new(Value::Project(record, Field::clone(field))))
    }

    pub fn ordering_operand(&self, dictionary: &Global, remaining: usize) -> Option<PrimitiveType> {
        let GlobalId::Instance(id) = dictionary.id else { return None };
        let core = &self.context.functional_core;
        if let Some(instance) = core.known_instances.get(&id) {
            return ORD_INSTANCES.iter().find_map(|(i, ty)| (i == instance).then_some(*ty));
        }

        let remaining = remaining.checked_sub(1)?;
        let InstanceIdentity::Derived(owner, _) = id else { return None };
        let (environment, root) = self.definition(dictionary, 0)?;
        let storage = self.storage(&environment);
        if let ExpressionKind::Global { global } = &storage[root].kind {
            return self.ordering_operand(global, remaining);
        }

        let ExpressionKind::Record { fields } = &storage[root].kind else { return None };
        let member = fields.iter().find(|f| {
            let FieldIdentity::Member(file, term) = f.field.identity else { return false };
            core.known_terms.get(&(file, term)) == Some(&KnownTerm::DataOrdCompare)
        })?;
        let ExpressionKind::Abstraction { parameters, body, implicit: false } =
            &storage[member.expression].kind
        else {
            return None;
        };

        let (head, arguments, _) = call(storage, *body)?;
        let [left, right] = parameters.as_ref() else { return None };
        let [prefix @ .., a, b] = arguments.as_ref() else { return None };
        for (pattern, argument) in [(*left, *a), (*right, *b)] {
            let PatternKind::Variable(p) = &storage[pattern].kind else { return None };
            let ExpressionKind::Local { parameter } = &storage[argument].kind else { return None };
            if parameter.id != p.id {
                return None;
            }
        }

        let (selector, evidence) = match prefix {
            [evidence] => (head, *evidence),
            [] => {
                let ExpressionKind::Global { global } = &storage[head].kind else { return None };
                let GlobalId::Generated(file, _) = global.id else { return None };
                if owner != file {
                    return None;
                }

                let (_, root) = self.definition(global, 2)?;
                let (selector, arguments, _) = call(storage, root)?;
                let [evidence] = arguments.as_ref() else { return None };
                (selector, *evidence)
            }
            _ => return None,
        };

        let ExpressionKind::Global { global } = &storage[selector].kind else { return None };
        let GlobalId::Term(file, term) = global.id else { return None };
        if member.field.identity != FieldIdentity::Member(file, term) {
            return None;
        }

        let ExpressionKind::Global { global } = &storage[evidence].kind else { return None };
        self.ordering_operand(global, remaining)
    }

    pub fn foreign(&self, known: KnownTerm, arguments: &[SharedValue]) -> Option<SharedValue> {
        if let [a, b] = arguments
            && let Some((_, operator)) = BINARY_FUNCTIONS.iter().find(|(k, _)| *k == known)
        {
            return Some(self.binary(*operator, Rc::clone(a), Rc::clone(b)));
        }

        if let [evidence, a, b] = arguments
            && let Value::Global(dictionary) = evidence.as_ref()
            && (matches!(known, KnownTerm::DataOrdMax | KnownTerm::DataOrdMin)
                || ORD_FUNCTIONS.iter().any(|(k, _)| *k == known))
            && let Some(operand) = self.ordering_operand(dictionary, 8)
        {
            if matches!(known, KnownTerm::DataOrdMax | KnownTerm::DataOrdMin) {
                let mut lets = Vec::new();
                let origin = self.call_origin.get();
                let left =
                    self.strict(Rc::clone(a), "left", Representation::Uniform, origin, &mut lets)?;
                let right =
                    self.strict(Rc::clone(b), "right", Representation::Uniform, origin, &mut lets)?;
                let comparison = if known == KnownTerm::DataOrdMax {
                    Comparison::LessThan
                } else {
                    Comparison::LessThanOrEqual
                };
                let operator = BinaryOperator::Comparison { operand, comparison };
                let test = self.binary(operator, Rc::clone(&left), Rc::clone(&right));
                let (yes, no) =
                    if known == KnownTerm::DataOrdMax { (right, left) } else { (left, right) };

                return Some(self.wrap(lets, Rc::new(Value::Branch(test, yes, no))));
            }

            if operand == PrimitiveType::Number {
                return None;
            }
            let (_, comparison) = ORD_FUNCTIONS.iter().find(|(k, _)| *k == known)?;
            let operator = BinaryOperator::Comparison { operand, comparison: *comparison };
            return Some(self.binary(operator, Rc::clone(a), Rc::clone(b)));
        }

        if matches!(
            known,
            KnownTerm::DataFunctorVoid
                | KnownTerm::ControlApplyApplySecond
                | KnownTerm::ControlBindBind
        ) && let [dictionary, rest @ ..] = arguments
            && let Value::Global(global) = dictionary.as_ref()
            && let GlobalId::Instance(InstanceIdentity::Declared(file, id)) = global.id
            && self.context.functional_core.known_thunk_instances.contains_key(&(file, id))
        {
            match (known, rest) {
                (KnownTerm::DataFunctorVoid, [] | [_]) => {
                    self.context.functional_core.known_unit_term?;
                    return Some(Rc::new(Value::Void(
                        rest.first().cloned(),
                        self.call_origin.get(),
                    )));
                }
                (KnownTerm::ControlBindBind, [action, continuation])
                    if self.stable(continuation) =>
                {
                    return Some(Rc::new(Value::BindWith(
                        Rc::clone(action),
                        Rc::clone(continuation),
                        self.call_origin.get(),
                    )));
                }
                (KnownTerm::ControlApplyApplySecond, [first, second])
                    if matches!(first.as_ref(), Value::Local(..))
                        && matches!(second.as_ref(), Value::Local(..)) =>
                {
                    let ignored = self.fresh("ignored".into(), Representation::Uniform)?;
                    return Some(Rc::new(Value::Bind(
                        Rc::clone(first),
                        ignored,
                        Rc::clone(second),
                        self.call_origin.get(),
                    )));
                }
                _ => (),
            }
        }

        match (known, arguments) {
            (
                KnownTerm::RecordBuilderUnsafeInsert
                | KnownTerm::RecordBuilderUnsafeModify
                | KnownTerm::RecordBuilderUnsafeDelete
                | KnownTerm::RecordBuilderUnsafeRename,
                _,
            ) => self.builder_step(known, arguments),
            (KnownTerm::RecordUnsafeUnsafeGet, [label, rest @ ..]) => {
                let Value::Literal(Literal::String(label), _) = label.as_ref() else { return None };
                let field = self.context.label_field(label.to_utf8().ok()?.into());
                match rest {
                    [] => Some(Rc::new(Value::Getter(field))),
                    [value] => self.project(Rc::clone(value), &field),
                    _ => None,
                }
            }
            (KnownTerm::UnsafeCoerceUnsafeCoerce, [value]) => Some(Rc::clone(value)),
            (KnownTerm::DataArrayLength, [value]) => {
                Some(self.unary(UnaryOperator::ArrayLength, Rc::clone(value)))
            }
            (KnownTerm::DataFunctionUncurriedRunFn(n), [f, rest @ ..]) if n == rest.len() => {
                self.apply(Rc::clone(f), rest.to_vec(), true, false)
            }
            (
                KnownTerm::ControlMonadSTUncurriedRunSTFn(n)
                | KnownTerm::EffectUncurriedRunEffectFn(n),
                [f, rest @ ..],
            ) if n > 0 && n == rest.len() => Some(Rc::new(Value::EffectCall(
                Rc::clone(f),
                rest.to_vec(),
                self.call_origin.get(),
            ))),
            (KnownTerm::EffectUnsafePerformEffect, [action]) => match action.as_ref() {
                Value::Pure(value) => Some(Rc::clone(value)),
                Value::EffectCall(f, arguments, _) => {
                    self.apply(Rc::clone(f), arguments.clone(), true, false)
                }
                _ => Some(Rc::new(Value::Call {
                    function: Rc::clone(action),
                    arguments: Vec::new(),
                    uncurried: true,
                    synthetic: false,
                    origin: self.call_origin.get(),
                })),
            },
            _ => None,
        }
    }

    pub fn unary(&self, operator: UnaryOperator, value: SharedValue) -> SharedValue {
        let result = match (operator, value.as_ref()) {
            (UnaryOperator::BooleanNot, Value::Literal(Literal::Boolean(b), _)) => {
                Literal::Boolean(!b)
            }
            (UnaryOperator::IntegerNegate, Value::Literal(Literal::Integer(i), _)) => {
                Literal::Integer((*i as i32).wrapping_neg().into())
            }
            (UnaryOperator::IntegerComplement, Value::Literal(Literal::Integer(i), _)) => {
                Literal::Integer((!(*i as i32)).into())
            }
            (UnaryOperator::ArrayLength, Value::Array(items)) if self.stable(&value) => {
                Literal::Integer(items.len() as i64)
            }
            _ => return Rc::new(Value::Unary(operator, value)),
        };

        self.reduce(Rc::new(Value::Literal(result, self.call_origin.get())))
    }

    pub fn binary(
        &self,
        operator: BinaryOperator,
        left: SharedValue,
        right: SharedValue,
    ) -> SharedValue {
        if let (Value::Literal(a, _), Value::Literal(b, _)) = (left.as_ref(), right.as_ref()) {
            let literal = match (operator, a, b) {
                (BinaryOperator::IntegerAdd, Literal::Integer(a), Literal::Integer(b)) => {
                    Some(Literal::Integer((*a as i32).wrapping_add(*b as i32).into()))
                }
                (BinaryOperator::IntegerSubtract, Literal::Integer(a), Literal::Integer(b)) => {
                    Some(Literal::Integer((*a as i32).wrapping_sub(*b as i32).into()))
                }
                (BinaryOperator::IntegerMultiply, Literal::Integer(a), Literal::Integer(b)) => {
                    let product = *a as f64 * *b as f64;
                    Some(Literal::Integer((product as i64 as i32).into()))
                }
                (BinaryOperator::StringAppend, Literal::String(a), Literal::String(b))
                    if a.as_utf16().len() + b.as_utf16().len() <= 256 =>
                {
                    Some(Literal::String(a.append(b)))
                }
                (BinaryOperator::Comparison { operand, comparison }, a, b)
                    if operand != PrimitiveType::Number =>
                {
                    let order = match (a, b) {
                        (Literal::String(a), Literal::String(b)) => Some(a.cmp(b)),
                        (Literal::Integer(a), Literal::Integer(b)) => Some(a.cmp(b)),
                        (Literal::Boolean(a), Literal::Boolean(b)) => Some(a.cmp(b)),
                        (Literal::Char(a), Literal::Char(b)) if a.len_utf16() == b.len_utf16() => {
                            Some(a.cmp(b))
                        }
                        _ => None,
                    };

                    order.map(|o| {
                        Literal::Boolean(match comparison {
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
                return self.reduce(Rc::new(Value::Literal(literal, self.call_origin.get())));
            }
        }

        if matches!(
            (operator, left.as_ref()),
            (BinaryOperator::BooleanAnd, Value::Literal(Literal::Boolean(true), _))
                | (BinaryOperator::BooleanOr, Value::Literal(Literal::Boolean(false), _))
        ) {
            return self.reduce(right);
        }

        if matches!(
            (operator, right.as_ref()),
            (BinaryOperator::BooleanAnd, Value::Literal(Literal::Boolean(true), _))
                | (BinaryOperator::BooleanOr, Value::Literal(Literal::Boolean(false), _))
        ) {
            return self.reduce(left);
        }

        Rc::new(Value::Binary(operator, left, right))
    }
}
