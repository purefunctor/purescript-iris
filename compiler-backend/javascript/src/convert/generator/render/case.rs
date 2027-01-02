use files::FileId;
use functional::optimize::call;
use functional::tree::BinaryOperator::IntegerSubtract;
use functional::tree::UnaryOperator::ArrayLength;
use functional::tree::{
    CaseAlternative, DeclarationKind, ExpressionId as FunctionalExpressionId, ExpressionKind,
    GlobalId, Guard, GuardedAlternative, Literal, Module, PatternKind, Storage,
};
use smol_str::SmolStr;

use crate::convert::generator::render::syntax::{combine_conditions, integer_coercion_expression};
use crate::convert::generator::render::{
    Destination, FunctionContext, FunctionRenderer, Generator, LocalBinding, PatternPlan,
    global_file,
};
use crate::error::ModuleResult;
use crate::tree::{BinaryOperator, ExpressionId, Tree, UnaryOperator};
use crate::writer::Writer;

pub fn uses_array_lookup(storage: &Storage, kind: &ExpressionKind, file: FileId) -> bool {
    let ExpressionKind::Case { scrutinees, alternatives } = kind else { return false };
    if scrutinees.len() < 2 || alternatives.len() < 3 {
        return false;
    }

    scrutinees.iter().any(|&id| {
        let Some((function, _, _)) = call(storage, id) else { return false };
        let ExpressionKind::Global { global } = &storage[function].kind else { return false };
        global_file(global.id) == file
    })
}

pub(super) struct ArrayLookups {
    index: GlobalId,
    head: Option<GlobalId>,
    last: Option<GlobalId>,
    just: GlobalId,
    nothing: GlobalId,
}

impl ArrayLookups {
    pub(super) fn collect(module: &Module) -> Option<ArrayLookups> {
        let storage = &module.storage;
        let binding = |name: &str| {
            let declaration = module.declarations.iter().find(|d| d.global.item_name == name)?;
            let DeclarationKind::Value(value) = declaration.kind else { return None };
            Some((declaration.global.id, value))
        };

        let (index, value) = binding("index")?;
        let (function, args, _) = call(storage, value)?;
        let &[foreign, just, nothing] = args.as_ref() else { return None };
        let ExpressionKind::Global { global: run } = &storage[function].kind else { return None };
        let ExpressionKind::Global { global: implementation } = &storage[foreign].kind else {
            return None;
        };
        let ExpressionKind::Constructor { global: just } = &storage[just].kind else { return None };
        let ExpressionKind::Construct { constructor, arguments } = &storage[nothing].kind else {
            return None;
        };
        let nothing = storage.constructor_global(*constructor);

        let imported = |id, name: &str| {
            module
                .dependencies
                .iter()
                .any(|d| d.file_id == global_file(id) && d.module_name == name)
        };
        let foreign = module.declarations.iter().any(|d| {
            d.global.id == implementation.id && matches!(d.kind, DeclarationKind::Foreign { .. })
        });

        if run.item_name != "runFn4"
            || !imported(run.id, "Data.Function.Uncurried")
            || implementation.item_name != "indexImpl"
            || !foreign
            || just.item_name != "Just"
            || !imported(just.id, "Data.Maybe")
            || nothing.item_name != "Nothing"
            || !arguments.is_empty()
            || !imported(nothing.id, "Data.Maybe")
        {
            return None;
        }

        let wrapper = |name| {
            let (id, value) = binding(name)?;
            let ExpressionKind::Abstraction { parameters, body, .. } = &storage[value].kind else {
                return None;
            };
            let &[pattern] = parameters.as_ref() else { return None };
            let PatternKind::Variable(xs) = &storage[pattern].kind else { return None };
            let (target, args, _) = call(storage, *body)?;
            let &[array, offset] = args.as_ref() else { return None };
            let ExpressionKind::Global { global } = &storage[target].kind else { return None };
            let is_array = |id: FunctionalExpressionId| matches!(&storage[id].kind, ExpressionKind::Local { parameter } if parameter.id == xs.id);

            if global.id != index || !is_array(array) {
                return None;
            }

            match (name, &storage[offset].kind) {
                ("head", ExpressionKind::Literal { literal: Literal::Integer(0) }) => Some(id),
                ("last", ExpressionKind::Binary { operator: IntegerSubtract, left, right }) => {
                    let ExpressionKind::Unary { operator: ArrayLength, value } =
                        storage[*left].kind
                    else {
                        return None;
                    };
                    let one = ExpressionKind::Literal { literal: Literal::Integer(1) };
                    (is_array(value) && storage[*right].kind == one).then_some(id)
                }
                _ => None,
            }
        };

        Some(ArrayLookups {
            index,
            head: wrapper("head"),
            last: wrapper("last"),
            just: just.id,
            nothing: nothing.id,
        })
    }
}

