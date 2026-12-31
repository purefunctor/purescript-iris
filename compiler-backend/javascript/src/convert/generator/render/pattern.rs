use functional::optimize::{for_each_expression_child, local_uses};
use functional::tree::{
    ExpressionId as FunctionalExpressionId, ExpressionKind, LocalId, Parameter, PatternId,
    PatternKind,
};
use smol_str::SmolStr;

use crate::convert::generator::render::inline::pattern_parameter;
use crate::convert::generator::render::syntax::{combine_conditions, literal_expression};
use crate::convert::generator::render::{
    FunctionContext, Generator, LocalBinding, PatternBinding, PatternPlan, RenderedExpression,
};
use crate::error::ModuleResult;
use crate::tree::{BinaryOperator, ExpressionId, Tree};
use crate::writer::Writer;

impl Generator<'_> {
    fn can_project_field(&self, body: FunctionalExpressionId, local: LocalId) -> bool {
        let storage = &self.module.storage;
        let mut pending = vec![body];

        while let Some(id) = pending.pop() {
            let kind = &storage[id].kind;
            match kind {
                ExpressionKind::Local { parameter } if parameter.id == local => {
                    return local_uses(storage, body, local) == 1;
                }
                ExpressionKind::Application { function, arguments, .. }
                | ExpressionKind::UncurriedApplication { function, arguments, .. } => {
                    let mut callee = *function;
                    let mut arguments = arguments.as_ref();
                    if matches!(kind, ExpressionKind::Application { .. })
                        && let ExpressionKind::Global { global } = &storage[callee].kind
                        && self.foreign_forwarders.contains_key(&global.id)
                        && let Some((&target, rest)) = arguments.split_first()
                    {
                        callee = target;
                        arguments = rest;
                    }

                    if matches!(
                        storage[callee].kind,
                        ExpressionKind::Application { .. }
                            | ExpressionKind::UncurriedApplication { .. }
                    ) {
                        pending.push(callee);
                    }
                    pending.extend(arguments.iter().copied());
                }
                ExpressionKind::Case { scrutinees, alternatives } => {
                    for &scrutinee in scrutinees.iter() {
                        if !matches!(storage[scrutinee].kind, ExpressionKind::Local { .. }) {
                            pending.push(scrutinee);
                        }
                    }
                    pending.extend(alternatives.iter().map(|arm| arm.expression));
                }
                ExpressionKind::Abstraction { .. }
                | ExpressionKind::UncurriedAbstraction { .. }
                | ExpressionKind::Effect { .. }
                | ExpressionKind::Eff(_)
                | ExpressionKind::StyleX(_)
                | ExpressionKind::Guarded { .. }
                | ExpressionKind::LetPattern { .. }
                | ExpressionKind::Let { recursive: true, .. } => (),
                kind => for_each_expression_child(kind, |child| pending.push(child)),
            }
        }

        false
    }

    pub(super) fn render_pattern_scope<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        mut plan: PatternPlan,
        context: &mut FunctionContext,
        render: impl FnOnce(&mut Tree<'t>, &mut Writer<'t>, &mut FunctionContext) -> ModuleResult<()>,
    ) -> ModuleResult<()> {
        let condition = combine_conditions(tree, std::mem::take(&mut plan.conditions));
        if let Some(condition) = condition {
            writer.if_else(
                tree,
                condition,
                |tree, writer| {
                    self.render_pattern_bindings(tree, writer, plan.bindings);
                    render(tree, writer, context)
                },
                |tree, writer| {
                    self.render_pattern_failure(tree, writer);
                    Ok(())
                },
            )
        } else {
            self.render_pattern_bindings(tree, writer, plan.bindings);
            render(tree, writer, context)
        }
    }

    pub(super) fn render_pattern_bindings<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        bindings: Vec<PatternBinding>,
    ) {
        for binding in bindings {
            match binding {
                PatternBinding::Variable { name, value } => {
                    writer.constant(tree, &name, value, false);
                }
                PatternBinding::Constructor { names, value } => {
                    writer.constant_object_pattern(tree, &names, value);
                }
            }
        }
    }

    pub fn render_pattern_failure<'t>(&self, tree: &mut Tree<'t>, writer: &mut Writer<'t>) {
        self.requires_runtime.set(true);
        let runtime = tree.identifier(&self.runtime_namespace);
        let failure = tree.member(runtime, "patternFailure");
        let error = tree.call(failure, Vec::new());
        writer.throw(tree.expression(error));
    }

    pub(super) fn pattern_plan(
        &self,
        tree: &mut Tree,
        pattern: PatternId,
        value: ExpressionId,
        root_name: Option<&str>,
        body: Option<FunctionalExpressionId>,
        context: &mut FunctionContext,
    ) -> ModuleResult<PatternPlan> {
        let mut plan = PatternPlan { body, ..Default::default() };
        self.extend_pattern_plan(tree, pattern, value, root_name, context, &mut plan)?;
        Ok(plan)
    }

    pub(super) fn extend_pattern_plan(
        &self,
        tree: &mut Tree,
        pattern: PatternId,
        value: ExpressionId,
        root_name: Option<&str>,
        context: &mut FunctionContext,
        plan: &mut PatternPlan,
    ) -> ModuleResult<()> {
        match &self.module.storage[pattern].kind {
            PatternKind::Variable(parameter) => {
                self.bind_pattern_parameter(parameter, value, root_name, context, plan);
            }
            PatternKind::Named { parameter, pattern } => {
                let binding = tree.duplicate(&value);
                self.bind_pattern_parameter(parameter, binding, root_name, context, plan);
                self.extend_pattern_plan(tree, *pattern, value, root_name, context, plan)?;
            }
            PatternKind::Wildcard => {}
            PatternKind::Literal(literal) => {
                let literal = literal_expression(tree, literal, self.module.file_id)?;
                plan.conditions.push(tree.binary(BinaryOperator::StrictEqual, value, literal));
            }
            PatternKind::Array(patterns) => {
                let array = tree.identifier("Array");
                let is_array = tree.member(array, "isArray");
                let argument = tree.duplicate(&value);
                let is_array = tree.call(is_array, vec![argument]);
                plan.conditions.push(is_array);
                let source = tree.duplicate(&value);
                let length = tree.member(source, "length");
                let expected = tree.number(patterns.len().to_string());
                plan.conditions.push(tree.binary(BinaryOperator::StrictEqual, length, expected));
                for (index, pattern) in patterns.iter().enumerate() {
                    let index = tree.number(index.to_string());
                    let source = tree.duplicate(&value);
                    let element = tree.index(source, index);
                    self.extend_pattern_plan(tree, *pattern, element, None, context, plan)?;
                }
            }
            PatternKind::Record(fields) => {
                for field in fields.iter() {
                    let source = tree.duplicate(&value);
                    let field_value = tree.member(source, field.field.name.as_str());
                    self.extend_pattern_plan(
                        tree,
                        field.pattern,
                        field_value,
                        None,
                        context,
                        plan,
                    )?;
                }
            }
            PatternKind::Constructor { global, arguments } => {
                let expected = tree.string(global.item_name.as_str());
                if arguments.is_empty() {
                    let source = tree.duplicate(&value);
                    plan.conditions.push(tree.binary(
                        BinaryOperator::StrictEqual,
                        source,
                        expected,
                    ));
                } else {
                    let source = tree.duplicate(&value);
                    let tag = tree.member(source, "tag");
                    plan.conditions.push(tree.binary(BinaryOperator::StrictEqual, tag, expected));
                }

                let storage = &self.module.storage;
                let binding_position = plan.bindings.len();
                let mut argument_names = Vec::with_capacity(arguments.len());

                for (index, &pattern) in arguments.iter().enumerate() {
                    let field = index + 1;

                    if let Some(body) = plan.body
                        && let PatternKind::Variable(parameter) = &storage[pattern].kind
                        && let Some(object) = tree.expression_identifier(&value)
                        && self.can_project_field(body, parameter.id)
                    {
                        let object = SmolStr::new(object);
                        context
                            .locals
                            .insert(parameter.id, LocalBinding::Projection { object, field });
                        argument_names.push(None);
                        continue;
                    }

                    let source = tree.duplicate(&value);
                    let argument = tree.member(source, format!("_{field}"));
                    let name = pattern_parameter(storage, pattern)
                        .map(|parameter| context.allocate(&parameter.name));
                    self.extend_pattern_plan(
                        tree,
                        pattern,
                        argument,
                        name.as_deref(),
                        context,
                        plan,
                    )?;
                    argument_names.push(name);
                }

                if argument_names.iter().any(Option::is_some) {
                    plan.bindings.insert(
                        binding_position,
                        PatternBinding::Constructor { names: argument_names, value },
                    );
                }
            }
        }
        Ok(())
    }

    fn bind_pattern_parameter(
        &self,
        parameter: &Parameter,
        value: ExpressionId,
        root_name: Option<&str>,
        context: &mut FunctionContext,
        plan: &mut PatternPlan,
    ) {
        if let Some(root_name) = root_name {
            context.bind_direct(parameter, SmolStr::new(root_name));
        } else {
            let name = context.allocate(&parameter.name);
            context.bind_direct(parameter, name.clone());
            plan.bindings.push(PatternBinding::Variable { name, value });
        }
    }

    pub(super) fn allocate_pattern_argument(
        &self,
        pattern: PatternId,
        context: &mut FunctionContext,
    ) -> SmolStr {
        let preferred = pattern_parameter(&self.module.storage, pattern)
            .map(|parameter| parameter.name.as_str())
            .unwrap_or("$argument");
        context.allocate(preferred)
    }

    pub(super) fn materialize_pattern_value<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        source: FunctionalExpressionId,
        value: RenderedExpression,
        context: &mut FunctionContext,
    ) -> ExpressionId {
        let atomic = match &self.module.storage[source].kind {
            ExpressionKind::Literal { .. }
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Global { .. }
            | ExpressionKind::Local { .. } => true,
            ExpressionKind::Construct { arguments, .. } => arguments.is_empty(),
            _ => false,
        };
        if !value.pending_evaluation || atomic {
            return value.value;
        }
        let name = context.allocate("$scrutinee");
        writer.constant(tree, &name, value.value, false);
        tree.identifier(name)
    }
}
