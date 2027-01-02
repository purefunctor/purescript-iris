use files::FileId;
use functional::tree::{
    Binding, EffectExpression, Expression, ExpressionId, ExpressionKind, Field, FieldIdentity,
    GeneratedGlobalId, Global, GlobalId, LocalId, Origin, Parameter, Pattern, PatternId,
    PatternKind, Representation, Storage,
};
use itertools::Itertools;
use smol_str::SmolStr;

use crate::{ConversionError, ConversionResult, ModuleError, UnsupportedState};

pub struct Builder {
    pub file_id: FileId,
    pub next_local: u32,
    pub next_generated_global: u32,
    pub origin: Option<Origin>,
    pub storage: Storage,
}

impl Builder {
    fn unsupported(&self, state: UnsupportedState) -> ConversionError {
        ModuleError::Unsupported { file_id: self.file_id, state }.into()
    }

    pub fn fresh_parameter(
        &mut self,
        name: SmolStr,
        representation: Representation,
    ) -> ConversionResult<Parameter> {
        let id = LocalId(self.next_local);
        self.next_local = self
            .next_local
            .checked_add(1)
            .ok_or_else(|| self.unsupported(UnsupportedState::LocalIdentityOverflow))?;
        Ok(Parameter { id, name, representation })
    }

    pub fn fresh_generated_global(&mut self, item_name: SmolStr) -> ConversionResult<Global> {
        let id = GeneratedGlobalId(self.next_generated_global);
        self.next_generated_global = self
            .next_generated_global
            .checked_add(1)
            .ok_or_else(|| self.unsupported(UnsupportedState::GeneratedGlobalIdentityOverflow))?;
        Ok(Global { id: GlobalId::Generated(self.file_id, id), item_name })
    }

    pub fn parameter_abstraction(
        &mut self,
        parameters: impl IntoIterator<Item = Parameter>,
        body: ExpressionId,
    ) -> ExpressionId {
        let patterns =
            parameters.into_iter().map(|parameter| self.pattern(PatternKind::Variable(parameter)));
        let patterns = patterns.collect_vec();
        self.abstraction(patterns, body)
    }

    pub fn evidence_abstraction(
        &mut self,
        parameters: impl IntoIterator<Item = Parameter>,
        body: ExpressionId,
    ) -> ExpressionId {
        let patterns =
            parameters.into_iter().map(|parameter| self.pattern(PatternKind::Variable(parameter)));
        let patterns = patterns.collect_vec();
        self.abstraction_with_implicit(patterns, body, true)
    }

    pub fn abstraction(&mut self, parameters: Vec<PatternId>, body: ExpressionId) -> ExpressionId {
        self.abstraction_with_implicit(parameters, body, false)
    }

    pub fn abstraction_with_implicit(
        &mut self,
        parameters: Vec<PatternId>,
        body: ExpressionId,
        implicit: bool,
    ) -> ExpressionId {
        if parameters.is_empty() {
            body
        } else {
            let parameters = parameters.into();
            self.expression(ExpressionKind::Abstraction { parameters, body, implicit })
        }
    }

    pub fn expression(&mut self, kind: ExpressionKind) -> ExpressionId {
        self.storage.allocate_expression(Expression { kind, origin: self.origin })
    }

    pub fn pattern(&mut self, kind: PatternKind) -> PatternId {
        self.storage.allocate_pattern(Pattern { kind, origin: self.origin })
    }

    pub fn label_field(&self, label: SmolStr) -> Field {
        Field { identity: FieldIdentity::Label(SmolStr::clone(&label)), name: label }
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
}
