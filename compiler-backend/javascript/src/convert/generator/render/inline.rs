//! Functional abstraction and parameter classification.

use functional::optimize::call;
use functional::tree::{
    ArrayElement as FunctionalArrayElement, DeclarationKind,
    ExpressionId as FunctionalExpressionId, ExpressionKind, GlobalId, Parameter, PatternId,
    PatternKind, Storage,
};
use smol_str::{SmolStr, format_smolstr};

use crate::convert::generator::render::expression::local_expression;
use crate::convert::generator::render::syntax::{
    binary_expression, curried_call_expression, literal_expression,
    synthesized_evidence_expression, unary_expression,
};
use crate::convert::generator::render::{FunctionContext, Generator, LocalBinding, global_file};
use crate::error::ModuleResult;
use crate::program_text::NameIndex;
use crate::tree::{ArrayElement, ExpressionId, ObjectProperty, Tree};

pub(super) const MAX_INLINE_BINARY_DEPTH: usize = 32;

pub(super) fn is_abstraction(kind: &ExpressionKind) -> bool {
    matches!(kind, ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. })
}

pub fn pattern_can_inline(storage: &Storage, pattern: PatternId) -> bool {
    match &storage[pattern].kind {
        PatternKind::Variable(_) | PatternKind::Wildcard => true,
        PatternKind::Named { pattern, .. } => pattern_can_inline(storage, *pattern),
        PatternKind::Literal(_)
        | PatternKind::Array(_)
        | PatternKind::Record(_)
        | PatternKind::Constructor { .. } => false,
    }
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

pub struct ZipFold {
    pub all: bool,
    pub prefix: [FunctionalExpressionId; 3],
    pub operands: [FunctionalExpressionId; 3],
}

impl Generator<'_> {
    pub fn zip_fold(
        &self,
        function: FunctionalExpressionId,
        arguments: &[FunctionalExpressionId],
    ) -> Option<ZipFold> {
        let &[predicate, array] = arguments else { return None };
        let storage = &self.module.storage;
        let ExpressionKind::UncurriedApplication { function: zip, arguments, .. } =
            &storage[array].kind
        else {
            return None;
        };
        let &[combine, left, right] = arguments.as_ref() else { return None };

        let all = match self.foreign_term(function, "Data.Array")? {
            "allImpl" => true,
            "anyImpl" => false,
            _ => return None,
        };

        if self.foreign_term(*zip, "Data.Array")? != "zipWithImpl" {
            return None;
        }

        let fold =
            ZipFold { all, prefix: [function, predicate, *zip], operands: [combine, left, right] };
        if let ExpressionKind::Abstraction { parameters, body, .. } = &storage[predicate].kind {
            let &[pattern] = parameters.as_ref() else { return None };
            let PatternKind::Variable(argument) = &storage[pattern].kind else { return None };
            let ExpressionKind::Local { parameter } = &storage[*body].kind else { return None };

            return (parameter.id == argument.id).then_some(fold);
        }

        let mut selector = predicate;
        if let ExpressionKind::Global { global } = &storage[predicate].kind
            && matches!(global.id, GlobalId::Generated(..))
        {
            let binding = self.module.declarations.iter().find(|d| d.global.id == global.id)?;
            let DeclarationKind::Value(value) = binding.kind else { return None };
            selector = value;
        }

        let ExpressionKind::Application { function, arguments, .. } = &storage[selector].kind
        else {
            return None;
        };
        let &[dictionary] = arguments.as_ref() else { return None };
        let ExpressionKind::Global { global: member } = &storage[*function].kind else {
            return None;
        };
        let ExpressionKind::Global { global: instance } = &storage[dictionary].kind else {
            return None;
        };

        let GlobalId::Term(file, _) = member.id else { return None };
        let identity = member.item_name == "identity"
            && matches!(instance.id, GlobalId::Instance(_))
            && instance.item_name == "categoryFn"
            && global_file(instance.id) == file
            && self.module_dependencies.get(&file)?.module_name == "Control.Category";

        identity.then_some(fold)
    }

    pub fn indexed_call(&self, expression: FunctionalExpressionId) -> Option<ExpressionKind> {
        let storage = &self.module.storage;
        if let ExpressionKind::UncurriedApplication { function, arguments, .. } =
            &storage[expression].kind
        {
            let &[value, index] = arguments.as_ref() else { return None };
            let name = self.foreign_term(*function, "Data.Array")?;
            return (name == "unsafeIndexImpl").then_some(ExpressionKind::Index { value, index });
        }

        let (function, arguments, _) = call(storage, expression)?;
        let &[value, index] = arguments.as_ref() else { return None };
        let term = self.imported_term(function)?;
        (term == ("Foreign.Object.Unsafe", "unsafeIndex"))
            .then_some(ExpressionKind::Index { value, index })
    }

    pub fn forwarded_call(
        &self,
        expression: FunctionalExpressionId,
        context: &FunctionContext,
    ) -> Option<(FunctionalExpressionId, Vec<FunctionalExpressionId>, usize)> {
        if self.foreign_forwarders.is_empty() {
            return None;
        }

        let storage = &self.module.storage;
        let mut head = expression;
        let mut forwarded = Vec::new();

        while let ExpressionKind::Application { function, arguments, .. } = &storage[head].kind {
            if arguments.is_empty() || forwarded.len() + arguments.len() > 11 {
                return None;
            }

            forwarded.extend(arguments.iter().rev().copied());
            head = *function;
        }

        let ExpressionKind::Global { global } = &storage[head].kind else { return None };
        let missing = self.foreign_forwarders.get(&global.id)?.checked_sub(forwarded.len())?;
        let function = forwarded.pop()?;

        if missing == 0 {
            match &storage[function].kind {
                ExpressionKind::Local { parameter }
                    if matches!(
                        context.locals.get(&parameter.id),
                        Some(LocalBinding::Direct(_))
                    ) => {}
                ExpressionKind::Application { .. }
                | ExpressionKind::UncurriedApplication { .. } => {}
                _ => return None,
            }
        } else {
            if forwarded.is_empty() || missing > 3 || !self.pure_partials.contains(&expression) {
                return None;
            }
            let ExpressionKind::Global { global: target } = &storage[function].kind else {
                return None;
            };
            let foreign = self.module.declarations.iter().any(|declaration| {
                declaration.global.id == target.id
                    && matches!(declaration.kind, DeclarationKind::Foreign { .. })
            });
            if !foreign {
                return None;
            }

            for &argument in &forwarded {
                match &storage[argument].kind {
                    kind if is_abstraction(kind) => (),
                    ExpressionKind::Literal { .. } | ExpressionKind::Constructor { .. } => (),
                    ExpressionKind::Construct { arguments, .. } if arguments.is_empty() => (),
                    ExpressionKind::Global { global }
                        if global_file(global.id) != self.module.file_id => {}
                    _ => return None,
                }
            }
        }

        let file = global_file(global.id);
        if file != self.module.file_id && !self.external_named_imports.contains_key(&global.id) {
            self.rendered_module_namespaces.borrow_mut().insert(file);
        }

        forwarded.reverse();

        Some((function, forwarded, missing))
    }

    pub(super) fn inline_expression(
        &self,
        tree: &mut Tree,
        expression: FunctionalExpressionId,
        context: &mut FunctionContext,
    ) -> ModuleResult<ExpressionId> {
        let _origin = tree.enter_origin(self.module.storage[expression].origin);
        let index = self.indexed_call(expression);
        let kind = index.as_ref().unwrap_or(&self.module.storage[expression].kind);
        let expression = match kind {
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
            ExpressionKind::Application { function, arguments, .. } => {
                if let Some(value) = self.empty_collection(tree, *function, arguments) {
                    return Ok(value);
                }

                if let Some((target, forwarded, missing)) = self.forwarded_call(expression, context)
                {
                    let target = self.inline_expression(tree, target, context)?;
                    let mut captures = Vec::new();
                    let mut callbacks = Vec::new();
                    let mut values = Vec::with_capacity(forwarded.len() + missing);
                    for argument in forwarded {
                        let value = self.inline_expression(tree, argument, context)?;
                        if missing > 0 && is_abstraction(&self.module.storage[argument].kind) {
                            let name = context.allocate("callback");
                            values.push(tree.identifier(&name));
                            captures.push(name);
                            callbacks.push(value);
                        } else {
                            values.push(value);
                        }
                    }
                    let mut parameters = Vec::with_capacity(missing);

                    for _ in 0..missing {
                        let name = context.allocate("arg");
                        values.push(tree.identifier(&name));
                        parameters.push(name);
                    }

                    let mut body = tree.call(target, values);
                    for name in parameters.into_iter().rev() {
                        body = tree.arrow(None, vec![name], body);
                    }
                    if !captures.is_empty() {
                        let closure = tree.arrow(None, captures, body);
                        body = tree.pure_call(closure, callbacks);
                    }

                    return Ok(body);
                }

                let pure = self.pure_partials.contains(&expression);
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
            ExpressionKind::UncurriedApplication { function, arguments, .. } => {
                let function = self.inline_expression(tree, *function, context)?;
                let arguments = arguments
                    .iter()
                    .map(|argument| self.inline_expression(tree, *argument, context))
                    .collect::<ModuleResult<Vec<_>>>()?;
                tree.call_with_purity(function, arguments, self.pure_partials.contains(&expression))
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
                parameters.iter().all(|&pattern| pattern_can_inline(&self.module.storage, pattern))
                    && self.expression_can_inline(*body)
            }
            ExpressionKind::UncurriedApplication { function, arguments, .. }
                if self.zip_fold(*function, arguments).is_some() =>
            {
                false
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