enum CaseScrutinee {
    Reusable(FunctionalExpressionId),
    Rendered(ExpressionId),
    Lookup { present: SmolStr, payload: SmolStr },
}

struct GuardSequence<'a, 'd> {
    guards: &'a [Guard],
    position: usize,
    expression: FunctionalExpressionId,
    destination: Destination<'d>,
}

pub(super) fn render_case(
    renderer: &mut FunctionRenderer<'_, '_, '_>,
    scrutinees: &[FunctionalExpressionId],
    alternatives: &[CaseAlternative],
    destination: Destination<'_>,
) -> ModuleResult<()> {
    let FunctionRenderer { generator, tree, writer, context } = renderer;
    let mut values = Vec::with_capacity(scrutinees.len());
    for (column, &scrutinee) in scrutinees.iter().enumerate() {
        if generator.functional_expression_is_reusable(scrutinee, context) {
            values.push(CaseScrutinee::Reusable(scrutinee));
            continue;
        }
        if scrutinees.len() > 1
            && let Some(lookup) =
                generator.render_lookup(tree, writer, scrutinee, column, alternatives, context)
        {
            values.push(lookup);
            continue;
        }
        let value = generator.rendered_expression(tree, writer, scrutinee, context)?;
        let value = generator.materialize_pattern_value(tree, writer, scrutinee, value, context);
        values.push(CaseScrutinee::Rendered(value));
    }
    let scrutinees = values;
    match destination {
        Destination::Return
        | Destination::TailEffectThunkReturn
        | Destination::TailEffectReturn
        | Destination::DirectTailEffectReturn
        | Destination::EffectReturn
        | Destination::EffectTailEffectReturn
        | Destination::EffectDirectTailEffectReturn
        | Destination::AssignAndBreak { .. }
        | Destination::EffectAssignAndBreak { .. }
        | Destination::DiscardAndBreak { .. }
        | Destination::EffectDiscardAndBreak { .. }
        | Destination::Continue
        | Destination::EffectContinue => generator.render_case_alternatives(
            tree,
            writer,
            &scrutinees,
            alternatives,
            destination,
            context,
        ),
        Destination::Assign(_)
        | Destination::EffectAssign(_)
        | Destination::Discard
        | Destination::EffectDiscard => {
            let label = context.allocate("$case");
            writer.labeled_block(&label, |writer| {
                generator.render_case_alternatives(
                    tree,
                    writer,
                    &scrutinees,
                    alternatives,
                    destination.and_break(&label),
                    context,
                )
            })
        }
    }
}

