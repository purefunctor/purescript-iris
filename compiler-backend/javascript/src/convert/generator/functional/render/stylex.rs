//! JavaScript rendering for semantic StyleX expressions.

use functional::optimize::for_each_expression_child;
use functional::stylex::{
    StyleXCallTarget, StyleXCondition, StyleXConditionalCase, StyleXExpression, StyleXWhenRelation,
};
use functional::tree::{
    DeclarationKind, ExpressionKind, Global, GlobalId, InstanceIdentity, Module,
};
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

use crate::error::ModuleResult;
use crate::tree::{BinaryOperator, ExpressionId, ObjectProperty, Tree};
use crate::writer::Writer;

use super::{Destination, FunctionContext, Generator, RenderedExpression};

pub(super) fn collect_stylex_references(module: &Module) -> Vec<Global> {
    let mut expressions = Vec::new();
    let mut bindings = FxHashMap::default();
    for declaration in module.declarations.iter() {
        if let DeclarationKind::Value(expression) = declaration.kind {
            expressions.push((expression, false));
            bindings.insert(declaration.global.id, expression);
        }
    }
    let mut locals = FxHashMap::default();
    for (_, expression) in module.storage.expressions() {
        if let ExpressionKind::Let { bindings, .. } = &expression.kind {
            for binding in bindings.iter() {
                locals.insert(binding.parameter.id, binding.expression);
            }
        }
    }
    let mut visited = FxHashSet::default();
    let mut globals = FxHashSet::default();
    let mut references = Vec::new();
    while let Some((expression, static_context)) = expressions.pop() {
        if !visited.insert((expression, static_context)) {
            continue;
        }
        let kind = &module.storage[expression].kind;
        let static_context = static_context || matches!(kind, ExpressionKind::StyleX(_));
        if static_context
            && let ExpressionKind::Constructor { global } | ExpressionKind::Global { global } = kind
        {
            if let Some(&value) = bindings.get(&global.id) {
                expressions.push((value, true));
            } else if global_file(global.id) != module.file_id && globals.insert(global.id) {
                references.push(Global::clone(global));
            }
        }
        if static_context
            && let ExpressionKind::Local { parameter } = kind
            && let Some(&value) = locals.get(&parameter.id)
        {
            expressions.push((value, true));
        }
        for_each_expression_child(kind, |expression| {
            expressions.push((expression, static_context));
        });
    }
    references
}

/// The declarations rendered into a module's StyleX theme file.
///
/// StyleX evaluates every import of a theme file as a theme value without reading the file, so
/// the same-module values that the definitions read are rendered again in the theme file rather
/// than imported from it. These values are statically evaluable data, so duplicating them does not
/// change their meaning.
pub(super) struct StyleXTheme {
    /// Exported `defineVars`, `defineConsts`, and `defineMarker` values.
    pub(super) definitions: FxHashSet<GlobalId>,
    /// The definitions and the same-module values that they read.
    pub(super) declarations: FxHashSet<GlobalId>,
    /// Other modules' values that the declarations read.
    pub(super) imports: FxHashSet<GlobalId>,
}

pub(super) fn collect_stylex_theme(module: &Module) -> Option<StyleXTheme> {
    let mut values = FxHashMap::default();
    let mut definitions = FxHashSet::default();
    for declaration in module.declarations.iter() {
        let DeclarationKind::Value(expression) = declaration.kind else { continue };
        values.insert(declaration.global.id, expression);
        if declaration.exported
            && let ExpressionKind::StyleX(StyleXExpression::Call {
                target: StyleXCallTarget::Root(call),
                ..
            }) = module.storage[expression].kind
            && call.defines_theme_value()
        {
            definitions.insert(declaration.global.id);
        }
    }
    if definitions.is_empty() {
        return None;
    }
    let mut declarations = FxHashSet::default();
    let mut imports = FxHashSet::default();
    let mut pending = definitions.iter().copied().collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        if !declarations.insert(id) {
            continue;
        }
        let expression = values
            .get(&id)
            .expect("invariant violated: StyleX theme definition reads a non-value declaration");
        super::references::visit_references(
            module,
            *expression,
            true,
            &mut |global, _| {
                if global_file(global) == module.file_id {
                    pending.push(global);
                } else {
                    imports.insert(global);
                }
            },
            &mut |_, _| {},
        );
    }
    Some(StyleXTheme { definitions, declarations, imports })
}

fn global_file(id: GlobalId) -> files::FileId {
    match id {
        GlobalId::Term(file_id, _) | GlobalId::Generated(file_id, _) => file_id,
        GlobalId::Instance(
            InstanceIdentity::Declared(file_id, _) | InstanceIdentity::Derived(file_id, _),
        ) => file_id,
    }
}

