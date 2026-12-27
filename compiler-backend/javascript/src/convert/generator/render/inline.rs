//! Functional abstraction and parameter classification.

use functional::tree::{
    ArrayElement as FunctionalArrayElement, ExpressionId as FunctionalExpressionId, ExpressionKind,
    Parameter, PatternId, PatternKind, Storage,
};
use smol_str::{SmolStr, format_smolstr};

use crate::error::ModuleResult;
use crate::program_text::NameIndex;
use crate::tree::{ArrayElement, ExpressionId, ObjectProperty, Tree};

use super::expression::local_expression;
use super::syntax::{
    binary_expression, curried_call_expression, literal_expression,
    synthesized_evidence_expression, unary_expression,
};
use super::{FunctionContext, Generator};

pub(super) const MAX_INLINE_BINARY_DEPTH: usize = 32;

pub(super) fn is_abstraction(kind: &ExpressionKind) -> bool {
    matches!(kind, ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. })
}

pub(super) fn pattern_parameter(storage: &Storage, pattern: PatternId) -> Option<&Parameter> {
    match &storage[pattern].kind {
        PatternKind::Variable(parameter) | PatternKind::Named { parameter, .. } => Some(parameter),
        PatternKind::Wildcard
        | PatternKind::Literal(_)
        | PatternKind::Array(_)
        | PatternKind::Record(_)
        | PatternKind::Constructor { .. } => None,
    }
}