impl Generator<'_> {
    fn render_lookup<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        scrutinee: FunctionalExpressionId,
        column: usize,
        alternatives: &[CaseAlternative],
        context: &mut FunctionContext,
    ) -> Option<CaseScrutinee> {
        let lookups = self.array_lookups.as_ref()?;
        let storage = &self.module.storage;
        let (function, arguments, _) = call(storage, scrutinee)?;
        let ExpressionKind::Global { global } = &storage[function].kind else { return None };
        let last = Some(global.id) == lookups.last;
        let local = |id: FunctionalExpressionId| {
            let ExpressionKind::Local { parameter } = &storage[id].kind else { return None };
            let LocalBinding::Direct(name) = context.locals.get(&parameter.id)? else {
                return None;
            };
            Some(name.clone())
        };
        let (array, index) = match *arguments.as_ref() {
            [array] if last || Some(global.id) == lookups.head => (local(array)?, None),
            [array, index] if global.id == lookups.index => (local(array)?, Some(local(index)?)),
            _ => return None,
        };
        let mut tests = 0;
        for arm in alternatives {
            match &storage[*arm.patterns.get(column)?].kind {
                PatternKind::Wildcard => (),
                PatternKind::Constructor { global, arguments }
                    if (global.id == lookups.just && arguments.len() == 1)
                        || (global.id == lookups.nothing && arguments.is_empty()) =>
                {
                    tests += 1
                }
                _ => return None,
            }
        }
        let minimum_tests = if last { 4 } else { 3 };
        if tests < minimum_tests {
            return None;
        }

        let _origin = tree.enter_origin(storage[scrutinee].origin);
        let array = tree.identifier(array);
        let index = if let Some(index) = index {
            tree.identifier(index)
        } else if last {
            let xs = tree.duplicate(&array);
            let length = tree.member(xs, "length");
            let one = tree.number("1");
            let last = tree.binary(BinaryOperator::Subtract, length, one);
            let last = integer_coercion_expression(tree, last);
            self.materialize_value(tree, writer, last, "$last", context)
        } else {
            tree.number("0")
        };
        let xs = tree.duplicate(&array);
        let length = tree.member(xs, "length");
        let i = tree.duplicate(&index);
        let upper = tree.binary(BinaryOperator::GreaterThanOrEqual, i, length);
        let missing = if Some(global.id) == lookups.head {
            upper
        } else {
            let i = tree.duplicate(&index);
            let zero = tree.number("0");
            let lower = tree.binary(BinaryOperator::LessThan, i, zero);
            tree.binary(BinaryOperator::LogicalOr, lower, upper)
        };
        let condition = tree.unary(UnaryOperator::LogicalNot, missing);
        let present = context.allocate("$has");
        writer.constant(tree, &present, condition, false);
        let hit = tree.identifier(&present);
        let element = tree.index(array, index);
        let value = tree.binary(BinaryOperator::LogicalAnd, hit, element);
        let payload = context.allocate("$item");
        writer.constant(tree, &payload, value, false);
        Some(CaseScrutinee::Lookup { present, payload })
    }

    fn render_case_alternatives<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        scrutinees: &[CaseScrutinee],
        alternatives: &[CaseAlternative],
        destination: Destination<'_>,
        context: &mut FunctionContext,
    ) -> ModuleResult<()> {
        for alternative in alternatives {
            let _origin = tree.enter_origin(alternative.origin);
            let body = (!destination.is_effect()).then_some(alternative.expression);
            let mut plan = PatternPlan { body, ..Default::default() };

            for (pattern, scrutinee) in alternative.patterns.iter().zip(scrutinees) {
                let (pattern, value, name) = match scrutinee {
                    CaseScrutinee::Reusable(expression) => {
                        (*pattern, self.inline_expression(tree, *expression, context)?, None)
                    }
                    CaseScrutinee::Rendered(value) => (*pattern, tree.duplicate(value), None),
                    CaseScrutinee::Lookup { present, payload } => {
                        let PatternKind::Constructor { arguments, .. } =
                            &self.module.storage[*pattern].kind
                        else {
                            continue;
                        };
                        let hit = tree.identifier(present);
                        let &[inner] = arguments.as_ref() else {
                            plan.conditions.push(tree.unary(UnaryOperator::LogicalNot, hit));
                            continue;
                        };
                        plan.conditions.push(hit);
                        (inner, tree.identifier(payload), Some(payload.as_str()))
                    }
                };
                self.extend_pattern_plan(tree, pattern, value, name, context, &mut plan)?;
            }
            let condition = combine_conditions(tree, std::mem::take(&mut plan.conditions));
            if let Some(condition) = condition {
                writer.if_block(tree, condition, |tree, writer| {
                    self.render_pattern_bindings(tree, writer, plan.bindings);
                    self.render_case_alternative_expression(
                        tree,
                        writer,
                        alternative.expression,
                        destination,
                        context,
                    )
                })?;
            } else if matches!(
                self.module.storage[alternative.expression].kind,
                ExpressionKind::Guarded { .. }
            ) {
                writer.block(|writer| {
                    self.render_pattern_bindings(tree, writer, plan.bindings);
                    self.render_case_alternative_expression(
                        tree,
                        writer,
                        alternative.expression,
                        destination,
                        context,
                    )
                })?;
            } else {
                self.render_pattern_bindings(tree, writer, plan.bindings);
                self.render_expression(tree, writer, alternative.expression, destination, context)?;
                return Ok(());
            }
        }
        self.render_pattern_failure(tree, writer);
        Ok(())
    }

    fn render_case_alternative_expression<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        expression: FunctionalExpressionId,
        destination: Destination<'_>,
        context: &mut FunctionContext,
    ) -> ModuleResult<()> {
        if let ExpressionKind::Guarded { alternatives } = &self.module.storage[expression].kind {
            self.render_guard_alternatives(tree, writer, alternatives, destination, context)
        } else {
            self.render_expression(tree, writer, expression, destination, context)
        }
    }
}

