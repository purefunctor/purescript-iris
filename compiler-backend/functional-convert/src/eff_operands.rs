use functional::optimize::local_uses;
use functional::tree::{
    Binding, ExpressionId, ExpressionKind, FieldIdentity, Parameter, Representation,
};

use crate::known::KnownTerm;
use crate::{Context, ConversionResult};

impl<'c, Q> Context<'c, Q>
where
    Q: checking::ExternalQueries,
{
    pub(super) fn known_service_application(
        &mut self,
        known: KnownTerm,
        arguments: &[ExpressionId],
    ) -> ConversionResult<Option<ExpressionId>> {
        if known == KnownTerm::IrisEffectGetService
            && let [dictionary, remaining @ ..] = arguments
        {
            let getter = self.service_getter(*dictionary)?;
            return self.application(getter, remaining.iter().copied()).map(Some);
        }
        Ok(None)
    }

    pub(super) fn service_getter(
        &mut self,
        dictionary: ExpressionId,
    ) -> ConversionResult<ExpressionId> {
        let get_service = FieldIdentity::Member(
            self.functional_core.iris_effect.get_service.0,
            self.functional_core.iris_effect.get_service.1,
        );
        if let ExpressionKind::Record { fields } = &self.builder.storage[dictionary].kind
            && let [field] = fields.as_ref()
            && field.field.identity == get_service
        {
            return Ok(field.expression);
        }
        let field = self.member_field(self.functional_core.iris_effect.get_service)?;
        Ok(self.builder.expression(ExpressionKind::Project { record: dictionary, field }))
    }

    pub(super) fn construction_operands(
        &mut self,
        operands: &[ExpressionId],
        retained: impl Fn(&ExpressionKind) -> bool,
    ) -> ConversionResult<(Vec<ExpressionId>, Vec<Binding>)> {
        let mut operands = operands.to_vec();
        let mut bindings = Vec::new();
        for operand in &mut operands {
            while let ExpressionKind::Let { recursive: false, bindings: nested, body } =
                self.builder.storage[*operand].kind.clone()
            {
                for mut binding in nested.iter().cloned() {
                    binding.source_order = bindings.len();
                    bindings.push(binding);
                }
                *operand = body;
            }
            let kind = &self.builder.storage[*operand].kind;
            if self.expression_is_stable(*operand)
                || matches!(kind, ExpressionKind::Abstraction { .. })
                || retained(kind)
            {
                continue;
            }
            let parameter =
                self.builder.fresh_parameter("effArgument".into(), Representation::Uniform)?;
            let origin = self.builder.storage[*operand].origin;
            bindings.push(Binding {
                parameter: parameter.clone(),
                expression: *operand,
                source_order: bindings.len(),
                origin,
            });
            *operand = self.with_origin(origin, |context| {
                context.builder.expression(ExpressionKind::Local { parameter })
            });
        }
        Ok((operands, bindings))
    }

    pub(super) fn bound_continuation(
        &mut self,
        continuation: ExpressionId,
    ) -> ConversionResult<(Parameter, ExpressionId)> {
        if let Some(continuation) = self.effect_continuation(continuation)? {
            return Ok(continuation);
        }
        let parameter =
            self.builder.fresh_parameter("bindValue".into(), Representation::Uniform)?;
        let value = self.builder.expression(ExpressionKind::Local { parameter: parameter.clone() });
        let body = self.application(continuation, [value])?;
        Ok((parameter, body))
    }

    pub(super) fn apply_eff_operand(
        &mut self,
        function: ExpressionId,
        argument: ExpressionId,
    ) -> ConversionResult<ExpressionId> {
        if let ExpressionKind::Let { recursive: false, bindings, body } =
            self.builder.storage[function].kind.clone()
        {
            let body = self.apply_eff_operand(body, argument)?;
            return Ok(self.eff_bindings(bindings.to_vec(), body));
        }
        if matches!(self.builder.storage[function].kind, ExpressionKind::Abstraction { .. })
            && let Some((parameter, body)) = self.effect_continuation(function)?
        {
            if self.expression_is_stable(argument)
                && local_uses(&self.builder.storage, body, parameter.id) == 0
            {
                return Ok(body);
            }
            let binding =
                Binding { parameter, expression: argument, source_order: 0, origin: None };
            return Ok(self.eff_bindings(vec![binding], body));
        }
        self.application(function, [argument])
    }

    pub(super) fn eff_bindings(
        &mut self,
        bindings: Vec<Binding>,
        body: ExpressionId,
    ) -> ExpressionId {
        if bindings.is_empty() {
            body
        } else {
            self.builder.expression(ExpressionKind::Let {
                recursive: false,
                bindings: bindings.into(),
                body,
            })
        }
    }
}