impl Generator<'_> {
    pub(super) fn render_stylex_expression<'a, 't>(
        &self,
        tree: &'a mut Tree<'t>,
        writer: &'a mut Writer<'t>,
        stylex: &StyleXExpression,
        context: &'a mut FunctionContext,
    ) -> ModuleResult<RenderedExpression> {
        let value = match stylex {
            StyleXExpression::Call { target, arguments } => {
                let function = self.stylex_function(tree, *target);
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments.iter() {
                    let argument = self.rendered_expression(tree, writer, *argument, context)?;
                    values.push(argument.value);
                }
                tree.call(function, values)
            }
            StyleXExpression::Conditional { condition, style } => {
                let condition = self.rendered_expression(tree, writer, *condition, context)?;
                let style = if let Some(style) =
                    self.try_inline_expression(tree, *style, context)?
                {
                    style
                } else {
                    let name = context.allocate("$stylexConditional");
                    let outer_tail_calls = context.tail_calls.take();
                    let result = writer.constant_arrow(&name, None, &[], |writer| {
                        self.render_expression(tree, writer, *style, Destination::Return, context)
                    });
                    context.tail_calls = outer_tail_calls;
                    result?;
                    let function = tree.identifier(name);
                    tree.call(function, Vec::new())
                };
                tree.binary(BinaryOperator::LogicalAnd, condition.value, style)
            }
            StyleXExpression::ConditionalCase(_) => {
                unreachable!("invariant violated: escaped StyleX conditional case")
            }
            StyleXExpression::ConditionalValue { default, cases } => {
                self.render_stylex_conditional_value(tree, writer, *default, cases, context)?
            }
        };
        Ok(RenderedExpression { value, pending_evaluation: true })
    }

    pub(super) fn inline_stylex_expression(
        &self,
        tree: &mut Tree<'_>,
        stylex: &StyleXExpression,
        context: &mut FunctionContext,
    ) -> ModuleResult<Option<ExpressionId>> {
        let value = match stylex {
            StyleXExpression::Call { target, arguments } => {
                let function = self.stylex_function(tree, *target);
                let Some(arguments) = arguments
                    .iter()
                    .map(|argument| self.inline_expression(tree, *argument, context))
                    .collect::<ModuleResult<Option<Vec<_>>>>()?
                else {
                    return Ok(None);
                };
                tree.call(function, arguments)
            }
            StyleXExpression::Conditional { condition, style } => {
                let Some(condition) = self.inline_expression(tree, *condition, context)? else {
                    return Ok(None);
                };
                let Some(style) = self.inline_expression(tree, *style, context)? else {
                    return Ok(None);
                };
                tree.binary(BinaryOperator::LogicalAnd, condition, style)
            }
            StyleXExpression::ConditionalCase(_) => {
                unreachable!("invariant violated: escaped StyleX conditional case")
            }
            StyleXExpression::ConditionalValue { default, cases } => {
                let Some(default) = self.inline_expression(tree, *default, context)? else {
                    return Ok(None);
                };
                let mut properties = vec![ObjectProperty::Field {
                    name: SmolStr::new_static("default"),
                    value: default,
                }];
                for case in cases.iter() {
                    let Some((key, value)) = self.inline_stylex_case(tree, case, context)? else {
                        return Ok(None);
                    };
                    properties.push(ObjectProperty::Computed { key, value });
                }
                tree.object(properties)
            }
        };
        Ok(Some(value))
    }

    fn stylex_function(&self, tree: &mut Tree<'_>, target: StyleXCallTarget) -> ExpressionId {
        let namespace = self
            .stylex_namespace
            .as_ref()
            .expect("invariant violated: StyleX expression has no module namespace");
        let mut namespace = tree.identifier(namespace);
        if matches!(target, StyleXCallTarget::Types(_)) {
            namespace = tree.member(namespace, "types");
        }
        tree.member(namespace, target.name())
    }

    fn stylex_when_function(
        &self,
        tree: &mut Tree<'_>,
        relation: StyleXWhenRelation,
    ) -> ExpressionId {
        let namespace = self
            .stylex_namespace
            .as_ref()
            .expect("invariant violated: StyleX expression has no module namespace");
        let namespace = tree.identifier(namespace);
        let namespace = tree.member(namespace, "when");
        tree.member(namespace, relation.name())
    }

    fn render_stylex_conditional_value<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        default: functional::tree::ExpressionId,
        cases: &[StyleXConditionalCase],
        context: &mut FunctionContext,
    ) -> ModuleResult<ExpressionId> {
        let default = self.rendered_expression(tree, writer, default, context)?;
        let mut properties = vec![ObjectProperty::Field {
            name: SmolStr::new_static("default"),
            value: default.value,
        }];
        for case in cases {
            let _origin = tree.enter_origin(case.origin);
            let key = match case.condition {
                StyleXCondition::Expression(condition) => {
                    self.rendered_expression(tree, writer, condition, context)?.value
                }
                StyleXCondition::When { relation, selector, marker } => {
                    let function = self.stylex_when_function(tree, relation);
                    let selector = self.rendered_expression(tree, writer, selector, context)?;
                    let mut arguments = vec![selector.value];
                    if let Some(marker) = marker {
                        let marker = self.rendered_expression(tree, writer, marker, context)?;
                        arguments.push(marker.value);
                    }
                    tree.call(function, arguments)
                }
            };
            let value = self.rendered_expression(tree, writer, case.value, context)?;
            properties.push(ObjectProperty::Computed { key, value: value.value });
        }
        Ok(tree.object(properties))
    }

    fn inline_stylex_case(
        &self,
        tree: &mut Tree<'_>,
        case: &StyleXConditionalCase,
        context: &mut FunctionContext,
    ) -> ModuleResult<Option<(ExpressionId, ExpressionId)>> {
        let _origin = tree.enter_origin(case.origin);
        let key = match case.condition {
            StyleXCondition::Expression(condition) => {
                let Some(condition) = self.inline_expression(tree, condition, context)? else {
                    return Ok(None);
                };
                condition
            }
            StyleXCondition::When { relation, selector, marker } => {
                let function = self.stylex_when_function(tree, relation);
                let Some(selector) = self.inline_expression(tree, selector, context)? else {
                    return Ok(None);
                };
                let mut arguments = vec![selector];
                if let Some(marker) = marker {
                    let Some(marker) = self.inline_expression(tree, marker, context)? else {
                        return Ok(None);
                    };
                    arguments.push(marker);
                }
                tree.call(function, arguments)
            }
        };
        let Some(value) = self.inline_expression(tree, case.value, context)? else {
            return Ok(None);
        };
        Ok(Some((key, value)))
    }
}