impl Generator<'_> {
    pub(super) fn inline_expression(
        &self,
        tree: &mut Tree,
        expression: FunctionalExpressionId,
        context: &mut FunctionContext,
    ) -> ModuleResult<ExpressionId> {
        let _origin = tree.enter_origin(self.module.storage[expression].origin);
        let expression = match &self.module.storage[expression].kind {
            ExpressionKind::Literal { literal } => {
                literal_expression(tree, literal, self.module.file_id)?
            }
            ExpressionKind::Array { elements } => {
                let elements = elements
                    .iter()
                    .map(|element| self.inline_expression(tree, *element, context))
                    .collect::<ModuleResult<Vec<_>>>()?;
                tree.array(elements)
            }
            ExpressionKind::ArrayConcatenation { elements } => {
                let mut values = Vec::with_capacity(elements.len());
                for element in elements.iter() {
                    let value = self.inline_expression(tree, element.expression(), context)?;
                    values.push(match element {
                        FunctionalArrayElement::Value(_) => ArrayElement::Value(value),
                        FunctionalArrayElement::Spread(_) => ArrayElement::Spread(value),
                    });
                }
                tree.spread_array(values)
            }
            ExpressionKind::Record { fields } => {
                let mut properties = Vec::with_capacity(fields.len());
                for field in fields.iter() {
                    let value = self.inline_expression(tree, field.expression, context)?;
                    properties
                        .push(ObjectProperty::Field { name: field.field.name.clone(), value });
                }
                tree.object(properties)
            }
            ExpressionKind::Construct { constructor, arguments } => {
                let global = self.module.storage.constructor_global(*constructor);
                if arguments.is_empty() {
                    tree.string(global.item_name.as_str())
                } else {
                    let tag = tree.string(global.item_name.as_str());
                    let mut properties = Vec::with_capacity(arguments.len() + 1);
                    properties.push(ObjectProperty::Field {
                        name: SmolStr::new_static("tag"),
                        value: tag,
                    });
                    for (index, &argument) in arguments.iter().enumerate() {
                        let value = self.inline_expression(tree, argument, context)?;
                        let name = format_smolstr!("_{}", index + 1);
                        properties.push(ObjectProperty::Field { name, value });
                    }
                    tree.object(properties)
                }
            }
            ExpressionKind::Project { record, field } => {
                let record = self.inline_expression(tree, *record, context)?;
                tree.member(record, field.name.as_str())
            }
            ExpressionKind::Unary { operator, value } => {
                let value = self.inline_expression(tree, *value, context)?;
                unary_expression(tree, *operator, value)
            }
            ExpressionKind::Binary { operator, left, right } => {
                let left = self.inline_expression(tree, *left, context)?;
                let right = self.inline_expression(tree, *right, context)?;
                binary_expression(tree, &self.runtime_namespace, *operator, left, right)
            }
            ExpressionKind::Index { value, index } => {
                let value = self.inline_expression(tree, *value, context)?;
                let index = self.inline_expression(tree, *index, context)?;
                tree.index(value, index)
            }
            ExpressionKind::Constructor { global } => self.global_expression(tree, global)?,
            ExpressionKind::Global { global } => self.global_expression(tree, global)?,
            ExpressionKind::Local { parameter } => {
                local_expression(self, tree, parameter, context)?
            }
            ExpressionKind::Abstraction { parameters, body, .. } => {
                self.inline_abstraction(tree, parameters, *body, false, None, context)?
            }
            ExpressionKind::UncurriedAbstraction { parameters, body } => {
                self.inline_abstraction(tree, parameters, *body, true, None, context)?
            }
            ExpressionKind::Application { function, arguments, synthetic } => {
                let pure = *synthetic || self.pure_partials.contains(&expression);
                let function = self.inline_expression(tree, *function, context)?;
                if pure {
                    tree.clear_call_purity(&function);
                }
                let arguments = arguments
                    .iter()
                    .map(|argument| self.inline_expression(tree, *argument, context))
                    .collect::<ModuleResult<Vec<_>>>()?;
                curried_call_expression(tree, function, arguments, pure)
            }
            ExpressionKind::UncurriedApplication { function, arguments, synthetic } => {
                let function = self.inline_expression(tree, *function, context)?;
                if *synthetic {
                    tree.clear_call_purity(&function);
                }
                let arguments = arguments
                    .iter()
                    .map(|argument| self.inline_expression(tree, *argument, context))
                    .collect::<ModuleResult<Vec<_>>>()?;
                if *synthetic {
                    tree.pure_call(function, arguments)
                } else {
                    tree.call(function, arguments)
                }
            }
            ExpressionKind::StyleX(stylex) => {
                self.inline_stylex_expression(tree, stylex, context)?
            }
            ExpressionKind::SynthesizedEvidence { evidence } => {
                synthesized_evidence_expression(tree, evidence)
            }
            ExpressionKind::TrivialEvidence => tree.object(Vec::new()),
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                let condition = self.inline_expression(tree, *condition, context)?;
                let then = self.inline_expression(tree, *then, context)?;
                let else_ = self.inline_expression(tree, *else_, context)?;
                tree.conditional(condition, then, else_)
            }
            ExpressionKind::RecordUpdate { .. }
            | ExpressionKind::Case { .. }
            | ExpressionKind::Guarded { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::LetPattern { .. }
            | ExpressionKind::Effect { .. }
            | ExpressionKind::Eff(_) => {
                unreachable!("invariant violated: expression cannot be inlined")
            }
        };
        Ok(expression)
    }

    pub(super) fn try_inline_expression(
        &self,
        tree: &mut Tree,
        expression: FunctionalExpressionId,
        context: &mut FunctionContext,
    ) -> ModuleResult<Option<ExpressionId>> {
        if !self.expression_can_inline(expression) {
            return Ok(None);
        }
        Ok(Some(self.inline_expression(tree, expression, context)?))
    }

    pub(super) fn expression_can_inline(&self, expression: FunctionalExpressionId) -> bool {
        match &self.module.storage[expression].kind {
            ExpressionKind::Literal { .. }
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Global { .. }
            | ExpressionKind::Local { .. }
            | ExpressionKind::SynthesizedEvidence { .. }
            | ExpressionKind::TrivialEvidence => true,
            ExpressionKind::Array { elements } => {
                elements.iter().all(|element| self.expression_can_inline(*element))
            }
            ExpressionKind::ArrayConcatenation { elements } => {
                elements.iter().all(|element| self.expression_can_inline(element.expression()))
            }
            ExpressionKind::Record { fields } => {
                fields.iter().all(|field| self.expression_can_inline(field.expression))
            }
            ExpressionKind::Construct { arguments, .. } => {
                arguments.iter().all(|argument| self.expression_can_inline(*argument))
            }
            ExpressionKind::Project { record, .. }
            | ExpressionKind::Unary { value: record, .. } => self.expression_can_inline(*record),
            ExpressionKind::Binary { .. } => {
                self.binary_can_inline(expression, MAX_INLINE_BINARY_DEPTH)
            }
            ExpressionKind::Index { value: left, index: right } => {
                self.expression_can_inline(*left) && self.expression_can_inline(*right)
            }
            ExpressionKind::Abstraction { parameters, body, .. }
            | ExpressionKind::UncurriedAbstraction { parameters, body } => {
                parameters.iter().all(|pattern| self.pattern_can_inline(*pattern))
                    && self.expression_can_inline(*body)
            }
            ExpressionKind::Application { function, arguments, .. }
            | ExpressionKind::UncurriedApplication { function, arguments, .. } => {
                self.expression_can_inline(*function)
                    && arguments.iter().all(|argument| self.expression_can_inline(*argument))
            }
            ExpressionKind::StyleX(stylex) => stylex
                .try_for_each_child(|child| {
                    if self.expression_can_inline(child) { Ok(()) } else { Err(()) }
                })
                .is_ok(),
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                self.expression_can_inline(*condition)
                    && self.expression_can_inline(*then)
                    && self.expression_can_inline(*else_)
            }
            ExpressionKind::RecordUpdate { .. }
            | ExpressionKind::Case { .. }
            | ExpressionKind::Guarded { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::LetPattern { .. }
            | ExpressionKind::Effect { .. }
            | ExpressionKind::Eff(_) => false,
        }
    }

    pub(super) fn binary_can_inline(
        &self,
        expression: FunctionalExpressionId,
        remaining: usize,
    ) -> bool {
        match &self.module.storage[expression].kind {
            ExpressionKind::Binary { left, right, .. } => {
                remaining > 0
                    && self.binary_can_inline(*left, remaining - 1)
                    && self.binary_can_inline(*right, remaining - 1)
            }
            _ => self.expression_can_inline(expression),
        }
    }

    fn pattern_can_inline(&self, pattern: PatternId) -> bool {
        match &self.module.storage[pattern].kind {
            PatternKind::Variable(_) | PatternKind::Wildcard => true,
            PatternKind::Named { pattern, .. } => self.pattern_can_inline(*pattern),
            PatternKind::Literal(_)
            | PatternKind::Array(_)
            | PatternKind::Record(_)
            | PatternKind::Constructor { .. } => false,
        }
    }

    pub(super) fn inline_abstraction(
        &self,
        tree: &mut Tree,
        parameters: &[PatternId],
        body: FunctionalExpressionId,
        uncurried: bool,
        source_name: Option<NameIndex>,
        context: &mut FunctionContext,
    ) -> ModuleResult<ExpressionId> {
        let mut arguments = Vec::with_capacity(parameters.len());
        for pattern in parameters {
            let argument = self.allocate_pattern_argument(*pattern, context);
            self.bind_inline_pattern(*pattern, &argument, context);
            arguments.push(argument);
        }
        let mut body = self.inline_expression(tree, body, context)?;
        if uncurried {
            body = tree.arrow(source_name, arguments, body);
        } else if arguments.is_empty() {
            body = tree.arrow(source_name, Vec::new(), body);
        } else {
            let outermost = arguments.remove(0);
            for (pattern, argument) in parameters[1..].iter().zip(arguments).rev() {
                let _origin = tree.enter_origin(self.module.storage[*pattern].origin);
                body = tree.arrow(source_name, vec![argument], body);
            }
            body = tree.arrow(source_name, vec![outermost], body);
        }
        Ok(body)
    }

    fn bind_inline_pattern(
        &self,
        pattern: PatternId,
        argument: &str,
        context: &mut FunctionContext,
    ) {
        match &self.module.storage[pattern].kind {
            PatternKind::Variable(parameter) => {
                context.bind_direct(parameter, SmolStr::new(argument));
            }
            PatternKind::Named { parameter, pattern } => {
                context.bind_direct(parameter, SmolStr::new(argument));
                self.bind_inline_pattern(*pattern, argument, context);
            }
            PatternKind::Wildcard => {}
            PatternKind::Literal(_)
            | PatternKind::Array(_)
            | PatternKind::Record(_)
            | PatternKind::Constructor { .. } => {
                unreachable!("invariant violated: pattern cannot be inlined")
            }
        }
    }
}
