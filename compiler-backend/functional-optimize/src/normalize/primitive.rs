use std::sync::Arc;

use functional::optimize::call;
use functional::tree::{
    BinaryOperator, Comparison, DeclarationKind, ExpressionId, ExpressionKind, Field,
    FieldIdentity, Global, GlobalId, InstanceIdentity, Literal, Origin, PatternKind, PrimitiveType,
    Representation, SynthesizedEvidence, UnaryOperator,
};
use functional_convert::{
    BINARY_FUNCTIONS, BINARY_INSTANCE_MEMBERS, EQ_INSTANCES, KnownInstance, ORD_FUNCTIONS,
    ORD_INSTANCES, negated_comparison,
};
use la_arena::Arena;

use crate::normalize::apply::Spine;
use crate::normalize::{Environment, Evaluator, InlineHint, KnownTerm, Value, ValueId, known};

const STRING_LIMIT: usize = 256;

pub struct OrderingOperand {
    pub operand: PrimitiveType,
    pub minimum: usize,
}

fn plain_string(values: &Arena<Value>, value: ValueId, remaining: &mut usize) -> Option<()> {
    match values[value] {
        Value::Literal { literal: Literal::String(_), .. } | Value::Local { .. } => Some(()),
        Value::Binary { operator: BinaryOperator::StringAppend, left, right } => {
            *remaining = remaining.checked_sub(1)?;
            plain_string(values, left, remaining)?;
            plain_string(values, right, remaining)
        }
        _ => None,
    }
}

fn fold_integer(operator: BinaryOperator, left: i32, right: i32) -> Option<Literal> {
    let result = match operator {
        BinaryOperator::IntegerAdd => left.wrapping_add(right),
        BinaryOperator::IntegerSubtract => left.wrapping_sub(right),
        BinaryOperator::IntegerMultiply => left.wrapping_mul(right),
        BinaryOperator::IntegerDivide | BinaryOperator::IntegerModulo if right == 0 => 0,
        BinaryOperator::IntegerDivide => left.wrapping_div_euclid(right),
        BinaryOperator::IntegerModulo => left.wrapping_rem_euclid(right),
        BinaryOperator::IntegerAnd => left & right,
        BinaryOperator::IntegerOr => left | right,
        BinaryOperator::IntegerXor => left ^ right,
        BinaryOperator::IntegerShiftLeft => left.wrapping_shl(right as u32),
        BinaryOperator::IntegerShiftRight => left.wrapping_shr(right as u32),
        BinaryOperator::IntegerZeroFillShiftRight => {
            (left as u32).wrapping_shr(right as u32) as i32
        }
        _ => return None,
    };

    Some(Literal::Integer(result.into()))
}

