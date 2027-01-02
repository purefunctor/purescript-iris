use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use functional::optimize::{call, local_uses};
use functional::tree::{
    ArrayElement, BinaryOperator, Binding, CaseAlternative, Comparison, EffectExpression,
    EffectLoop, EffectStatement, ExpressionId, ExpressionKind, FieldIdentity, Global, GlobalId,
    InstanceIdentity, Literal, Parameter, PatternId, PatternKind, PrimitiveType, RecordField,
    RecordUpdate, Representation, UnaryOperator, UnboxedPrimitive,
};
use indexing::{IndexedTermItemKind, TypeItemId};
use itertools::Itertools;
use smol_str::SmolStr;

use crate::known::{KnownInstance, KnownTerm};
use crate::normalize::direct_projection;
use crate::{Context, ConversionResult};

mod builder;

pub const BINARY_INSTANCE_MEMBERS: &[(KnownTerm, KnownInstance, BinaryOperator)] = &[
    (
        KnownTerm::DataHeytingAlgebraConj,
        KnownInstance::HeytingAlgebraBoolean,
        BinaryOperator::BooleanAnd,
    ),
    (
        KnownTerm::DataHeytingAlgebraDisj,
        KnownInstance::HeytingAlgebraBoolean,
        BinaryOperator::BooleanOr,
    ),
    (KnownTerm::DataSemiringAdd, KnownInstance::SemiringInt, BinaryOperator::IntegerAdd),
    (KnownTerm::DataRingSub, KnownInstance::RingInt, BinaryOperator::IntegerSubtract),
    (KnownTerm::DataSemiringMul, KnownInstance::SemiringInt, BinaryOperator::IntegerMultiply),
    (KnownTerm::DataSemiringAdd, KnownInstance::SemiringNumber, BinaryOperator::NumberAdd),
    (KnownTerm::DataRingSub, KnownInstance::RingNumber, BinaryOperator::NumberSubtract),
    (KnownTerm::DataSemiringMul, KnownInstance::SemiringNumber, BinaryOperator::NumberMultiply),
    (
        KnownTerm::DataEuclideanRingDiv,
        KnownInstance::EuclideanRingInt,
        BinaryOperator::IntegerDivide,
    ),
    (
        KnownTerm::DataEuclideanRingMod,
        KnownInstance::EuclideanRingInt,
        BinaryOperator::IntegerModulo,
    ),
    (
        KnownTerm::DataEuclideanRingDiv,
        KnownInstance::EuclideanRingNumber,
        BinaryOperator::NumberDivide,
    ),
    (KnownTerm::DataSemigroupAppend, KnownInstance::SemigroupString, BinaryOperator::StringAppend),
];

pub const BINARY_FUNCTIONS: &[(KnownTerm, BinaryOperator)] = &[
    (KnownTerm::DataIntBitsAnd, BinaryOperator::IntegerAnd),
    (KnownTerm::DataIntBitsOr, BinaryOperator::IntegerOr),
    (KnownTerm::DataIntBitsXor, BinaryOperator::IntegerXor),
    (KnownTerm::DataIntBitsShl, BinaryOperator::IntegerShiftLeft),
    (KnownTerm::DataIntBitsShr, BinaryOperator::IntegerShiftRight),
    (KnownTerm::DataIntBitsZshr, BinaryOperator::IntegerZeroFillShiftRight),
];

pub const EQ_INSTANCES: &[(KnownInstance, PrimitiveType)] = &[
    (KnownInstance::EqBoolean, PrimitiveType::Boolean),
    (KnownInstance::EqInt, PrimitiveType::Integer),
    (KnownInstance::EqNumber, PrimitiveType::Number),
    (KnownInstance::EqChar, PrimitiveType::Char),
    (KnownInstance::EqString, PrimitiveType::String),
];

pub const ORD_INSTANCES: &[(KnownInstance, PrimitiveType)] = &[
    (KnownInstance::OrdBoolean, PrimitiveType::Boolean),
    (KnownInstance::OrdInt, PrimitiveType::Integer),
    (KnownInstance::OrdNumber, PrimitiveType::Number),
    (KnownInstance::OrdChar, PrimitiveType::Char),
    (KnownInstance::OrdString, PrimitiveType::String),
];

pub const ORD_FUNCTIONS: &[(KnownTerm, Comparison)] = &[
    (KnownTerm::DataOrdLessThan, Comparison::LessThan),
    (KnownTerm::DataOrdLessThanOrEq, Comparison::LessThanOrEqual),
    (KnownTerm::DataOrdGreaterThan, Comparison::GreaterThan),
    (KnownTerm::DataOrdGreaterThanOrEq, Comparison::GreaterThanOrEqual),
];

fn unary_operator(known: KnownTerm) -> Option<UnaryOperator> {
    match known {
        KnownTerm::DataIntBitsComplement => Some(UnaryOperator::IntegerComplement),
        KnownTerm::DataArrayLength => Some(UnaryOperator::ArrayLength),
        _ => None,
    }
}