pub(super) fn render_guarded(
    renderer: &mut FunctionRenderer<'_, '_, '_>,
    alternatives: &[GuardedAlternative],
    destination: Destination<'_>,
) -> ModuleResult<()> {
    let FunctionRenderer { generator, tree, writer, context } = renderer;
    match destination {
        Destination::Return
        | Destination::TailEffectThunkReturn
        | Destination::TailEffectReturn
        | Destination::DirectTailEffectReturn
        | Destination::EffectReturn
        | Destination::EffectTailEffectReturn
        | Destination::EffectDirectTailEffectReturn
        | Destination::AssignAndBreak { .. }
        | Destination::EffectAssignAndBreak { .. }
        | Destination::DiscardAndBreak { .. }
        | Destination::EffectDiscardAndBreak { .. }
        | Destination::Continue
        | Destination::EffectContinue => {
            generator.render_guard_alternatives(
                tree,
                writer,
                alternatives,
                destination,
                context,
            )?;
            generator.render_pattern_failure(tree, writer);
            Ok(())
        }
        Destination::Assign(_)
        | Destination::EffectAssign(_)
        | Destination::Discard
        | Destination::EffectDiscard => {
            let label = context.allocate("$guard");
            writer.labeled_block(&label, |writer| {
                generator.render_guard_alternatives(
                    tree,
                    writer,
                    alternatives,
                    destination.and_break(&label),
                    context,
                )?;
                generator.render_pattern_failure(tree, writer);
                Ok(())
            })
        }
    }
}

impl Generator<'_> {
    fn render_guard_alternatives<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        alternatives: &[GuardedAlternative],
        destination: Destination<'_>,
        context: &mut FunctionContext,
    ) -> ModuleResult<()> {
        for alternative in alternatives {
            self.render_guards(
                tree,
                writer,
                GuardSequence {
                    guards: &alternative.guards,
                    position: 0,
                    expression: alternative.expression,
                    destination,
                },
                context,
            )?;
        }
        Ok(())
    }

    fn render_guards<'t>(
        &self,
        tree: &mut Tree<'t>,
        writer: &mut Writer<'t>,
        sequence: GuardSequence<'_, '_>,
        context: &mut FunctionContext,
    ) -> ModuleResult<()> {
        let GuardSequence { guards, position, expression, destination } = sequence;
        let Some(guard) = guards.get(position) else {
            return self.render_expression(tree, writer, expression, destination, context);
        };
        match guard {
            Guard::Boolean(condition) => {
                let _origin = tree.enter_origin(self.module.storage[*condition].origin);
                let condition = self.expression_value(tree, writer, *condition, context)?;
                writer.if_block(tree, condition, |tree, writer| {
                    self.render_guards(
                        tree,
                        writer,
                        GuardSequence { guards, position: position + 1, expression, destination },
                        context,
                    )
                })
            }
            Guard::Pattern { expression: value, pattern } => {
                let source = *value;
                let value = {
                    let _origin = tree.enter_origin(self.module.storage[source].origin);
                    let value = self.rendered_expression(tree, writer, source, context)?;
                    self.materialize_pattern_value(tree, writer, source, value, context)
                };
                let _origin = tree.enter_origin(self.module.storage[*pattern].origin);
                let mut plan = self.pattern_plan(tree, *pattern, value, None, None, context)?;
                let condition = combine_conditions(tree, std::mem::take(&mut plan.conditions));
                if let Some(condition) = condition {
                    writer.if_block(tree, condition, |tree, writer| {
                        self.render_pattern_bindings(tree, writer, plan.bindings);
                        self.render_guards(
                            tree,
                            writer,
                            GuardSequence {
                                guards,
                                position: position + 1,
                                expression,
                                destination,
                            },
                            context,
                        )
                    })
                } else {
                    self.render_pattern_bindings(tree, writer, plan.bindings);
                    self.render_guards(
                        tree,
                        writer,
                        GuardSequence { guards, position: position + 1, expression, destination },
                        context,
                    )
                }
            }
        }
    }
}