fn finite_number(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

fn fold_number(operator: BinaryOperator, left: &str, right: &str) -> Option<Literal> {
    let left = finite_number(left)?;
    let right = finite_number(right)?;

    let result = match operator {
        BinaryOperator::NumberAdd => left + right,
        BinaryOperator::NumberSubtract => left - right,
        BinaryOperator::NumberMultiply => left * right,
        BinaryOperator::NumberDivide => left / right,
        _ => return None,
    };

    result.is_finite().then(|| Literal::Number(result.to_string().into()))
}

fn fold_boundary(
    values: &mut Arena<Value>,
    operator: BinaryOperator,
    left: ValueId,
    right: ValueId,
    origin: Option<Origin>,
    remaining: &mut usize,
) -> Option<ValueId> {
    let commutative =
        matches!(operator, BinaryOperator::IntegerAdd | BinaryOperator::IntegerMultiply);
    if let Value::Binary { operator: inner, left: prefix, right: last } = values[left]
        && inner == operator
    {
        *remaining = remaining.checked_sub(1)?;
        if let Some(right) = fold_boundary(values, operator, last, right, origin, remaining) {
            return Some(values.alloc(Value::Binary { operator, left: prefix, right }));
        }

        if !commutative || !matches!(values[right], Value::Literal { .. }) {
            return None;
        }

        let left = fold_boundary(values, operator, prefix, right, origin, remaining)?;
        return Some(values.alloc(Value::Binary { operator, left, right: last }));
    }

    let Value::Literal { literal: a, .. } = &values[left] else { return None };
    if let Value::Binary { operator: inner, left: first, right: suffix } = values[right]
        && inner == operator
    {
        *remaining = remaining.checked_sub(1)?;
        if operator == BinaryOperator::StringAppend {
            plain_string(values, suffix, remaining)?;
        }

        if let Some(left) = fold_boundary(values, operator, left, first, origin, remaining) {
            return Some(values.alloc(Value::Binary { operator, left, right: suffix }));
        }

        if !commutative {
            return None;
        }

        let right = fold_boundary(values, operator, left, suffix, origin, remaining)?;
        return Some(values.alloc(Value::Binary { operator, left: first, right }));
    }

    let Value::Literal { literal: b, .. } = &values[right] else { return None };
    let literal = match (operator, a, b) {
        (_, Literal::Integer(a), Literal::Integer(b)) => {
            fold_integer(operator, *a as i32, *b as i32)?
        }
        (BinaryOperator::StringAppend, Literal::String(a), Literal::String(b))
            if a.as_utf16().len() + b.as_utf16().len() <= STRING_LIMIT =>
        {
            Literal::String(a.append(b))
        }
        _ => return None,
    };

    Some(values.alloc(Value::Literal { literal, origin }))
}

fn show_literal(operand: PrimitiveType, value: &Value) -> Option<String> {
    let Value::Literal { literal, .. } = value else { return None };

    match (operand, literal) {
        (PrimitiveType::Integer, Literal::Integer(integer)) => Some(integer.to_string()),
        (PrimitiveType::Number, Literal::Number(text)) => {
            let number = text.parse::<f64>().ok()?;
            let integer = number as i32;
            (number == f64::from(integer)).then(|| format!("{integer}.0"))
        }
        (PrimitiveType::Char, Literal::Char(c))
            if c.len_utf16() == 1 && !c.is_control() && !matches!(c, '\'' | '\\') =>
        {
            Some(format!("'{c}'"))
        }
        (PrimitiveType::String, Literal::String(string))
            if string.as_utf16().len() + 2 <= STRING_LIMIT =>
        {
            let text = string.to_utf8().ok()?;
            let escape = |c: char| c.is_control() || matches!(c, '"' | '\\');
            (!text.contains(escape)).then(|| format!("\"{text}\""))
        }
        _ => None,
    }
}

pub fn field_value(fields: &[(Field, ValueId)], field: &Field) -> Option<ValueId> {
    let label = |other: &Field| {
        other.name == field.name && matches!(other.identity, FieldIdentity::Label(_))
    };
    let (_, value) =
        fields.iter().rev().find(|(other, _)| other.identity == field.identity || label(other))?;
    Some(*value)
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    fn projection(&mut self, record: ValueId, field: &Field) -> ValueId {
        self.values.alloc(Value::Project { record, field: Field::clone(field) })
    }

    fn accessor_call(&mut self, record: ValueId, member: GlobalId, field: &Field) -> ValueId {
        let global = Global { id: member, item_name: field.name.clone() };
        let function = self.values.alloc(Value::Global { global });
        self.values.alloc(Value::Call {
            function,
            arguments: vec![record],
            uncurried: false,
            synthetic: false,
            origin: self.call_origin,
        })
    }

    fn captured_field(&self, record: ValueId, field: &Field) -> Option<ValueId> {
        self.scratch.tick()?;
        if !matches!(field.identity, FieldIdentity::Label(_)) {
            return None;
        }

        let known = match &self.values[record] {
            Value::Local { parameter, .. } => *self.scratch.aggregates.get(&parameter.id)?,
            Value::Global { global } => *self.scratch.records.get(&global.id)?,
            Value::Project { record, field } => self.captured_field(*record, field)?,
            _ => return None,
        };

        let Value::Record { fields } = &self.values[known] else { return None };
        field_value(fields, field)
    }

    pub fn project_member(&mut self, record: ValueId, field: &Field) -> Option<ValueId> {
        let projected = self.project(record, field);
        match (projected, &field.identity) {
            (None, &FieldIdentity::Member(file, term))
                if matches!(self.values[record], Value::Global { .. }) =>
            {
                Some(self.accessor_call(record, GlobalId::Term(file, term), field))
            }
            (projected, _) => projected,
        }
    }

    pub fn project(&mut self, record: ValueId, field: &Field) -> Option<ValueId> {
        self.scratch.tick()?;

        let through = match &self.values[record] {
            Value::Saved { inner, .. } => Some(self.project(*inner, field)?),
            Value::Let { binding, body } => {
                let binding = binding.clone();
                let projected = self.project(*body, field)?;
                return Some(self.values.alloc(Value::Let { binding, body: projected }));
            }
            Value::Global { global } => {
                if let GlobalId::Instance(instance) = global.id
                    && let FieldIdentity::Member(file, term) = field.identity
                    && let Some(member) =
                        self.context.functional_core.known_terms.get(&(file, term))
                    && !member.unfold_as_method()
                    && let Some(known) = self.context.functional_core.known_instances.get(&instance)
                    && !matches!(
                        known,
                        KnownInstance::SemigroupoidBuilder | KnownInstance::SemigroupoidFunction
                    )
                {
                    let operator = if *member == KnownTerm::DataEqEq {
                        let operand = EQ_INSTANCES.iter().find(|(i, _)| i == known);
                        operand.map(|&(_, operand)| BinaryOperator::Comparison {
                            operand,
                            comparison: Comparison::Equal,
                        })
                    } else {
                        let mut operators = BINARY_INSTANCE_MEMBERS.iter();
                        let operator = operators.find(|(m, i, _)| m == member && i == known);
                        operator.map(|&(_, _, operator)| operator)
                    };

                    let Some(operator) = operator else {
                        let member = GlobalId::Term(file, term);
                        return Some(self.accessor_call(record, member, field));
                    };

                    let minimum = self.primitive_arity(&global.clone(), &field.name)?;
                    let primitive = self.primitive(operator, minimum);
                    return Some(self.reduce(primitive));
                }

                match self.unfold(&global.clone(), 0) {
                    Some(value)
                        if matches!(
                            &self.values[value],
                            Value::Record { .. } | Value::Global { .. }
                        ) =>
                    {
                        let depth = self.depth;
                        if depth >= 48 {
                            return None;
                        }
                        self.depth = depth + 1;
                        let projected = self.project(value, field);
                        self.depth = depth;
                        Some(projected?)
                    }
                    _ => None,
                }
            }
            Value::Record { fields } if self.stable(record) => {
                let member = field_value(fields, field)?;
                let selected = match &self.values[member] {
                    Value::Method { hint: InlineHint::Preferred(0), member: value } => {
                        self.progress.preferred = true;
                        *value
                    }
                    Value::Method { hint: InlineHint::Explicit(0), member: value } => {
                        self.progress.forced = true;
                        let function = matches!(
                            &self.values[*value],
                            Value::Closure { .. } | Value::Global { .. }
                        );
                        if function { member } else { *value }
                    }
                    _ => member,
                };

                return Some(self.reduce(selected));
            }
            Value::Evidence { evidence: SynthesizedEvidence::IsSymbol(symbol) }
                if field.name == "reflectSymbol" =>
            {
                return Some(
                    self.alloc_reduced(Value::Reflect { literal: Literal::String(symbol.clone()) }),
                );
            }
            _ => None,
        };

        if let Some(projected) = through {
            let opaque = matches!(
                &self.values[projected],
                Value::Method { hint: InlineHint::Explicit(usize::MAX), .. }
            );
            return Some(if opaque { self.projection(record, field) } else { projected });
        }

        let visible = matches!(
            self.values[record],
            Value::Global { .. } | Value::Record { .. } | Value::Evidence { .. }
        );
        match field.identity {
            FieldIdentity::Member(..) if visible => return None,
            FieldIdentity::Superclass(_) => return None,
            _ => (),
        }

        if (!self.scratch.aggregates.is_empty() || !self.scratch.records.is_empty())
            && let Some(value) = self.captured_field(record, field)
            && matches!(self.values[value], Value::Literal { .. })
        {
            return Some(self.reduce(value));
        }

        Some(self.projection(record, field))
    }

    fn primitive(&mut self, operator: BinaryOperator, minimum: usize) -> ValueId {
        let member = self.values.alloc(Value::Primitive { operator, left: None });
        if minimum == 0 {
            return member;
        }

        let hint = InlineHint::Explicit(minimum);
        self.values.alloc(Value::Method { hint, member })
    }

    pub fn ordering_operand(
        &mut self,
        dictionary: &Global,
        minimum: usize,
        remaining: usize,
    ) -> Option<OrderingOperand> {
        let GlobalId::Instance(id) = dictionary.id else { return None };
        let minimum = minimum.max(self.primitive_arity(dictionary, "compare")?);
        if minimum > 2 {
            return None;
        }

        let core = &self.context.functional_core;
        if let Some(instance) = core.known_instances.get(&id) {
            let &(_, operand) = ORD_INSTANCES.iter().find(|(i, _)| i == instance)?;
            return Some(OrderingOperand { operand, minimum });
        }

        let remaining = remaining.checked_sub(1)?;
        let InstanceIdentity::Derived(owner, _) = id else { return None };
        let (environment, root) = self.definition(dictionary, 0)?;
        let storage = self.storage(environment.module.as_deref());
        if let ExpressionKind::Global { global } = &storage[root].kind {
            return self.ordering_operand(global, minimum, remaining);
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
        self.ordering_operand(global, minimum, remaining)
    }

    pub fn library(
        &mut self,
        function: ValueId,
        global: &Global,
        known: KnownTerm,
        spine: Spine<'_>,
    ) -> Option<ValueId> {
        let arguments = spine.arguments;
        if spine.uncurried {
            let (KnownTerm::RecordUnsafeUnionUnsafeUnionFn, [left, right]) = (known, arguments)
            else {
                return None;
            };
            self.permit_fold(global, 2)?;
            return self.union_records(*left, *right);
        }

        if let [a, b] = arguments
            && let Some((_, operator)) = BINARY_FUNCTIONS.iter().find(|(k, _)| *k == known)
        {
            return Some(self.binary(*operator, *a, *b));
        }

        if let [evidence, operands @ ..] = arguments
            && let Value::Global { global: dictionary } = &self.values[*evidence]
            && let Some((operator, minimum)) = self.comparison(known, &dictionary.clone())
        {
            self.definition(global, arguments.len())?;
            if let [left, right] = operands {
                return Some(self.operation(operator, *left, *right));
            }

            let section = self.primitive(operator, minimum);
            return self.apply_remaining(section, Spine { arguments: operands, ..spine });
        }

        if let [evidence, a, b] = arguments
            && matches!(known, KnownTerm::DataOrdMax | KnownTerm::DataOrdMin)
            && let Value::Global { global: dictionary } = &self.values[*evidence]
            && let Some(ordering) = self.ordering_operand(&dictionary.clone(), 0, 8)
        {
            let (_, _, hint) = self.lookup(global)?;
            if matches!(hint, Some(InlineHint::Explicit(minimum)) if minimum > arguments.len()) {
                return None;
            }

            let operand = ordering.operand;
            let mut lets = Vec::new();
            let origin = self.call_origin;
            let left = self.strict(*a, "left", Representation::Uniform, origin, &mut lets)?;
            let right = self.strict(*b, "right", Representation::Uniform, origin, &mut lets)?;
            let comparison = if known == KnownTerm::DataOrdMax {
                Comparison::LessThan
            } else {
                Comparison::LessThanOrEqual
            };
            let operator = BinaryOperator::Comparison { operand, comparison };
            let test = self.binary(operator, left, right);
            let (yes, no) =
                if known == KnownTerm::DataOrdMax { (right, left) } else { (left, right) };

            let branch = self.values.alloc(Value::Branch { condition: test, then: yes, else_: no });
            return Some(self.wrap(lets, branch));
        }

        if matches!(
            known,
            KnownTerm::DataFunctorVoid
                | KnownTerm::ControlApplyApplySecond
                | KnownTerm::ControlBindBind
        ) && let [dictionary, rest @ ..] = arguments
            && let Value::Global { global } = &self.values[*dictionary]
            && let GlobalId::Instance(InstanceIdentity::Declared(file, id)) = global.id
            && self.context.functional_core.known_thunk_instances.contains_key(&(file, id))
        {
            match (known, rest) {
                (KnownTerm::DataFunctorVoid, [] | [_]) => {
                    self.context.functional_core.known_unit_term?;
                    return Some(self.values.alloc(Value::Void {
                        action: rest.first().copied(),
                        origin: self.call_origin,
                    }));
                }
                (KnownTerm::ControlBindBind, [action, continuation])
                    if self.stable(*continuation) =>
                {
                    return Some(self.values.alloc(Value::BindWith {
                        action: *action,
                        continuation: *continuation,
                        origin: self.call_origin,
                    }));
                }
                (KnownTerm::ControlApplyApplySecond, [first, second])
                    if matches!(&self.values[*first], Value::Local { .. })
                        && matches!(&self.values[*second], Value::Local { .. }) =>
                {
                    let ignored = self.fresh("ignored".into(), Representation::Uniform)?;
                    return Some(self.values.alloc(Value::Bind {
                        action: *first,
                        parameter: ignored,
                        body: *second,
                        origin: self.call_origin,
                    }));
                }
                _ => (),
            }
        }

        match (known, arguments) {
            (KnownTerm::RecordBuilderBuildFromScratch, [builder]) => {
                self.definition(global, 1)?;
                self.build_record(*builder, None)
            }
            (KnownTerm::RecordUnsafeUnionUnsafeUnion, [left, right]) => {
                self.permit_fold(global, 2)?;
                self.union_records(*left, *right)
            }
            _ if known.is_builder_step() => self.builder_step(known, arguments),
            (
                KnownTerm::RecordUnsafeUnsafeHas
                | KnownTerm::RecordUnsafeUnsafeDelete
                | KnownTerm::RecordUnsafeUnsafeSet,
                _,
            ) => {
                self.permit_fold(global, arguments.len())?;
                self.record_operation(known, arguments)
            }
            (KnownTerm::RecordUnsafeUnsafeGet, [label, rest @ ..]) => {
                let Value::Literal { literal: Literal::String(label), .. } = &self.values[*label]
                else {
                    return None;
                };
                let field = self.context.builder.label_field(label.to_utf8().ok()?.into());
                match rest {
                    [] => Some(self.values.alloc(Value::Getter { field })),
                    [record, arguments @ ..] => {
                        let value = self.project(*record, &field)?;
                        self.apply_remaining(value, Spine { arguments, ..spine })
                    }
                }
            }
            (KnownTerm::UnsafeCoerceUnsafeCoerce, [value, arguments @ ..]) => {
                self.apply_remaining(*value, Spine { arguments, ..spine })
            }
            (KnownTerm::DataArrayLength, [value]) => {
                Some(self.unary(UnaryOperator::ArrayLength, *value))
            }
            (KnownTerm::DataArrayIndex, [array, index]) => {
                self.permit_fold(global, 2)?;
                self.array_lookup(*array, *index)
            }
            (KnownTerm::DataEnumToCharCode, [value]) => {
                self.permit_fold(global, 1)?;
                let literal = Literal::Integer(self.char_code(*value)?.into());
                Some(self.values.alloc(Value::Literal { literal, origin: self.call_origin }))
            }
            (KnownTerm::DataShow(operand), [value]) => {
                self.permit_fold(global, 1)?;
                let text = show_literal(operand, &self.values[*value])?;
                let literal = Literal::String(text.into());
                Some(self.values.alloc(Value::Literal { literal, origin: self.call_origin }))
            }
            (KnownTerm::DataShowArray, [display, array]) => {
                self.permit_fold(global, 2)?;
                let literal = self.show_array(*display, *array)?;
                Some(self.values.alloc(Value::Literal { literal, origin: self.call_origin }))
            }
            (KnownTerm::DataArrayUnsafeIndex, [evidence, array, index])
                if matches!(self.values[*evidence], Value::Trivial) =>
            {
                Some(self.values.alloc(Value::Index { array: *array, index: *index }))
            }
            (KnownTerm::DataFunctionUncurriedRunFn(n), [f, rest @ ..]) if n == rest.len() => {
                self.apply(*f, Spine::uncurried(rest))
            }
            (KnownTerm::DataFunctionUncurriedRunFn(2..), [argument])
                if matches!(&self.values[*argument], Value::Global { .. })
                    && self.stable(*argument) =>
            {
                let adapter = Spine { synthetic: true, ..spine };
                Some(self.values.alloc(adapter.residual(function, self.call_origin)))
            }
            (
                KnownTerm::EffectRefModify | KnownTerm::ControlMonadSTInternalModify,
                &[function, reference],
            ) if matches!(self.values[reference], Value::Local { .. }) && self.stable(function) => {
                self.permit_fold(global, 2)?;
                let origin = self.call_origin;
                Some(self.values.alloc(Value::Modify { function, reference, origin }))
            }
            (runner, [function, rest @ ..]) if runner.effect_runner() == Some(rest.len()) => {
                Some(self.values.alloc(Value::EffectCall {
                    function: *function,
                    arguments: rest.to_vec(),
                    origin: self.call_origin,
                }))
            }
            (KnownTerm::EffectUnsafePerformEffect, [action]) => match &self.values[*action] {
                Value::Pure { value } => Some(*value),
                Value::EffectCall { function: f, arguments, .. } => {
                    self.apply(*f, Spine::uncurried(&arguments.clone()))
                }
                _ => Some(self.values.alloc(Value::Call {
                    function: *action,
                    arguments: Vec::new(),
                    uncurried: true,
                    synthetic: false,
                    origin: self.call_origin,
                })),
            },
            _ => None,
        }
    }

    pub fn permit_fold(&mut self, global: &Global, arity: usize) -> Option<()> {
        let directives = self.definitions.directives;
        let (_, module) = self.definitions.resolve(self.context, global.id)?;
        let hint = directives.hint(module.map(AsRef::as_ref), global);
        (!matches!(hint, Some(InlineHint::Explicit(minimum)) if minimum > arity)).then_some(())
    }

    fn global_array(&mut self, value: ValueId) -> Option<(Environment, Arc<[ExpressionId]>)> {
        let Value::Global { global } = &self.values[value] else { return None };
        let global = global.clone();
        let (environment, root, hint) = self.lookup(&global)?;
        if matches!(hint, Some(InlineHint::Explicit(minimum)) if minimum > 0) {
            return None;
        }

        let storage = self.storage(environment.module.as_deref());
        let ExpressionKind::Array { elements } = &storage[root].kind else { return None };
        let elements = Arc::clone(elements);
        self.check_initializers([global.id], &[])?;
        Some((environment, elements))
    }

    fn array_lookup(&mut self, array: ValueId, index: ValueId) -> Option<ValueId> {
        let Value::Literal { literal: Literal::Integer(index), .. } = self.values[index] else {
            return None;
        };

        let array = known(self.values, array);
        let index = usize::try_from(index).unwrap_or(usize::MAX);
        let item = if let Some(items) = self.array_items(array) {
            items.get(index).copied()
        } else {
            let (environment, elements) = self.global_array(array)?;
            let storage = self.storage(environment.module.as_deref());
            match elements.get(index).map(|&id| (id, &storage[id].kind)) {
                Some((id, ExpressionKind::Global { .. } | ExpressionKind::Literal { .. })) => {
                    Some(self.evaluate(&environment, id)?)
                }
                Some(_) => return None,
                None => None,
            }
        };

        let term = match item.map(|item| &self.values[item]) {
            Some(Value::Literal { .. } | Value::Local { .. }) => KnownTerm::DataMaybeJust,
            Some(Value::Global { global }) => {
                self.lookup(&global.clone())?;
                KnownTerm::DataMaybeJust
            }
            Some(_) => return None,
            None => KnownTerm::DataMaybeNothing,
        };

        let terms = &self.context.functional_core.known_terms;
        let (&(file, id), _) = terms.iter().find(|(_, known)| **known == term)?;
        let (declaration, _) = self.definitions.resolve(self.context, GlobalId::Term(file, id))?;
        let DeclarationKind::Constructor { arity, .. } = declaration.kind else { return None };
        if arity != usize::from(item.is_some()) {
            return None;
        }

        let constructor = Global::clone(&declaration.global);
        let arguments = item.into_iter().collect();
        Some(self.values.alloc(Value::Construct { constructor, arguments }))
    }

    fn show_array(&mut self, display: ValueId, array: ValueId) -> Option<Literal> {
        let Value::Global { global } = &self.values[display] else { return None };
        let KnownTerm::DataShow(operand) = self.known_term(global.id)? else { return None };
        self.permit_fold(&global.clone(), 1)?;

        let Value::Array { items } = &self.values[known(self.values, array)] else { return None };
        let mut text = vec![b'[' as u16];
        for (index, &item) in items.iter().enumerate() {
            if index > 0 {
                text.push(b',' as u16);
            }

            text.extend(show_literal(operand, &self.values[item])?.encode_utf16());
            if text.len() >= STRING_LIMIT {
                return None;
            }
        }
        text.push(b']' as u16);

        Some(Literal::String(lowering::StringLiteral::from_utf16(text)))
    }

    fn char_code(&mut self, mut value: ValueId) -> Option<u16> {
        if let Value::Global { global } = &self.values[value]
            && matches!(global.id, GlobalId::Generated(..))
        {
            value = self.unfold(&global.clone(), 0)?;
        }

        match &self.values[known(self.values, value)] {
            Value::Literal { literal: Literal::Char(c), .. } => u16::try_from(*c).ok(),
            Value::Global { global } => match self.known_term(global.id)? {
                KnownTerm::DataBoundedBottomChar => Some(0),
                KnownTerm::DataBoundedTopChar => Some(u16::MAX),
                _ => None,
            },
            _ => None,
        }
    }

    fn comparison(
        &mut self,
        known: KnownTerm,
        dictionary: &Global,
    ) -> Option<(BinaryOperator, usize)> {
        let (operand, comparison, minimum) = if known == KnownTerm::DataEqNotEq {
            let GlobalId::Instance(id) = dictionary.id else { return None };
            let instance = self.context.functional_core.known_instances.get(&id)?;
            let &(_, operand) = EQ_INSTANCES.iter().find(|(i, _)| i == instance)?;
            let minimum = self.primitive_arity(dictionary, "eq")?;
            if minimum > 2 {
                return None;
            }
            (operand, Comparison::NotEqual, minimum)
        } else {
            let &(_, comparison) = ORD_FUNCTIONS.iter().find(|(k, _)| *k == known)?;
            let OrderingOperand { operand, minimum } = self.ordering_operand(dictionary, 0, 8)?;
            (operand, comparison, minimum)
        };

        Some((BinaryOperator::Comparison { operand, comparison }, minimum))
    }

    pub fn operation(
        &mut self,
        operator: BinaryOperator,
        left: ValueId,
        right: ValueId,
    ) -> ValueId {
        if let BinaryOperator::Comparison { operand, comparison } = operator
            && let Some(comparison) = negated_comparison(operand, comparison)
        {
            let operator = BinaryOperator::Comparison { operand, comparison };
            let value = self.binary(operator, left, right);
            return self.unary(UnaryOperator::BooleanNot, value);
        }

        self.binary(operator, left, right)
    }

    pub fn unary(&mut self, operator: UnaryOperator, value: ValueId) -> ValueId {
        if operator == UnaryOperator::ArrayLength
            && let Some((_, elements)) = self.global_array(value)
        {
            let literal = Literal::Integer(elements.len() as i64);
            return self.alloc_reduced(Value::Literal { literal, origin: self.call_origin });
        }

        let result = match (operator, &self.values[value]) {
            (UnaryOperator::BooleanNot, Value::Literal { literal: Literal::Boolean(b), .. }) => {
                Literal::Boolean(!b)
            }
            (UnaryOperator::IntegerNegate, Value::Literal { literal: Literal::Integer(i), .. }) => {
                Literal::Integer((*i as i32).wrapping_neg().into())
            }
            (
                UnaryOperator::IntegerComplement,
                Value::Literal { literal: Literal::Integer(i), .. },
            ) => Literal::Integer((!(*i as i32)).into()),
            (UnaryOperator::ArrayLength, _) if let Some(items) = self.array_items(value) => {
                Literal::Integer(items.len() as i64)
            }
            _ => return self.values.alloc(Value::Unary { operator, value }),
        };

        self.alloc_reduced(Value::Literal { literal: result, origin: self.call_origin })
    }

    pub fn binary(&mut self, operator: BinaryOperator, left: ValueId, right: ValueId) -> ValueId {
        if matches!(
            operator,
            BinaryOperator::IntegerAdd
                | BinaryOperator::IntegerMultiply
                | BinaryOperator::StringAppend
        ) && let Some(value) =
            fold_boundary(self.values, operator, left, right, self.call_origin, &mut 48)
        {
            return self.reduce(value);
        }

        if let (Value::Literal { literal: a, .. }, Value::Literal { literal: b, .. }) =
            (&self.values[left], &self.values[right])
        {
            let literal = match (operator, a, b) {
                (BinaryOperator::BooleanAnd, Literal::Boolean(a), Literal::Boolean(b)) => {
                    Some(Literal::Boolean(*a && *b))
                }
                (BinaryOperator::BooleanOr, Literal::Boolean(a), Literal::Boolean(b)) => {
                    Some(Literal::Boolean(*a || *b))
                }
                (BinaryOperator::Comparison { comparison, .. }, a, b) => {
                    let order = match (a, b) {
                        (Literal::String(a), Literal::String(b)) => Some(a.cmp(b)),
                        (Literal::Integer(a), Literal::Integer(b)) => Some(a.cmp(b)),
                        (Literal::Number(a), Literal::Number(b)) => finite_number(a)
                            .zip(finite_number(b))
                            .and_then(|(a, b)| a.partial_cmp(&b)),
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
                (_, Literal::Integer(a), Literal::Integer(b)) => {
                    fold_integer(operator, *a as i32, *b as i32)
                }
                (_, Literal::Number(a), Literal::Number(b)) => fold_number(operator, a, b),
                _ => None,
            };

            if let Some(literal) = literal {
                return self.alloc_reduced(Value::Literal { literal, origin: self.call_origin });
            }
        }

        let neutral = |value: ValueId| {
            matches!(
                (operator, &self.values[value]),
                (
                    BinaryOperator::BooleanAnd,
                    Value::Literal { literal: Literal::Boolean(true), .. }
                ) | (
                    BinaryOperator::BooleanOr,
                    Value::Literal { literal: Literal::Boolean(false), .. }
                )
            )
        };

        if neutral(left) {
            return self.reduce(right);
        }

        if neutral(right) {
            return self.reduce(left);
        }

        self.values.alloc(Value::Binary { operator, left, right })
    }
}