pub fn negated_comparison(operand: PrimitiveType, comparison: Comparison) -> Option<Comparison> {
    match (operand, comparison) {
        (PrimitiveType::Number, Comparison::GreaterThan) => Some(Comparison::LessThanOrEqual),
        (PrimitiveType::Number, Comparison::GreaterThanOrEqual) => Some(Comparison::LessThan),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub enum ModifyResult {
    State,
    Record(ExpressionId),
    Unit(ExpressionId),
}

impl<'c, Q> Context<'c, Q>
where
    Q: checking::ExternalQueries,
{
    pub(super) fn application(
        &mut self,
        function: ExpressionId,
        arguments: impl IntoIterator<Item = ExpressionId>,
    ) -> ConversionResult<ExpressionId> {
        self.application_with_synthetic(function, arguments, false, None)
    }

    pub(super) fn typed_application(
        &mut self,
        function: ExpressionId,
        arguments: impl IntoIterator<Item = ExpressionId>,
        result_type: checking::TypeId,
    ) -> ConversionResult<ExpressionId> {
        self.application_with_synthetic(function, arguments, false, Some(result_type))
    }

    pub(super) fn synthetic_application(
        &mut self,
        function: ExpressionId,
        arguments: impl IntoIterator<Item = ExpressionId>,
    ) -> ConversionResult<ExpressionId> {
        self.application_with_synthetic(function, arguments, true, None)
    }

    fn application_with_synthetic(
        &mut self,
        function: ExpressionId,
        arguments: impl IntoIterator<Item = ExpressionId>,
        synthetic: bool,
        result_type: Option<checking::TypeId>,
    ) -> ConversionResult<ExpressionId> {
        let arguments = arguments.into_iter();
        let arguments = arguments.collect_vec();
        if arguments.is_empty() {
            return Ok(function);
        }
        let mut synthetic = synthetic || self.application_is_synthetic(function);
        let (known_function, known_arguments) = self.application_spine(function, &arguments);
        if let ExpressionKind::Constructor { global } = &self.storage[known_function].kind {
            let global = global.clone();
            let GlobalId::Term(file_id, term_id) = global.id else {
                unreachable!("invariant violated: constructor has a non-term global identity")
            };
            let arity = self.constructor_arity(file_id, term_id)?;
            if known_arguments.len() == arity {
                return Ok(self.constructor_value(&global, known_arguments));
            }
            synthetic = true;
        }
        if let Some(known) = self.known_term(known_function)
            && let Some(expression) = self.known_application(
                known_function,
                known,
                &known_arguments,
                synthetic,
                result_type,
            )?
        {
            return Ok(expression);
        }
        if let Some(expression) =
            self.stylex_intrinsic(known_function, &known_arguments, result_type)?
        {
            return Ok(expression);
        }

        let function = self.call_target(function)?;
        Ok(self.expression(ExpressionKind::Application {
            function,
            arguments: arguments.into(),
            synthetic,
        }))
    }

    fn call_target(&mut self, function: ExpressionId) -> ConversionResult<ExpressionId> {
        let mut result = function;
        while let ExpressionKind::Let { body, .. } = self.storage[result].kind {
            result = body;
        }

        if result == function
            || !direct_projection(&self.storage, result)
            || direct_projection(&self.storage, function)
        {
            return Ok(function);
        }

        let mut bindings = Vec::new();
        let body =
            self.let_bound_local(function, "callback", Representation::Heap, &mut bindings)?;

        Ok(self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body,
        }))
    }

    fn known_application(
        &mut self,
        known_function: ExpressionId,
        known: KnownTerm,
        known_arguments: &[ExpressionId],
        synthetic: bool,
        result_type: Option<checking::TypeId>,
    ) -> ConversionResult<Option<ExpressionId>> {
        if let KnownTerm::DataFunctionUncurriedMkFn(arity) = known
            && arity >= 1
            && let [function] = known_arguments
            && let Some((parameters, body)) = self.uncurried_parameters(*function, arity)
        {
            let parameters = parameters.into();
            let abstraction = ExpressionKind::UncurriedAbstraction { parameters, body };
            return Ok(Some(self.expression(abstraction)));
        }
        if let KnownTerm::DataFunctionUncurriedRunFn(arity) = known
            && let Some((function, arguments)) = known_arguments.split_first()
            && arguments.len() == arity
        {
            if self.known_term(*function) == Some(KnownTerm::RecordUnsafeUnionUnsafeUnionFn)
                && let [left, right] = arguments
                && let Some(fields) = self.literal_record_union(*left, *right)
            {
                return Ok(Some(self.expression(ExpressionKind::Record { fields })));
            }

            let function = self.call_target(*function)?;
            return Ok(Some(self.expression(ExpressionKind::UncurriedApplication {
                function,
                arguments: arguments.into(),
                synthetic,
            })));
        }
        if let KnownTerm::EffectUncurriedMkEffectFn(arity)
        | KnownTerm::ControlMonadSTUncurriedMkSTFn(arity) = known
            && arity >= 1
            && let [function] = known_arguments
            && let Some((parameters, action)) = self.uncurried_parameters(*function, arity)
        {
            let body = self.expression(ExpressionKind::UncurriedApplication {
                function: action,
                arguments: [].into(),
                synthetic: false,
            });
            let parameters = parameters.into();
            let abstraction = ExpressionKind::UncurriedAbstraction { parameters, body };
            return Ok(Some(self.expression(abstraction)));
        }
        if let KnownTerm::EffectUncurriedRunEffectFn(arity)
        | KnownTerm::ControlMonadSTUncurriedRunSTFn(arity) = known
            && arity >= 1
            && let Some((function, arguments)) = known_arguments.split_first()
            && arguments.len() == arity
        {
            let effect = EffectExpression::UncurriedApplication {
                function: *function,
                arguments: arguments.into(),
            };
            return Ok(Some(self.expression(ExpressionKind::Effect { effect })));
        }
        if known == KnownTerm::DataFunctionApply
            && let [function, argument] = known_arguments
        {
            let application =
                self.application_with_synthetic(*function, [*argument], synthetic, result_type)?;
            return Ok(Some(application));
        }
        if known == KnownTerm::DataFunctionApplyFlipped
            && let [argument, function] = known_arguments
        {
            let application =
                self.flipped_application(*argument, *function, synthetic, result_type)?;
            return Ok(Some(application));
        }
        if let Some(composition) =
            self.known_composition_application(known, known_arguments, synthetic)?
        {
            return Ok(Some(composition));
        }
        if let Some(record) = self.known_record_build(known, known_arguments)? {
            return Ok(Some(record));
        }
        if let Some(reference) = self.known_reference_application(known, known_arguments)? {
            return Ok(Some(reference));
        }
        if let Some(expression) = self.known_service_application(known, known_arguments)? {
            return Ok(Some(expression));
        }
        if let Some(expression) = self.known_eff_application(known, known_arguments)? {
            return Ok(Some(expression));
        }
        if let Some(traversal) = self.known_array_traversal(known, known_arguments)? {
            return Ok(Some(traversal));
        }
        if let Some(effect) =
            self.known_effect_application(known_function, known, known_arguments)?
        {
            return Ok(Some(self.expression(ExpressionKind::Effect { effect })));
        }
        if let Some([argument]) = self.known_instance_member_arguments(
            known,
            known_arguments,
            KnownTerm::ControlCategoryIdentity,
            KnownInstance::CategoryFunction,
        ) {
            if matches!(self.storage[*argument].kind, ExpressionKind::Project { .. }) {
                self.folded_projections.insert(*argument);
            }
            return Ok(Some(*argument));
        }
        if known == KnownTerm::UnsafeCoerceUnsafeCoerce
            && let [argument] = known_arguments
        {
            return Ok(Some(*argument));
        }
        if matches!(
            known,
            KnownTerm::EffectUnsafePerformEffect | KnownTerm::ControlMonadSTInternalRun
        ) && let [action] = known_arguments
            && let ExpressionKind::Effect { effect } = &self.storage[*action].kind
        {
            if let EffectExpression::Pure(value) = effect {
                return Ok(Some(*value));
            }

            if known == KnownTerm::ControlMonadSTInternalRun {
                let run = ExpressionKind::UncurriedApplication {
                    function: *action,
                    arguments: [].into(),
                    synthetic,
                };
                return Ok(Some(self.expression(run)));
            }
        }
        if known == KnownTerm::PartialUnsafeUnsafePartial
            && let [function, arguments @ ..] = known_arguments
            && let ExpressionKind::Abstraction { implicit: true, .. } = self.storage[*function].kind
        {
            let evidence = self.expression(ExpressionKind::TrivialEvidence);
            let discharged = self.synthetic_application(*function, [evidence])?;

            let application = self.application_with_synthetic(
                discharged,
                arguments.iter().copied(),
                synthetic,
                result_type,
            )?;
            return Ok(Some(application));
        }
        if known == KnownTerm::SafeCoerceCoerce
            && let [_, argument] = known_arguments
        {
            return Ok(Some(*argument));
        }
        if let Some(kind) = self.known_operator_application(known, known_arguments)? {
            return Ok(Some(self.expression(kind)));
        }
        Ok(None)
    }

    pub(super) fn constructor_value(
        &mut self,
        global: &Global,
        arguments: impl IntoIterator<Item = ExpressionId>,
    ) -> ExpressionId {
        let global = global.clone();
        let arguments = arguments.into_iter().collect();
        let constructor = self.expression(ExpressionKind::Constructor { global });
        self.expression(ExpressionKind::Construct { constructor, arguments })
    }

    fn known_composition_application(
        &mut self,
        known: KnownTerm,
        arguments: &[ExpressionId],
        synthetic: bool,
    ) -> ConversionResult<Option<ExpressionId>> {
        if let Some(arguments) = self.known_instance_member_arguments(
            known,
            arguments,
            KnownTerm::ControlSemigroupoidCompose,
            KnownInstance::SemigroupoidFunction,
        ) && let [outer, inner, remaining @ ..] = arguments
            && let [] | [_] = remaining
        {
            let composition = self.function_composition(
                *outer,
                *inner,
                remaining.first().copied(),
                false,
                synthetic,
            )?;
            return Ok(Some(composition));
        }
        if known == KnownTerm::ControlSemigroupoidComposeFlipped
            && let [dictionary, inner, outer, remaining @ ..] = arguments
            && let [] | [_] = remaining
            && self.known_instance(*dictionary) == Some(KnownInstance::SemigroupoidFunction)
        {
            let composition = self.function_composition(
                *outer,
                *inner,
                remaining.first().copied(),
                true,
                synthetic,
            )?;
            return Ok(Some(composition));
        }
        Ok(None)
    }

    fn known_operator_application(
        &mut self,
        known: KnownTerm,
        arguments: &[ExpressionId],
    ) -> QueryResult<Option<ExpressionKind>> {
        if let Some([value]) = self.known_instance_member_arguments(
            known,
            arguments,
            KnownTerm::DataHeytingAlgebraNot,
            KnownInstance::HeytingAlgebraBoolean,
        ) {
            return Ok(Some(ExpressionKind::Unary {
                operator: UnaryOperator::BooleanNot,
                value: *value,
            }));
        }
        if known == KnownTerm::DataRingNegate
            && let [dictionary, value] = arguments
        {
            if self.known_instance(*dictionary) == Some(KnownInstance::RingInt) {
                return Ok(Some(ExpressionKind::Unary {
                    operator: UnaryOperator::IntegerNegate,
                    value: *value,
                }));
            }
            if self.known_instance(*dictionary) == Some(KnownInstance::RingNumber) {
                return Ok(Some(ExpressionKind::Unary {
                    operator: UnaryOperator::NumberNegate,
                    value: *value,
                }));
            }
        }
        for &(member, instance, operator) in BINARY_INSTANCE_MEMBERS {
            if let Some([left, right]) =
                self.known_instance_member_arguments(known, arguments, member, instance)
            {
                return Ok(Some(ExpressionKind::Binary { operator, left: *left, right: *right }));
            }
        }
        for &(function, operator) in BINARY_FUNCTIONS {
            if known == function
                && let [left, right] = arguments
            {
                return Ok(Some(ExpressionKind::Binary { operator, left: *left, right: *right }));
            }
        }
        if let [value] = arguments
            && let Some(operator) = unary_operator(known)
        {
            return Ok(Some(ExpressionKind::Unary { operator, value: *value }));
        }
        if let Some([left, right]) = self.known_instance_member_arguments(
            known,
            arguments,
            KnownTerm::DataSemigroupAppend,
            KnownInstance::SemigroupArray,
        ) {
            return Ok(Some(self.array_concatenation(*left, *right)));
        }
        if known == KnownTerm::DataSemigroupConcatArray
            && let [left, right] = arguments
        {
            return Ok(Some(self.array_concatenation(*left, *right)));
        }
        if known == KnownTerm::DataStringCodePointsToCodePointArray
            && let [string] = arguments
            && let ExpressionKind::Literal { literal: Literal::String(string) } =
                &self.storage[*string].kind
        {
            let code_points = char::decode_utf16(string.as_utf16().iter().copied());
            let code_points = code_points.map(|code_point| match code_point {
                Ok(character) => u32::from(character),
                Err(error) => u32::from(error.unpaired_surrogate()),
            });
            let code_points = code_points.collect_vec();
            let elements = code_points.into_iter().map(|code_point| {
                let literal = Literal::Integer(i64::from(code_point));
                self.expression(ExpressionKind::Literal { literal })
            });
            return Ok(Some(ExpressionKind::Array { elements: elements.collect() }));
        }
        if known == KnownTerm::DataArrayUnsafeIndex
            && let [_, value, index] = arguments
        {
            return Ok(Some(ExpressionKind::Index { value: *value, index: *index }));
        }
        if known == KnownTerm::RecordUnsafeUnsafeGet
            && let [label, record] = arguments
            && let Some(label) = self.literal_label(*label)
        {
            let field = self.label_field(label);
            return Ok(Some(ExpressionKind::Project { record: *record, field }));
        }
        if known == KnownTerm::RecordUnsafeUnsafeSet
            && let [label, value, record] = arguments
            && let Some(label) = self.literal_label(*label)
        {
            let field = self.label_field(label);
            let updates = [RecordUpdate::Leaf { field, expression: *value }].into();
            return Ok(Some(ExpressionKind::RecordUpdate { record: *record, updates }));
        }
        if known == KnownTerm::RecordUnsafeUnsafeHas
            && let [label, record] = arguments
            && let Some(label) = self.literal_label(*label)
            && let Some(fields) = self.literal_record_fields(*record)
        {
            let has = fields.iter().any(|field| field.field.name == label);
            return Ok(Some(ExpressionKind::Literal { literal: Literal::Boolean(has) }));
        }
        if known == KnownTerm::RecordUnsafeUnsafeDelete
            && let [label, record] = arguments
            && let Some(label) = self.literal_label(*label)
            && let Some(fields) = self.literal_record_fields(*record)
        {
            let fields = fields.iter().filter(|field| field.field.name != label).cloned();
            return Ok(Some(ExpressionKind::Record { fields: fields.collect() }));
        }
        if known == KnownTerm::RecordUnsafeUnionUnsafeUnion
            && let [left, right] = arguments
            && let Some(fields) = self.literal_record_union(*left, *right)
        {
            return Ok(Some(ExpressionKind::Record { fields }));
        }
        if known == KnownTerm::DataEqEq
            && let [record, left, right] = arguments
            && let Some(operand) = self.known_primitive_instance(*record, EQ_INSTANCES)
        {
            let operator = BinaryOperator::Comparison { operand, comparison: Comparison::Equal };
            return Ok(Some(ExpressionKind::Binary { operator, left: *left, right: *right }));
        }
        if known == KnownTerm::DataEqNotEq
            && let [dictionary, left, right] = arguments
            && let Some(operand) = self.known_primitive_instance(*dictionary, EQ_INSTANCES)
        {
            let operator = BinaryOperator::Comparison { operand, comparison: Comparison::NotEqual };
            return Ok(Some(ExpressionKind::Binary { operator, left: *left, right: *right }));
        }
        for &(function, comparison) in ORD_FUNCTIONS {
            if known == function
                && let [dictionary, left, right] = arguments
                && let Some(operand) = self.known_primitive_instance(*dictionary, ORD_INSTANCES)
            {
                let kind = self.primitive_comparison(operand, comparison, *left, *right);
                return Ok(Some(kind));
            }
        }
        Ok(None)
    }

    fn primitive_comparison(
        &mut self,
        operand: PrimitiveType,
        comparison: Comparison,
        left: ExpressionId,
        right: ExpressionId,
    ) -> ExpressionKind {
        let Some(negated) = negated_comparison(operand, comparison) else {
            let operator = BinaryOperator::Comparison { operand, comparison };
            return ExpressionKind::Binary { operator, left, right };
        };
        let operator = BinaryOperator::Comparison { operand, comparison: negated };
        let value = self.expression(ExpressionKind::Binary { operator, left, right });
        ExpressionKind::Unary { operator: UnaryOperator::BooleanNot, value }
    }

    pub fn known_case(
        &mut self,
        scrutinees: &[ExpressionId],
        alternatives: &[CaseAlternative],
    ) -> ConversionResult<Option<ExpressionId>> {
        let [scrutinee] = scrutinees else { return Ok(None) };
        let (function, arguments) = self.application_spine(*scrutinee, &[]);
        match (self.known_term(function), arguments.as_slice()) {
            (Some(KnownTerm::DataArrayIndex), [array, index]) => {
                return self.array_index_case(function, *array, Some(*index), alternatives);
            }
            (Some(KnownTerm::DataArrayHead), [array]) => {
                return self.array_index_case(function, *array, None, alternatives);
            }
            (Some(KnownTerm::DataOrdCompare), _) => (),
            _ => return Ok(None),
        }
        let [record, left, right] = *arguments.as_slice() else { return Ok(None) };
        let Some(operand) = self.known_primitive_instance(record, ORD_INSTANCES) else {
            return Ok(None);
        };

        let mut branches = Vec::new();
        let mut covered = Vec::new();
        let mut fallback = None;
        for alternative in alternatives {
            let [pattern] = alternative.patterns.as_ref() else { return Ok(None) };
            if matches!(self.storage[alternative.expression].kind, ExpressionKind::Guarded { .. }) {
                return Ok(None);
            }
            match &self.storage[*pattern].kind {
                PatternKind::Wildcard => {
                    fallback = Some(alternative.expression);
                    break;
                }
                PatternKind::Variable(parameter)
                    if local_uses(&self.storage, alternative.expression, parameter.id) == 0 =>
                {
                    fallback = Some(alternative.expression);
                    break;
                }
                PatternKind::Constructor { global, arguments } if arguments.is_empty() => {
                    let GlobalId::Term(file_id, term_id) = global.id else { return Ok(None) };
                    let constructor = Some((file_id, term_id));
                    let known_terms = &self.checked_core.known_terms;
                    let comparison = if constructor == known_terms.ordering_lt {
                        Comparison::LessThan
                    } else if constructor == known_terms.ordering_eq {
                        Comparison::Equal
                    } else if constructor == known_terms.ordering_gt {
                        Comparison::GreaterThan
                    } else {
                        return Ok(None);
                    };
                    if !covered.contains(&comparison) {
                        covered.push(comparison);
                    }
                    branches.push((comparison, alternative.expression));
                }
                _ => return Ok(None),
            }
        }
        let fallback = match fallback {
            Some(fallback) => fallback,
            None if covered.len() == 3 => {
                let Some((_, fallback)) = branches.pop() else { return Ok(None) };
                fallback
            }
            None => return Ok(None),
        };

        let mut bindings = Vec::new();
        let mut operands = [left, right];
        let representation = match operand {
            PrimitiveType::Integer => Representation::Unboxed(UnboxedPrimitive::Int),
            PrimitiveType::Number => Representation::Unboxed(UnboxedPrimitive::Number),
            PrimitiveType::Boolean => Representation::Unboxed(UnboxedPrimitive::Boolean),
            PrimitiveType::Char => Representation::Unboxed(UnboxedPrimitive::Char),
            PrimitiveType::String => Representation::Heap,
        };
        for (operand, name) in operands.iter_mut().zip(["compareLeft", "compareRight"]) {
            if !self.expression_is_stable(*operand) {
                *operand = self.let_bound_local(*operand, name, representation, &mut bindings)?;
            }
        }

        let mut expression = fallback;
        for (comparison, branch) in branches.into_iter().rev() {
            let [left, right] = operands
                .map(|operand| self.expression(ExpressionKind::clone(&self.storage[operand].kind)));
            let condition = self.primitive_comparison(operand, comparison, left, right);
            let condition = self.expression(condition);
            expression = self.expression(ExpressionKind::IfThenElse {
                condition,
                then: branch,
                else_: expression,
            });
        }

        if bindings.is_empty() {
            return Ok(Some(expression));
        }
        Ok(Some(self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body: expression,
        })))
    }

    fn array_index_case(
        &mut self,
        function: ExpressionId,
        array: ExpressionId,
        index: Option<ExpressionId>,
        alternatives: &[CaseAlternative],
    ) -> ConversionResult<Option<ExpressionId>> {
        if alternatives.len() != 2 {
            return Ok(None);
        }

        let mut just = None;
        let mut nothing = None;
        for arm in alternatives {
            let [pattern] = arm.patterns.as_ref() else {
                return Ok(None);
            };
            let PatternKind::Constructor { global, arguments } = &self.storage[*pattern].kind
            else {
                return Ok(None);
            };
            let GlobalId::Term(file, term) = global.id else {
                return Ok(None);
            };

            if matches!(self.storage[arm.expression].kind, ExpressionKind::Guarded { .. }) {
                return Ok(None);
            }

            let constructor = self.functional_core.known_terms.get(&(file, term));
            match (constructor, arguments.as_ref()) {
                (Some(KnownTerm::DataMaybeJust), [value]) => {
                    let PatternKind::Variable(parameter) = &self.storage[*value].kind else {
                        return Ok(None);
                    };
                    just = Some((Parameter::clone(parameter), arm.expression));
                }
                (Some(KnownTerm::DataMaybeNothing), []) => nothing = Some(arm.expression),
                _ => {
                    return Ok(None);
                }
            }
        }

        let (Some((parameter, body)), Some(then)) = (just, nothing) else {
            return Ok(None);
        };

        if let ExpressionKind::Global { global } = &self.storage[function].kind {
            self.runtime_references.insert(global.id);
        }

        let mut bindings = Vec::new();
        let array = self.let_bound_local(array, "array", Representation::Heap, &mut bindings)?;
        let zero = self.expression(ExpressionKind::Literal { literal: Literal::Integer(0) });
        let length = self.expression(ExpressionKind::Unary {
            operator: UnaryOperator::ArrayLength,
            value: array,
        });

        let (index, condition) = if let Some(index) = index {
            let repr = Representation::Unboxed(UnboxedPrimitive::Int);
            let index = self.let_bound_local(index, "index", repr, &mut bindings)?;
            let lower = self.primitive_comparison(
                PrimitiveType::Integer,
                Comparison::LessThan,
                index,
                zero,
            );
            let upper = self.primitive_comparison(
                PrimitiveType::Integer,
                Comparison::GreaterThanOrEqual,
                index,
                length,
            );
            let left = self.expression(lower);
            let right = self.expression(upper);
            let condition = self.expression(ExpressionKind::Binary {
                operator: BinaryOperator::BooleanOr,
                left,
                right,
            });
            (index, condition)
        } else {
            let test = self.primitive_comparison(
                PrimitiveType::Integer,
                Comparison::GreaterThanOrEqual,
                zero,
                length,
            );
            (zero, self.expression(test))
        };

        let expression = self.expression(ExpressionKind::Index { value: array, index });
        let binding =
            Binding { parameter, expression, source_order: 0, origin: self.storage[body].origin };
        let else_ = self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: [binding].into(),
            body,
        });
        let body = self.expression(ExpressionKind::IfThenElse { condition, then, else_ });

        Ok(Some(self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body,
        })))
    }

    fn literal_label(&self, expression: ExpressionId) -> Option<SmolStr> {
        let ExpressionKind::Literal { literal: Literal::String(label) } =
            &self.storage[expression].kind
        else {
            return None;
        };
        label.to_utf8().ok().map(SmolStr::from)
    }

    fn literal_record_fields(&self, expression: ExpressionId) -> Option<&Arc<[RecordField]>> {
        let ExpressionKind::Record { fields } = &self.storage[expression].kind else {
            return None;
        };
        let labelled =
            fields.iter().all(|field| matches!(field.field.identity, FieldIdentity::Label(_)));
        labelled.then_some(fields)
    }

    fn literal_record_union(
        &self,
        left: ExpressionId,
        right: ExpressionId,
    ) -> Option<Arc<[RecordField]>> {
        let left = self.literal_record_fields(left)?;
        let right = self.literal_record_fields(right)?;
        let right = right.iter().filter(|field| {
            left.iter().all(|left_field| left_field.field.name != field.field.name)
        });
        Some(left.iter().chain(right).cloned().collect())
    }

    fn array_concatenation(&self, left: ExpressionId, right: ExpressionId) -> ExpressionKind {
        let mut elements = Vec::new();
        for operand in [left, right] {
            match &self.storage[operand].kind {
                ExpressionKind::Array { elements: values } => {
                    elements.extend(values.iter().copied().map(ArrayElement::Value));
                }
                ExpressionKind::ArrayConcatenation { elements: operand_elements } => {
                    elements.extend(operand_elements.iter().copied());
                }
                _ => elements.push(ArrayElement::Spread(operand)),
            }
        }
        let values = elements.iter().map(|element| match element {
            ArrayElement::Value(value) => Some(*value),
            ArrayElement::Spread(_) => None,
        });
        match values.collect::<Option<Vec<_>>>() {
            Some(values) => ExpressionKind::Array { elements: values.into() },
            None => ExpressionKind::ArrayConcatenation { elements: elements.into() },
        }
    }

    fn known_effect_application(
        &mut self,
        function: ExpressionId,
        known: KnownTerm,
        arguments: &[ExpressionId],
    ) -> ConversionResult<Option<EffectExpression>> {
        let thunk_member = matches!(
            known,
            KnownTerm::ControlApplicativePure
                | KnownTerm::ControlBindBind
                | KnownTerm::DataFunctorMap
                | KnownTerm::ControlApplyApply
        );
        if thunk_member
            && let Some((dictionary, operands)) = arguments.split_first()
            && self.known_thunk_instance(*dictionary, Some(self.class_member_parent(function)?))
        {
            match (known, operands) {
                (KnownTerm::ControlApplicativePure, [value]) => {
                    return Ok(Some(EffectExpression::Pure(*value)));
                }
                (KnownTerm::ControlBindBind, [action, continuation]) => {
                    if let Some((parameter, body)) = self.effect_continuation(*continuation)? {
                        return Ok(Some(EffectExpression::Bind {
                            action: *action,
                            parameter,
                            body,
                        }));
                    }
                }
                (KnownTerm::DataFunctorMap, [function, action]) => {
                    let action = *action;
                    let Some(operator) = self.known_term(*function).and_then(unary_operator) else {
                        return Ok(Some(EffectExpression::Map { function: *function, action }));
                    };

                    let parameter =
                        self.fresh_parameter("mapValue".into(), Representation::Uniform)?;
                    let origin = self.storage[*function].origin;
                    let body = self.with_origin(origin, |context| {
                        let local = ExpressionKind::Local { parameter: parameter.clone() };
                        let value = context.expression(local);
                        let value = context.expression(ExpressionKind::Unary { operator, value });
                        let effect = EffectExpression::Pure(value);
                        context.expression(ExpressionKind::Effect { effect })
                    });

                    return Ok(Some(EffectExpression::Bind { action, parameter, body }));
                }
                (KnownTerm::ControlApplyApply, [function_action, argument_action]) => {
                    return Ok(Some(EffectExpression::Apply {
                        function_action: *function_action,
                        argument_action: *argument_action,
                    }));
                }
                _ => (),
            }
        }
        if known == KnownTerm::DataFunctorVoid
            && let [dictionary, action] = *arguments
            && self.known_thunk_instance(dictionary, None)
            && let Some(unit) = self.unit_value()?
        {
            for id in [function, dictionary] {
                if let ExpressionKind::Global { global } = &self.storage[id].kind {
                    self.runtime_references.insert(global.id);
                }
            }

            return self.void_effect(action, unit).map(Some);
        }

        if let Some((action, continuation)) =
            self.known_discard_arguments(known, arguments, |context, dictionary| {
                context.known_thunk_instance(dictionary, None)
            })
            && let Some((parameter, body)) = self.effect_continuation(continuation)?
        {
            return Ok(Some(EffectExpression::Bind { action, parameter, body }));
        }
        if let Some((condition, action)) =
            self.known_conditional_arguments(known, arguments, |context, dictionary| {
                context.known_thunk_instance(dictionary, None)
            })
        {
            return self.unit_statement(EffectStatement::When { condition, action });
        }
        let Some(effect_loop) = known_effect_loop(known, arguments) else {
            return Ok(None);
        };
        self.unit_statement(EffectStatement::Loop(effect_loop))
    }

    fn known_array_traversal(
        &mut self,
        known: KnownTerm,
        arguments: &[ExpressionId],
    ) -> ConversionResult<Option<ExpressionId>> {
        let (array, function) = match (known, arguments) {
            (KnownTerm::DataFoldableForUnderscore, &[_, _, array, function]) => {
                (array, Some(function))
            }
            (KnownTerm::DataFoldableTraverseUnderscore, &[_, _, function, array]) => {
                (array, Some(function))
            }
            (KnownTerm::DataFoldableSequenceUnderscore, &[_, _, array]) => (array, None),
            _ => return Ok(None),
        };
        let &[applicative, foldable, ..] = arguments else { return Ok(None) };
        if !self.known_thunk_instance(applicative, None)
            || self.known_instance(foldable) != Some(KnownInstance::FoldableArray)
        {
            return Ok(None);
        }
        let mut bindings = Vec::new();
        let function = if let Some(function) = function
            && known == KnownTerm::DataFoldableTraverseUnderscore
            && !self.expression_is_stable(function)
            && !self.expression_is_stable(array)
            && !matches!(self.storage[function].kind, ExpressionKind::Abstraction { .. })
        {
            Some(self.let_bound_local(
                function,
                "traverseFunction",
                Representation::Heap,
                &mut bindings,
            )?)
        } else {
            function
        };
        let statement = EffectStatement::Loop(EffectLoop::Traverse { array, function });
        let Some(effect) = self.unit_statement(statement)? else { return Ok(None) };
        let traversal = self.expression(ExpressionKind::Effect { effect });
        if bindings.is_empty() {
            return Ok(Some(traversal));
        }
        Ok(Some(self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body: traversal,
        })))
    }

    pub fn void_effect(
        &mut self,
        action: ExpressionId,
        unit: ExpressionId,
    ) -> ConversionResult<EffectExpression> {
        let parameter = self.fresh_parameter("ignored".into(), Representation::Uniform)?;
        let effect = EffectExpression::Pure(unit);
        let body = self.expression(ExpressionKind::Effect { effect });
        Ok(EffectExpression::Bind { action, parameter, body })
    }

    pub(super) fn unit_statement(
        &mut self,
        statement: EffectStatement,
    ) -> ConversionResult<Option<EffectExpression>> {
        let Some(unit) = self.unit_value()? else { return Ok(None) };
        Ok(Some(EffectExpression::Statement { statement, unit }))
    }

    pub(super) fn known_discard_arguments(
        &self,
        known: KnownTerm,
        arguments: &[ExpressionId],
        known_bind: impl Fn(&Self, ExpressionId) -> bool,
    ) -> Option<(ExpressionId, ExpressionId)> {
        if let Some([dictionary, action, continuation]) = self.known_instance_member_arguments(
            known,
            arguments,
            KnownTerm::ControlBindDiscard,
            KnownInstance::DiscardUnit,
        ) && known_bind(self, *dictionary)
        {
            return Some((*action, *continuation));
        }
        None
    }

    pub(super) fn known_conditional_arguments(
        &mut self,
        known: KnownTerm,
        arguments: &[ExpressionId],
        known_applicative: impl Fn(&Self, ExpressionId) -> bool,
    ) -> Option<(ExpressionId, ExpressionId)> {
        for (function, negated) in [
            (KnownTerm::ControlApplicativeWhen, false),
            (KnownTerm::ControlApplicativeUnless, true),
        ] {
            if known == function
                && let [dictionary, condition, action] = *arguments
                && known_applicative(self, dictionary)
            {
                let condition = if negated {
                    let operator = UnaryOperator::BooleanNot;
                    self.expression(ExpressionKind::Unary { operator, value: condition })
                } else {
                    condition
                };
                return Some((condition, action));
            }
        }
        None
    }

    fn known_reference_application(
        &mut self,
        known: KnownTerm,
        arguments: &[ExpressionId],
    ) -> ConversionResult<Option<ExpressionId>> {
        let effect = match (known, arguments) {
            (KnownTerm::EffectRefNew | KnownTerm::ControlMonadSTInternalNew, [value]) => {
                EffectExpression::ReferenceNew(*value)
            }
            (KnownTerm::EffectRefRead | KnownTerm::ControlMonadSTInternalRead, [reference]) => {
                EffectExpression::ReferenceRead(*reference)
            }
            (KnownTerm::EffectRefWrite, [value, reference]) => {
                let (reference, value) = (*reference, *value);
                let statement = EffectStatement::ReferenceWrite { reference, value };
                let Some(effect) = self.unit_statement(statement)? else { return Ok(None) };
                effect
            }
            (KnownTerm::ControlMonadSTInternalWrite, [value, reference]) => {
                EffectExpression::ReferenceWrite { reference: *reference, value: *value }
            }
            (
                KnownTerm::EffectRefModify | KnownTerm::ControlMonadSTInternalModify,
                [function, reference],
            ) => {
                let result = ModifyResult::State;
                return self.reference_modification(*function, *reference, result).map(Some);
            }
            (
                KnownTerm::EffectRefModifyPrime | KnownTerm::ControlMonadSTInternalModifyPrime,
                [function, reference],
            ) => {
                let Some(unit) = self.unit_value()? else { return Ok(None) };
                let result = ModifyResult::Record(unit);
                return self.reference_modification(*function, *reference, result).map(Some);
            }
            (
                KnownTerm::EffectRefModifyUnderscore
                | KnownTerm::ControlMonadSTInternalModifyUnderscore,
                [function, reference],
            ) => {
                let Some(unit) = self.unit_value()? else { return Ok(None) };
                let result = ModifyResult::Unit(unit);
                return self.reference_modification(*function, *reference, result).map(Some);
            }
            _ => return Ok(None),
        };
        Ok(Some(self.expression(ExpressionKind::Effect { effect })))
    }

    pub fn reference_modification(
        &mut self,
        function: ExpressionId,
        reference: ExpressionId,
        result: ModifyResult,
    ) -> ConversionResult<ExpressionId> {
        let mut bindings = Vec::new();
        let (parameter, value) = match self.effect_continuation(function)? {
            Some(continuation) => continuation,
            None => {
                let function = self.let_bound_local(
                    function,
                    "modifyFunction",
                    Representation::Heap,
                    &mut bindings,
                )?;
                let parameter = self.fresh_parameter("value".into(), Representation::Uniform)?;
                let value = self.expression(ExpressionKind::Local { parameter: parameter.clone() });
                (parameter, self.application(function, [value])?)
            }
        };
        let reference = if self.expression_is_stable(reference) {
            reference
        } else {
            self.let_bound_local(
                reference,
                "modifyReference",
                Representation::Uniform,
                &mut bindings,
            )?
        };

        let written_reference =
            self.expression(ExpressionKind::clone(&self.storage[reference].kind));
        let body = match result {
            ModifyResult::State => {
                let effect =
                    EffectExpression::ReferenceWrite { reference: written_reference, value };
                self.expression(ExpressionKind::Effect { effect })
            }
            ModifyResult::Unit(unit) => {
                let statement =
                    EffectStatement::ReferenceWrite { reference: written_reference, value };
                let effect = EffectExpression::Statement { statement, unit };
                self.expression(ExpressionKind::Effect { effect })
            }
            ModifyResult::Record(unit) => {
                self.record_modification(written_reference, value, unit)?
            }
        };
        let effect = EffectExpression::ReferenceRead(reference);
        let action = self.expression(ExpressionKind::Effect { effect });
        let effect = EffectExpression::Bind { action, parameter, body };
        let modification = self.expression(ExpressionKind::Effect { effect });

        if bindings.is_empty() {
            return Ok(modification);
        }

        Ok(self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body: modification,
        }))
    }

    fn record_modification(
        &mut self,
        reference: ExpressionId,
        modified: ExpressionId,
        unit: ExpressionId,
    ) -> ConversionResult<ExpressionId> {
        let mut bindings = Vec::new();
        let modified =
            self.let_bound_local(modified, "modified", Representation::Heap, &mut bindings)?;
        let field = self.label_field("state".into());
        let state = self.expression(ExpressionKind::Project { record: modified, field });
        let statement = EffectStatement::ReferenceWrite { reference, value: state };
        let effect = EffectExpression::Statement { statement, unit };
        let action = self.expression(ExpressionKind::Effect { effect });
        let modified = self.expression(ExpressionKind::clone(&self.storage[modified].kind));
        let field = self.label_field("value".into());
        let value = self.expression(ExpressionKind::Project { record: modified, field });
        let effect = EffectExpression::Pure(value);
        let body = self.expression(ExpressionKind::Effect { effect });
        let parameter = self.fresh_parameter("unit".into(), Representation::Uniform)?;
        let effect = EffectExpression::Bind { action, parameter, body };
        let body = self.expression(ExpressionKind::Effect { effect });
        Ok(self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body,
        }))
    }

    pub fn let_bound_local(
        &mut self,
        expression: ExpressionId,
        name: &str,
        representation: Representation,
        bindings: &mut Vec<Binding>,
    ) -> ConversionResult<ExpressionId> {
        let parameter = self.fresh_parameter(name.into(), representation)?;
        let local = self.expression(ExpressionKind::Local { parameter: parameter.clone() });
        let source_order = bindings.len();
        bindings.push(Binding { parameter, expression, source_order, origin: None });
        Ok(local)
    }

    pub fn effect_lambda(&self, continuation: ExpressionId) -> Option<(Parameter, ExpressionId)> {
        if let ExpressionKind::Abstraction { parameters, body, .. } =
            &self.storage[continuation].kind
            && let [pattern] = parameters.as_ref()
        {
            let parameter = match &self.storage[*pattern].kind {
                PatternKind::Variable(parameter) => Some(Parameter::clone(parameter)),
                PatternKind::Named { parameter, pattern }
                    if matches!(self.storage[*pattern].kind, PatternKind::Wildcard) =>
                {
                    Some(Parameter::clone(parameter))
                }
                PatternKind::Named { .. }
                | PatternKind::Wildcard
                | PatternKind::Literal(_)
                | PatternKind::Array(_)
                | PatternKind::Record(_)
                | PatternKind::Constructor { .. } => None,
            };
            if let Some(parameter) = parameter {
                return Some((parameter, *body));
            }
        }

        None
    }

    pub fn effect_continuation(
        &mut self,
        continuation: ExpressionId,
    ) -> ConversionResult<Option<(Parameter, ExpressionId)>> {
        if let Some(lambda) = self.effect_lambda(continuation) {
            return Ok(Some(lambda));
        }

        if !matches!(
            self.storage[continuation].kind,
            ExpressionKind::Global { .. } | ExpressionKind::Local { .. }
        ) {
            let Some((function, arguments, _)) = call(&self.storage, continuation) else {
                return Ok(None);
            };

            let update = matches!(
                (self.known_term(function), arguments.as_ref()),
                (Some(KnownTerm::ForeignObjectSTDelete), [_])
                    | (Some(KnownTerm::ForeignObjectSTPoke), [_, _])
            );
            let literal = |&id: &ExpressionId| {
                matches!(self.storage[id].kind, ExpressionKind::Literal { .. })
            };
            if !update || !arguments.iter().all(literal) {
                return Ok(None);
            }
        }

        let parameter = self.fresh_parameter("bindValue".into(), Representation::Uniform)?;
        let local = ExpressionKind::Local { parameter: Parameter::clone(&parameter) };

        let origin = self.storage[continuation].origin;
        let body = self.with_origin(origin, |context| {
            let value = context.expression(local);
            context.application(continuation, [value])
        })?;

        Ok(Some((parameter, body)))
    }

    fn uncurried_parameters(
        &mut self,
        mut expression: ExpressionId,
        arity: usize,
    ) -> Option<(Vec<PatternId>, ExpressionId)> {
        let mut parameters = Vec::with_capacity(arity);
        while parameters.len() < arity {
            let ExpressionKind::Abstraction { parameters: abstraction, body, implicit } =
                self.storage[expression].kind.clone()
            else {
                return None;
            };

            let remaining = arity - parameters.len();
            let split = abstraction.len().min(remaining);
            parameters.extend_from_slice(&abstraction[..split]);
            expression =
                self.abstraction_with_implicit(abstraction[split..].to_vec(), body, implicit);
        }
        Some((parameters, expression))
    }

    fn application_spine(
        &self,
        mut function: ExpressionId,
        arguments: &[ExpressionId],
    ) -> (ExpressionId, Vec<ExpressionId>) {
        let mut groups = vec![arguments];
        while let ExpressionKind::Application { function: inner, arguments, .. } =
            &self.storage[function].kind
        {
            function = *inner;
            groups.push(arguments);
        }
        let arguments = groups.into_iter().rev().flatten().copied();
        (function, arguments.collect())
    }

    fn application_is_synthetic(&self, expression: ExpressionId) -> bool {
        matches!(
            self.storage[expression].kind,
            ExpressionKind::Application { synthetic: true, .. }
                | ExpressionKind::UncurriedApplication { synthetic: true, .. }
        )
    }

    fn flipped_application(
        &mut self,
        argument: ExpressionId,
        function: ExpressionId,
        synthetic: bool,
        result_type: Option<checking::TypeId>,
    ) -> ConversionResult<ExpressionId> {
        let lambda = matches!(self.storage[function].kind, ExpressionKind::Abstraction { .. });
        if lambda || self.expression_is_stable(argument) || self.expression_is_stable(function) {
            return self.application_with_synthetic(function, [argument], synthetic, result_type);
        }

        let argument_parameter =
            self.fresh_parameter("applyArgument".into(), Representation::Uniform)?;
        let function_parameter =
            self.fresh_parameter("applyFunction".into(), Representation::Heap)?;
        let argument_local =
            self.expression(ExpressionKind::Local { parameter: argument_parameter.clone() });
        let function_local =
            self.expression(ExpressionKind::Local { parameter: function_parameter.clone() });
        let body = self.application_with_synthetic(
            function_local,
            [argument_local],
            synthetic,
            result_type,
        )?;
        let bindings = [
            Binding {
                parameter: argument_parameter,
                expression: argument,
                source_order: 0,
                origin: None,
            },
            Binding {
                parameter: function_parameter,
                expression: function,
                source_order: 1,
                origin: None,
            },
        ];
        Ok(self.expression(ExpressionKind::Let {
            recursive: false,
            bindings: bindings.into(),
            body,
        }))
    }

    fn function_composition(
        &mut self,
        mut outer: ExpressionId,
        mut inner: ExpressionId,
        argument: Option<ExpressionId>,
        flipped: bool,
        synthetic: bool,
    ) -> ConversionResult<ExpressionId> {
        let stabilize_functions = argument.is_none()
            || (flipped && !self.expression_is_stable(outer) && !self.expression_is_stable(inner));
        let mut bindings = Vec::new();
        let functions = if flipped {
            [(&mut inner, "composeInner"), (&mut outer, "composeOuter")]
        } else {
            [(&mut outer, "composeOuter"), (&mut inner, "composeInner")]
        };
        for (function, name) in functions {
            if !stabilize_functions || self.expression_is_stable(*function) {
                continue;
            }

            let literal = |&id: &ExpressionId| {
                matches!(self.storage[id].kind, ExpressionKind::Literal { .. })
            };
            if let Some((head, prefix, _)) = call(&self.storage, *function)
                && let ExpressionKind::Constructor { global } = &self.storage[head].kind
                && let GlobalId::Term(file, term) = global.id
                && prefix.iter().all(literal)
                && prefix.len() + 1 == self.constructor_arity(file, term)?
            {
                continue;
            }

            let parameter = self.fresh_parameter(name.into(), Representation::Heap)?;
            let expression = *function;
            *function = self.expression(ExpressionKind::Local { parameter: parameter.clone() });
            bindings.push(Binding {
                parameter,
                expression,
                source_order: bindings.len(),
                origin: None,
            });
        }

        let (argument, parameter) = if let Some(argument) = argument {
            (argument, None)
        } else {
            let parameter =
                self.fresh_parameter("composeArgument".into(), Representation::Uniform)?;
            let argument = self.expression(ExpressionKind::Local { parameter: parameter.clone() });
            (argument, Some(parameter))
        };
        let body = self.application_with_synthetic(inner, [argument], synthetic, None)?;
        let body = self.application_with_synthetic(outer, [body], synthetic, None)?;
        let body = if let Some(parameter) = parameter {
            self.parameter_abstraction([parameter], body)
        } else {
            body
        };
        if bindings.is_empty() {
            Ok(body)
        } else {
            Ok(self.expression(ExpressionKind::Let {
                recursive: false,
                bindings: bindings.into(),
                body,
            }))
        }
    }

    pub(super) fn expression_is_stable(&self, expression: ExpressionId) -> bool {
        match &self.storage[expression].kind {
            ExpressionKind::Literal { .. }
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Global { .. }
            | ExpressionKind::Local { .. } => true,
            ExpressionKind::Construct { arguments, .. } => arguments.is_empty(),
            _ => false,
        }
    }

    pub(super) fn unit_value(&mut self) -> ConversionResult<Option<ExpressionId>> {
        let Some((file_id, term_id)) = self.functional_core.known_unit_term else {
            return Ok(None);
        };
        let global = self.term_global(file_id, term_id)?;
        Ok(Some(self.expression(ExpressionKind::Global { global })))
    }

    pub(super) fn known_instance_member_arguments<'a>(
        &self,
        known: KnownTerm,
        arguments: &'a [ExpressionId],
        member: KnownTerm,
        instance: KnownInstance,
    ) -> Option<&'a [ExpressionId]> {
        if known != member {
            return None;
        }
        let (record, arguments) = arguments.split_first()?;
        (self.known_instance(*record) == Some(instance)).then_some(arguments)
    }

    fn class_member_parent(&self, expression: ExpressionId) -> QueryResult<(FileId, TypeItemId)> {
        let ExpressionKind::Global { global: Global { id: GlobalId::Term(file_id, term_id), .. } } =
            self.storage[expression].kind
        else {
            unreachable!("invariant violated: known class member is not a term global")
        };
        let indexed = self.indexed_module(file_id)?;
        let IndexedTermItemKind::ClassMember { parent, .. } = indexed.items[term_id].kind else {
            unreachable!("invariant violated: known class member is not a class member")
        };
        Ok((file_id, parent))
    }

    fn known_primitive_instance(
        &self,
        expression: ExpressionId,
        instances: &[(KnownInstance, PrimitiveType)],
    ) -> Option<PrimitiveType> {
        let known = self.known_instance(expression)?;
        instances.iter().find_map(|&(instance, operand)| (instance == known).then_some(operand))
    }

    fn known_thunk_instance(
        &self,
        expression: ExpressionId,
        expected_class: Option<(FileId, TypeItemId)>,
    ) -> bool {
        let ExpressionKind::Global { global } = &self.storage[expression].kind else {
            return false;
        };
        let GlobalId::Instance(InstanceIdentity::Declared(instance_file, instance_id)) = global.id
        else {
            return false;
        };
        let Some(&class) =
            self.functional_core.known_thunk_instances.get(&(instance_file, instance_id))
        else {
            return false;
        };
        expected_class.is_none_or(|expected_class| class == expected_class)
    }
}

fn known_effect_loop(known: KnownTerm, arguments: &[ExpressionId]) -> Option<EffectLoop> {
    match (known, arguments) {
        (KnownTerm::EffectForE | KnownTerm::ControlMonadSTInternalFor, &[start, end, body]) => {
            Some(EffectLoop::Range { start, end, body })
        }
        (KnownTerm::EffectForeachE | KnownTerm::ControlMonadSTInternalForeach, &[array, body]) => {
            Some(EffectLoop::Each { array, body })
        }
        (KnownTerm::EffectWhileE | KnownTerm::ControlMonadSTInternalWhile, &[condition, body]) => {
            Some(EffectLoop::While { condition, body })
        }
        (KnownTerm::EffectUntilE, &[condition]) => Some(EffectLoop::Until { condition }),
        _ => None,
    }
}
