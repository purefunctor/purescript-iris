//! Simplification of functional trees before backend-specific code generation.

use std::borrow::Cow;
use std::convert::Infallible;
use std::iter;
use std::sync::Arc;

use rustc_hash::FxHashSet;
use smol_str::{SmolStr, format_smolstr};

use crate::tree::{
    Binding, EffExpression, EffectExpression, EffectLoop, EffectStatement, Expression,
    ExpressionId, ExpressionKind, GlobalId, Guard, Literal, LocalId, PatternKind, RecordUpdate,
    Storage, UnaryOperator,
};

pub fn inline_simple_bindings(
    storage: &mut Storage,
    roots: impl IntoIterator<Item = ExpressionId>,
    recursive_globals: &FxHashSet<GlobalId>,
) {
    enum Pending {
        Enter {
            expression: ExpressionId,
            effect_position: EffectPosition,
            callee: bool,
        },
        Fold {
            expression: ExpressionId,
            effect_position: EffectPosition,
        },
        Inline {
            expression: ExpressionId,
            bindings: Arc<[Binding]>,
            body: ExpressionId,
            effect_position: EffectPosition,
        },
    }

    let mut recursion = Recursion { globals: recursive_globals, lazy_locals: FxHashSet::default() };
    let mut visited = ExpressionVisitation::default();
    let mut pending = Vec::new();
    for expression in roots {
        visited.reset();
        let effect_position = EffectPosition::Constructed;
        pending.push(Pending::Enter { expression, effect_position, callee: false });
        while let Some(work) = pending.pop() {
            match work {
                Pending::Enter { expression, effect_position, callee } => {
                    if !visited.insert(storage, expression) {
                        continue;
                    }
                    let kind = &storage[expression].kind;
                    if let ExpressionKind::Let { recursive: true, bindings, .. } = kind
                        && !bindings
                            .iter()
                            .all(|binding| is_abstraction(storage, binding.expression))
                    {
                        let parameters = bindings.iter().map(|binding| binding.parameter.id);
                        recursion.lazy_locals.extend(parameters);
                    }

                    if let ExpressionKind::Let { recursive: false, bindings, body } = kind {
                        // Inlining uses the entry-time bindings even if descendants mutate storage.
                        let bindings = Arc::clone(bindings);
                        let body = *body;
                        pending.push(Pending::Inline {
                            expression,
                            bindings,
                            body,
                            effect_position,
                        });
                    } else if !callee || !matches!(kind, ExpressionKind::Project { .. }) {
                        pending.push(Pending::Fold { expression, effect_position });
                    }

                    let function = call_target(kind);
                    let children_start = pending.len();
                    for_each_evaluated_child(kind, effect_position, |child, evaluation| {
                        let effect_position = evaluation.effect_position;
                        let callee = function == Some(child);
                        pending.push(Pending::Enter { expression: child, effect_position, callee });
                    });
                    pending[children_start..].reverse();
                }
                Pending::Fold { expression, effect_position } => {
                    let folded = match storage[expression].kind {
                        ExpressionKind::Unary { .. } => fold_negation(storage, expression),
                        ExpressionKind::Project { .. } => {
                            fold_projection(storage, expression, &recursion)
                        }
                        _ => false,
                    };
                    if !folded && is_implicit_redex(storage, expression) {
                        reduce_implicit_application(
                            storage,
                            expression,
                            effect_position,
                            &recursion,
                        );
                    }
                }
                Pending::Inline { expression, bindings, body, effect_position } => {
                    if !fold_negation(storage, expression) {
                        let scope = LetScope { bindings: &bindings, body, effect_position };
                        inline_bindings(storage, expression, scope, &recursion);
                    }
                }
            }
        }
    }
}

#[derive(Default)]
pub struct ExpressionVisitation {
    marks: Vec<u8>,
    generation: u8,
}

impl ExpressionVisitation {
    pub fn reset(&mut self) {
        if self.generation == u8::MAX {
            self.marks.fill(0);
            self.generation = 0;
        }
        self.generation += 1;
    }

    pub fn insert(&mut self, storage: &Storage, expression: ExpressionId) -> bool {
        let index = expression.into_raw().into_u32() as usize;
        if index >= self.marks.len() {
            self.marks.resize(storage.expression_count(), 0);
        }
        std::mem::replace(&mut self.marks[index], self.generation) != self.generation
    }

    pub fn contains(&self, expression: &ExpressionId) -> bool {
        let index = expression.into_raw().into_u32() as usize;
        self.marks.get(index) == Some(&self.generation)
    }

    pub fn iter(&self) -> impl Iterator<Item = ExpressionId> {
        self.marks
            .iter()
            .enumerate()
            .filter(|&(_, &mark)| mark == self.generation)
            .map(|(index, _)| ExpressionId::from_raw((index as u32).into()))
    }
}

pub fn reachable_expressions(
    storage: &Storage,
    roots: impl IntoIterator<Item = ExpressionId>,
) -> ExpressionVisitation {
    let mut reachability = ExpressionReachability::default();
    reachability.visit(storage, roots, |_| {});
    reachability.visited
}

#[derive(Default)]
pub struct ExpressionReachability {
    visited: ExpressionVisitation,
    pending: Vec<ExpressionId>,
}

impl ExpressionReachability {
    pub fn visit(
        &mut self,
        storage: &Storage,
        roots: impl IntoIterator<Item = ExpressionId>,
        mut visit: impl FnMut(&ExpressionKind),
    ) {
        self.visited.reset();
        self.pending.extend(roots);
        while let Some(expression) = self.pending.pop() {
            if !self.visited.insert(storage, expression) {
                continue;
            }
            let kind = &storage[expression].kind;
            visit(kind);
            for_each_expression_child(kind, |child| self.pending.push(child));
        }
    }
}

struct Recursion<'a> {
    globals: &'a FxHashSet<GlobalId>,
    lazy_locals: FxHashSet<LocalId>,
}

#[derive(Clone, Copy)]
struct LetScope<'a> {
    bindings: &'a [Binding],
    body: ExpressionId,
    effect_position: EffectPosition,
}

fn inline_bindings(
    storage: &mut Storage,
    expression: ExpressionId,
    scope: LetScope<'_>,
    recursion: &Recursion<'_>,
) {
    let LetScope { bindings, body, effect_position } = scope;
    let mut bindings = bindings.to_vec();
    let mut pending = Vec::new();
    while let Some(position) = bindings.iter().position(|binding| {
        let scope = LetScope { bindings: &bindings, body, effect_position };
        should_inline_binding(storage, scope, binding, recursion, &mut pending)
    }) {
        let binding = bindings.remove(position);

        let mut projections = Vec::new();
        if matches!(storage[binding.expression].kind, ExpressionKind::Record { .. }) {
            for remaining in &bindings {
                local_projections(
                    storage,
                    remaining.expression,
                    binding.parameter.id,
                    &mut projections,
                );
            }
            local_projections(storage, body, binding.parameter.id, &mut projections);
        }

        let mut applications = Vec::new();
        if matches!(
            storage[binding.expression].kind,
            ExpressionKind::Abstraction { implicit: true, .. }
        ) {
            for remaining in &bindings {
                local_applications(
                    storage,
                    remaining.expression,
                    binding.parameter.id,
                    &mut applications,
                );
            }
            local_applications(storage, body, binding.parameter.id, &mut applications);
        }

        for remaining in &bindings {
            substitute_local(storage, remaining.expression, &binding);
        }
        substitute_local(storage, body, &binding);

        for expression in projections.into_iter().rev() {
            fold_projection(storage, expression, recursion);
        }

        for expression in applications.into_iter().rev() {
            let effect_position = EffectPosition::Constructed;
            reduce_implicit_application(storage, expression, effect_position, recursion);
        }
    }

    if bindings.is_empty() {
        storage.replace_expression(expression, body);
    } else {
        let replacement = ExpressionKind::Let { recursive: false, bindings: bindings.into(), body };
        storage.replace_expression_kind(expression, replacement);
    }
    fold_negation(storage, expression);
}

fn reduce_implicit_application(
    storage: &mut Storage,
    expression: ExpressionId,
    effect_position: EffectPosition,
    recursion: &Recursion<'_>,
) {
    let mut reductions = Vec::new();
    let mut application = expression;
    while is_implicit_redex(storage, application) {
        let ExpressionKind::Application { function, arguments, synthetic } =
            storage[application].kind.clone()
        else {
            unreachable!("invariant violated: implicit redex is not an application")
        };
        let origin = storage[application].origin;

        if let ExpressionKind::Let { recursive: false, bindings, body } =
            storage[function].kind.clone()
            && matches!(storage[body].kind, ExpressionKind::Abstraction { implicit: true, .. })
        {
            let kind = ExpressionKind::Application { function: body, arguments, synthetic };
            let floated = storage.allocate_expression(Expression { kind, origin });
            let kind = ExpressionKind::Let { recursive: false, bindings, body: floated };
            storage.replace_expression_kind(application, kind);
            application = floated;
            continue;
        }

        let ExpressionKind::Abstraction { parameters, mut body, implicit: true } =
            storage[function].kind.clone()
        else {
            break;
        };
        let bound = parameters.len().min(arguments.len());
        if bound == 0 {
            break;
        }

        let bindings = iter::zip(parameters.iter(), arguments.iter()).enumerate();
        let bindings = bindings.filter_map(|(source_order, (&pattern, &expression))| {
            let PatternKind::Variable(parameter) = &storage[pattern].kind else {
                unreachable!(
                    "invariant violated: implicit abstraction has a non-variable parameter"
                )
            };
            if is_trivial_expression(storage, expression, recursion)
                && local_uses(storage, body, parameter.id) == 0
            {
                return None;
            }

            let parameter = parameter.clone();
            Some(Binding { parameter, expression, source_order, origin: None })
        });
        let bindings: Arc<[_]> = bindings.collect();

        if bound < parameters.len() {
            let parameters = parameters[bound..].into();
            let kind = ExpressionKind::Abstraction { parameters, body, implicit: true };
            body =
                storage.allocate_expression(Expression { kind, origin: storage[function].origin });
        }
        let remaining = (bound < arguments.len()).then(|| {
            let arguments = arguments[bound..].into();
            let kind = ExpressionKind::Application { function: body, arguments, synthetic };
            storage.allocate_expression(Expression { kind, origin })
        });
        body = remaining.unwrap_or(body);

        let kind = ExpressionKind::Let { recursive: false, bindings: Arc::clone(&bindings), body };
        storage.replace_expression_kind(application, kind);
        reductions.push((application, bindings, body));

        let Some(remaining) = remaining else { break };
        application = remaining;
    }

    for (expression, bindings, body) in reductions.into_iter().rev() {
        let scope = LetScope { bindings: &bindings, body, effect_position };
        inline_bindings(storage, expression, scope, recursion);
    }
}

fn is_implicit_redex(storage: &Storage, expression: ExpressionId) -> bool {
    let ExpressionKind::Application { function, .. } = storage[expression].kind else {
        return false;
    };
    let function = match storage[function].kind {
        ExpressionKind::Let { recursive: false, body, .. } => body,
        _ => function,
    };
    matches!(storage[function].kind, ExpressionKind::Abstraction { implicit: true, .. })
}

fn local_applications(
    storage: &Storage,
    expression: ExpressionId,
    parameter: LocalId,
    applications: &mut Vec<ExpressionId>,
) {
    let mut pending = vec![expression];
    while let Some(expression) = pending.pop() {
        let mut head = expression;
        while let ExpressionKind::Application { function, .. } = storage[head].kind {
            head = function;
        }

        if head != expression
            && let ExpressionKind::Local { parameter: local } = &storage[head].kind
            && local.id == parameter
        {
            applications.push(expression);
        }

        for_each_expression_child(&storage[expression].kind, |child| pending.push(child));
    }
}

pub fn call(
    storage: &Storage,
    id: ExpressionId,
) -> Option<(ExpressionId, Cow<'_, [ExpressionId]>, bool)> {
    let ExpressionKind::Application { function, arguments, synthetic } = &storage[id].kind else {
        return None;
    };

    let mut head = *function;
    if !matches!(storage[head].kind, ExpressionKind::Application { .. }) {
        return Some((head, Cow::Borrowed(arguments), *synthetic));
    }

    let mut spine = arguments.iter().rev().copied().collect::<Vec<_>>();
    while let ExpressionKind::Application { function, arguments, .. } = &storage[head].kind {
        if spine.len() + arguments.len() > 8 {
            return None;
        }
        spine.extend(arguments.iter().rev().copied());
        head = *function;
    }

    spine.reverse();
    Some((head, Cow::Owned(spine), *synthetic))
}

pub fn call_target(kind: &ExpressionKind) -> Option<ExpressionId> {
    match kind {
        ExpressionKind::Application { function, .. }
        | ExpressionKind::UncurriedApplication { function, .. }
        | ExpressionKind::Effect {
            effect: EffectExpression::UncurriedApplication { function, .. },
        } => Some(*function),
        _ => None,
    }
}

fn local_projections(
    storage: &Storage,
    expression: ExpressionId,
    parameter: LocalId,
    projections: &mut Vec<ExpressionId>,
) {
    let mut pending = vec![(expression, false)];
    while let Some((expression, callee)) = pending.pop() {
        let mut record = expression;
        while let ExpressionKind::Project { record: projected, .. } = storage[record].kind {
            record = projected;
        }

        if !callee
            && record != expression
            && let ExpressionKind::Local { parameter: local } = &storage[record].kind
            && local.id == parameter
        {
            projections.push(expression);
        }

        let kind = &storage[expression].kind;
        let function = call_target(kind);
        for_each_expression_child(kind, |child| pending.push((child, function == Some(child))));
    }
}

fn fold_projection(
    storage: &mut Storage,
    expression: ExpressionId,
    recursion: &Recursion<'_>,
) -> bool {
    let ExpressionKind::Project { record, field } = &storage[expression].kind else {
        return false;
    };
    let ExpressionKind::Record { fields } = &storage[*record].kind else {
        return false;
    };

    let projected =
        fields.iter().rposition(|record_field| record_field.field.identity == field.identity);
    let Some(projected) = projected else {
        return false;
    };

    let mut discarded = fields.iter().enumerate().filter(|&(index, _)| index != projected);
    let discarded_are_simple = discarded
        .all(|(_, record_field)| is_simple_expression(storage, record_field.expression, recursion));
    if !discarded_are_simple {
        return false;
    }

    let projected = fields[projected].expression;
    storage.replace_expression(expression, projected);
    true
}

fn fold_negation(storage: &mut Storage, expression: ExpressionId) -> bool {
    let (operator, value) = match &storage[expression].kind {
        ExpressionKind::Unary { operator, value } => (*operator, *value),
        _ => return false,
    };
    if operator == UnaryOperator::BooleanNot
        && let ExpressionKind::Unary { operator: UnaryOperator::BooleanNot, value: negated } =
            storage[value].kind
    {
        storage.replace_expression(expression, negated);
        return true;
    }
    let Some(literal) = folded_negation(storage, operator, value) else {
        return false;
    };
    storage.replace_expression_kind(expression, ExpressionKind::Literal { literal });
    true
}

fn folded_negation(
    storage: &Storage,
    operator: UnaryOperator,
    value: ExpressionId,
) -> Option<Literal> {
    match (operator, &storage[value].kind) {
        (
            UnaryOperator::IntegerNegate,
            ExpressionKind::Literal { literal: Literal::Integer(value) },
        ) => {
            let value = match i32::try_from(*value) {
                Ok(value) => value.wrapping_neg(),
                Err(_) => i32::try_from(value.checked_neg()?).ok()?,
            };
            Some(Literal::Integer(i64::from(value)))
        }
        (
            UnaryOperator::NumberNegate,
            ExpressionKind::Literal { literal: Literal::Number(value) },
        ) => Some(Literal::Number(negated_number(value))),
        (
            UnaryOperator::BooleanNot
            | UnaryOperator::IntegerNegate
            | UnaryOperator::IntegerComplement
            | UnaryOperator::NumberNegate
            | UnaryOperator::ArrayLength,
            _,
        ) => None,
    }
}

fn negated_number(value: &str) -> SmolStr {
    match value.strip_prefix('-') {
        Some(value) => SmolStr::new(value),
        None => format_smolstr!("-{value}"),
    }
}

fn should_inline_binding(
    storage: &Storage,
    scope: LetScope<'_>,
    binding: &Binding,
    recursion: &Recursion<'_>,
    pending: &mut Vec<ExpressionId>,
) -> bool {
    let parameter = binding.parameter.id;
    pending.clear();
    pending.extend(scope.bindings.iter().map(|binding| binding.expression));
    pending.push(scope.body);
    if is_trivial_expression(storage, binding.expression, recursion) {
        return count_local_uses(storage, pending, parameter, 1) != 0;
    }
    if count_local_uses(storage, pending, parameter, 2) != 1
        || !is_simple_expression(storage, binding.expression, recursion)
    {
        return false;
    }
    is_abstraction(storage, binding.expression) || !binding_is_captured(storage, scope, parameter)
}

fn is_abstraction(storage: &Storage, expression: ExpressionId) -> bool {
    matches!(
        storage[expression].kind,
        ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. }
    )
}

fn binding_is_captured(storage: &Storage, scope: LetScope<'_>, parameter: LocalId) -> bool {
    let mut expressions = scope.bindings.iter().map(|binding| binding.expression);
    expressions.any(|expression| {
        local_is_captured(storage, expression, EffectPosition::Constructed, parameter)
    }) || local_is_captured(storage, scope.body, scope.effect_position, parameter)
}

pub fn local_is_captured(
    storage: &Storage,
    expression: ExpressionId,
    effect_position: EffectPosition,
    parameter: LocalId,
) -> bool {
    let mut pending = vec![(expression, effect_position, false)];
    while let Some((expression, effect_position, captured)) = pending.pop() {
        let kind = &storage[expression].kind;
        if matches!(kind, ExpressionKind::Local { parameter: local } if local.id == parameter) {
            if captured {
                return true;
            }
            continue;
        }
        for_each_evaluated_child(kind, effect_position, |child, evaluation| {
            pending.push((child, evaluation.effect_position, captured || evaluation.captured));
        });
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EffectPosition {
    Executed,
    Constructed,
}

#[derive(Clone, Copy)]
pub struct ChildEvaluation {
    pub captured: bool,
    pub effect_position: EffectPosition,
}

pub fn for_each_evaluated_child(
    kind: &ExpressionKind,
    effect_position: EffectPosition,
    mut visit: impl FnMut(ExpressionId, ChildEvaluation),
) {
    let value = ChildEvaluation { captured: false, effect_position: EffectPosition::Constructed };
    let continuation = ChildEvaluation { captured: false, effect_position };
    match kind {
        ExpressionKind::Abstraction { body, .. }
        | ExpressionKind::UncurriedAbstraction { body, .. } => {
            visit(
                *body,
                ChildEvaluation { captured: true, effect_position: EffectPosition::Constructed },
            );
        }
        ExpressionKind::Effect { effect } => {
            let captured = effect_position == EffectPosition::Constructed;
            let value = ChildEvaluation { captured, effect_position: EffectPosition::Constructed };
            let action = ChildEvaluation { captured, effect_position };
            let step = ChildEvaluation { captured, effect_position: EffectPosition::Executed };
            match effect {
                EffectExpression::Pure(expression) => visit(*expression, value),
                EffectExpression::Bind { action: bound, body, .. } => {
                    visit(*bound, action);
                    visit(*body, step);
                }
                EffectExpression::Map { function, action: mapped } => {
                    visit(*function, value);
                    visit(*mapped, action);
                }
                EffectExpression::Apply { function_action, argument_action } => {
                    visit(*function_action, action);
                    visit(*argument_action, action);
                }
                EffectExpression::ReferenceNew(expression)
                | EffectExpression::ReferenceRead(expression) => visit(*expression, value),
                EffectExpression::ReferenceWrite { reference, value: written } => {
                    visit(*reference, value);
                    visit(*written, value);
                }
                EffectExpression::UncurriedApplication { function, arguments } => {
                    visit(*function, value);
                    for argument in arguments.iter() {
                        visit(*argument, value);
                    }
                }
                EffectExpression::Statement { statement, unit } => {
                    let repeated = ChildEvaluation { captured: true, effect_position };
                    match statement {
                        EffectStatement::ReferenceWrite { reference, value: written } => {
                            visit(*reference, value);
                            visit(*written, value);
                        }
                        EffectStatement::Loop(EffectLoop::Range { start, end, body }) => {
                            visit(*start, value);
                            visit(*end, value);
                            visit(*body, repeated);
                        }
                        EffectStatement::Loop(EffectLoop::Each { array, body }) => {
                            visit(*array, value);
                            visit(*body, repeated);
                        }
                        EffectStatement::Loop(EffectLoop::Traverse { array, function }) => {
                            visit(*array, value);
                            if let Some(function) = function {
                                visit(*function, value);
                            }
                        }
                        EffectStatement::Loop(EffectLoop::While { condition, body }) => {
                            visit(*condition, repeated);
                            visit(*body, repeated);
                        }
                        EffectStatement::Loop(EffectLoop::Until { condition }) => {
                            visit(*condition, repeated)
                        }
                        EffectStatement::When { condition, action: conditional } => {
                            visit(*condition, value);
                            visit(*conditional, action);
                        }
                    }
                    visit(*unit, value);
                }
            }
        }
        ExpressionKind::Let { bindings, body, .. } => {
            for binding in bindings.iter() {
                visit(binding.expression, value);
            }
            visit(*body, continuation);
        }
        ExpressionKind::LetPattern { value: bound, body, .. } => {
            visit(*bound, value);
            visit(*body, continuation);
        }
        ExpressionKind::IfThenElse { condition, then, else_ } => {
            visit(*condition, value);
            visit(*then, continuation);
            visit(*else_, continuation);
        }
        ExpressionKind::Case { scrutinees, alternatives } => {
            for &scrutinee in scrutinees.iter() {
                visit(scrutinee, value);
            }
            for alternative in alternatives.iter() {
                visit(alternative.expression, continuation);
            }
        }
        ExpressionKind::Guarded { alternatives } => {
            for alternative in alternatives.iter() {
                for guard in alternative.guards.iter() {
                    let (Guard::Boolean(expression) | Guard::Pattern { expression, .. }) = guard;
                    visit(*expression, value);
                }
                visit(alternative.expression, continuation);
            }
        }
        _ => for_each_expression_child(kind, |child| visit(child, value)),
    }
}

pub fn local_uses(storage: &Storage, expression: ExpressionId, parameter: LocalId) -> usize {
    count_local_uses(storage, &mut vec![expression], parameter, usize::MAX)
}

fn count_local_uses(
    storage: &Storage,
    pending: &mut Vec<ExpressionId>,
    parameter: LocalId,
    limit: usize,
) -> usize {
    let mut uses = 0;
    while let Some(expression) = pending.pop() {
        let kind = &storage[expression].kind;
        if matches!(kind, ExpressionKind::Local { parameter: local } if local.id == parameter) {
            uses += 1;
            if uses == limit {
                break;
            }
            continue;
        }
        for_each_expression_child(kind, |child| pending.push(child));
    }
    uses
}

fn substitute_local(storage: &mut Storage, expression: ExpressionId, binding: &Binding) {
    let parameter = binding.parameter.id;
    let mut pending = vec![expression];
    while let Some(expression) = pending.pop() {
        let kind = &storage[expression].kind;
        if matches!(kind, ExpressionKind::Local { parameter: local } if local.id == parameter) {
            if binding.origin.is_some() {
                let replacement = ExpressionKind::clone(&storage[binding.expression].kind);
                storage.replace_expression_kind(expression, replacement);
            } else {
                storage.replace_expression(expression, binding.expression);
            }
            continue;
        }
        let children_start = pending.len();
        for_each_expression_child(kind, |child| pending.push(child));
        pending[children_start..].reverse();
    }
}

fn is_trivial_expression(
    storage: &Storage,
    expression: ExpressionId,
    recursion: &Recursion<'_>,
) -> bool {
    match &storage[expression].kind {
        ExpressionKind::Literal { .. }
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::SynthesizedEvidence { .. }
        | ExpressionKind::TrivialEvidence => true,
        ExpressionKind::Construct { arguments, .. } => arguments.is_empty(),
        ExpressionKind::Local { parameter } => !recursion.lazy_locals.contains(&parameter.id),
        ExpressionKind::Global { global } => !recursion.globals.contains(&global.id),
        _ => false,
    }
}

fn is_simple_expression(
    storage: &Storage,
    expression: ExpressionId,
    recursion: &Recursion<'_>,
) -> bool {
    let mut pending = vec![expression];
    while let Some(expression) = pending.pop() {
        match &storage[expression].kind {
            ExpressionKind::Literal { .. }
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::SynthesizedEvidence { .. }
            | ExpressionKind::TrivialEvidence => {}
            ExpressionKind::Local { parameter } => {
                if recursion.lazy_locals.contains(&parameter.id) {
                    return false;
                }
            }
            ExpressionKind::Global { global } => {
                if recursion.globals.contains(&global.id) {
                    return false;
                }
            }
            ExpressionKind::Array { elements }
            | ExpressionKind::Construct { arguments: elements, .. } => {
                pending.extend(elements.iter().rev().copied())
            }
            ExpressionKind::ArrayConcatenation { elements } => {
                pending.extend(elements.iter().rev().map(|element| element.expression()));
            }
            ExpressionKind::Record { fields } => {
                pending.extend(fields.iter().rev().map(|field| field.expression));
            }
            ExpressionKind::Project { record, .. }
            | ExpressionKind::Unary { value: record, .. } => {
                pending.push(*record);
            }
            ExpressionKind::Binary { left, right, .. }
            | ExpressionKind::Index { value: left, index: right } => {
                pending.push(*right);
                pending.push(*left);
            }
            ExpressionKind::RecordUpdate { .. }
            | ExpressionKind::Application { .. }
            | ExpressionKind::UncurriedApplication { .. }
            | ExpressionKind::StyleX(_)
            | ExpressionKind::IfThenElse { .. }
            | ExpressionKind::Case { .. }
            | ExpressionKind::Guarded { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::LetPattern { .. }
            | ExpressionKind::Effect { .. }
            | ExpressionKind::Eff(_) => return false,
        }
    }
    true
}

pub fn for_each_expression_child(kind: &ExpressionKind, mut visit: impl FnMut(ExpressionId)) {
    let result: Result<(), Infallible> = try_for_each_expression_child(kind, |child| {
        visit(child);
        Ok(())
    });
    let Ok(()) = result;
}

pub fn try_for_each_expression_child<Error>(
    kind: &ExpressionKind,
    mut visit: impl FnMut(ExpressionId) -> Result<(), Error>,
) -> Result<(), Error> {
    match kind {
        ExpressionKind::Literal { .. }
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Global { .. }
        | ExpressionKind::Local { .. }
        | ExpressionKind::SynthesizedEvidence { .. }
        | ExpressionKind::TrivialEvidence => {}
        ExpressionKind::Array { elements }
        | ExpressionKind::Construct { arguments: elements, .. } => {
            for &element in elements.iter() {
                visit(element)?;
            }
        }
        ExpressionKind::ArrayConcatenation { elements } => {
            for element in elements.iter() {
                visit(element.expression())?;
            }
        }
        ExpressionKind::Record { fields } => {
            for field in fields.iter() {
                visit(field.expression)?;
            }
        }
        ExpressionKind::RecordUpdate { record, updates } => {
            visit(*record)?;
            try_for_each_update_child(updates, &mut visit)?;
        }
        ExpressionKind::Project { record, .. } | ExpressionKind::Unary { value: record, .. } => {
            visit(*record)?;
        }
        ExpressionKind::Binary { left, right, .. }
        | ExpressionKind::Index { value: left, index: right } => {
            visit(*left)?;
            visit(*right)?;
        }
        ExpressionKind::Abstraction { body, .. }
        | ExpressionKind::UncurriedAbstraction { body, .. } => visit(*body)?,
        ExpressionKind::Application { function, arguments, .. }
        | ExpressionKind::UncurriedApplication { function, arguments, .. } => {
            visit(*function)?;
            for &argument in arguments.iter() {
                visit(argument)?;
            }
        }
        ExpressionKind::StyleX(stylex) => stylex.try_for_each_child(&mut visit)?,
        ExpressionKind::IfThenElse { condition, then, else_ } => {
            visit(*condition)?;
            visit(*then)?;
            visit(*else_)?;
        }
        ExpressionKind::Case { scrutinees, alternatives } => {
            for &scrutinee in scrutinees.iter() {
                visit(scrutinee)?;
            }
            for alternative in alternatives.iter() {
                visit(alternative.expression)?;
            }
        }
        ExpressionKind::Guarded { alternatives } => {
            for alternative in alternatives.iter() {
                for guard in alternative.guards.iter() {
                    let expression = match guard {
                        Guard::Boolean(expression) | Guard::Pattern { expression, .. } => {
                            *expression
                        }
                    };
                    visit(expression)?;
                }
                visit(alternative.expression)?;
            }
        }
        ExpressionKind::Let { bindings, body, .. } => {
            for binding in bindings.iter() {
                visit(binding.expression)?;
            }
            visit(*body)?;
        }
        ExpressionKind::LetPattern { value, body, .. } => {
            visit(*value)?;
            visit(*body)?;
        }
        ExpressionKind::Effect { effect } => match effect {
            EffectExpression::Pure(value) => visit(*value)?,
            EffectExpression::Bind { action, body, .. } => {
                visit(*action)?;
                visit(*body)?;
            }
            EffectExpression::Map { function, action } => {
                visit(*function)?;
                visit(*action)?;
            }
            EffectExpression::Apply { function_action, argument_action } => {
                visit(*function_action)?;
                visit(*argument_action)?;
            }
            EffectExpression::ReferenceNew(value) | EffectExpression::ReferenceRead(value) => {
                visit(*value)?
            }
            EffectExpression::ReferenceWrite { reference, value } => {
                visit(*reference)?;
                visit(*value)?;
            }
            EffectExpression::UncurriedApplication { function, arguments } => {
                visit(*function)?;
                for argument in arguments.iter() {
                    visit(*argument)?;
                }
            }
            EffectExpression::Statement { statement, unit } => {
                for operand in statement.operands() {
                    visit(operand)?;
                }
                visit(*unit)?;
            }
        },
        ExpressionKind::Eff(eff) => match eff {
            EffExpression::Program { body, .. } => visit(*body)?,
            EffExpression::Step(value)
            | EffExpression::Effect(value)
            | EffExpression::Fail(value) => visit(*value)?,
            EffExpression::Catch { body, handler, .. } => {
                visit(*body)?;
                visit(*handler)?;
            }
        },
    }
    Ok(())
}

fn try_for_each_update_child<Error>(
    updates: &[RecordUpdate],
    visit: &mut impl FnMut(ExpressionId) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut pending = vec![updates.iter()];
    while let Some(updates) = pending.last_mut() {
        let Some(update) = updates.next() else {
            pending.pop();
            continue;
        };
        match update {
            RecordUpdate::Leaf { expression, .. } | RecordUpdate::Write { expression, .. } => {
                visit(*expression)?;
            }
            RecordUpdate::Branch { updates, .. } => pending.push(updates.iter()),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::optimize::*;
    use crate::stylex::{
        StyleXCondition, StyleXConditionalCase, StyleXExpression, StyleXWhenRelation,
    };
    use crate::tree::{Expression, Field, FieldIdentity, Parameter, Representation};

    fn parameter(index: u32, name: &str) -> Parameter {
        Parameter { id: LocalId(index), name: name.into(), representation: Representation::Uniform }
    }

    fn expression(index: u32) -> ExpressionId {
        ExpressionId::from_raw(index.into())
    }

    fn value_binding(expression: ExpressionId) -> Binding {
        let parameter = parameter(0, "value");
        Binding { parameter, expression, source_order: 0, origin: None }
    }

    fn visited_children(kind: &ExpressionKind) -> Vec<ExpressionId> {
        let mut children = Vec::new();
        for_each_expression_child(kind, |child| children.push(child));
        children
    }

    fn nested_arrays(depth: usize) -> (Storage, ExpressionId, ExpressionId) {
        let mut storage = Storage::default();
        let replacement = storage.allocate_expression(Expression {
            kind: ExpressionKind::Literal { literal: Literal::Integer(42) },
            origin: None,
        });
        let local = ExpressionKind::Local { parameter: parameter(0, "value") };
        let mut root = storage.allocate_expression(Expression { kind: local, origin: None });
        for _ in 0..depth {
            root = storage.allocate_expression(Expression {
                kind: ExpressionKind::Array { elements: [root].into() },
                origin: None,
            });
        }
        (storage, root, replacement)
    }

    #[test]
    fn deep_traversals_do_not_use_the_call_stack() {
        let (mut storage, root, replacement) = nested_arrays(100_000);
        inline_simple_bindings(&mut storage, [root], &FxHashSet::default());
        assert_eq!(local_uses(&storage, root, LocalId(0)), 1);
        substitute_local(&mut storage, root, &value_binding(replacement));
        assert_eq!(local_uses(&storage, root, LocalId(0)), 0);

        let parameter = parameter(1, "bound");
        let body = storage.allocate_expression(Expression {
            kind: ExpressionKind::Local { parameter: Parameter::clone(&parameter) },
            origin: None,
        });
        let binding = storage.allocate_expression(Expression {
            kind: ExpressionKind::Let {
                recursive: false,
                bindings: [Binding { parameter, expression: root, source_order: 0, origin: None }]
                    .into(),
                body,
            },
            origin: None,
        });
        inline_simple_bindings(&mut storage, [binding], &FxHashSet::default());
        assert_eq!(storage[binding].kind, storage[root].kind);
        assert_eq!(local_uses(&storage, binding, LocalId(1)), 0);
    }

    #[test]
    fn implicit_application_spines_do_not_use_the_call_stack() {
        let reduction = std::thread::Builder::new().stack_size(256 * 1024).spawn(|| {
            let mut storage = Storage::default();
            let depth = 2_000;
            let parameter = |index| parameter(index, "dictionary");

            let mut function = storage.allocate_expression(Expression {
                kind: ExpressionKind::Local { parameter: parameter(depth - 1) },
                origin: None,
            });
            for index in (0..depth).rev() {
                let pattern = storage.allocate_pattern(crate::tree::Pattern {
                    kind: PatternKind::Variable(parameter(index)),
                    origin: None,
                });
                function = storage.allocate_expression(Expression {
                    kind: ExpressionKind::Abstraction {
                        parameters: [pattern].into(),
                        body: function,
                        implicit: true,
                    },
                    origin: None,
                });
            }

            let arguments = (0..depth).map(|index| {
                let literal = Literal::Integer(i64::from(index));
                storage.allocate_expression(Expression {
                    kind: ExpressionKind::Literal { literal },
                    origin: None,
                })
            });
            let arguments = arguments.collect::<Arc<[_]>>();
            let root = storage.allocate_expression(Expression {
                kind: ExpressionKind::Application { function, arguments, synthetic: true },
                origin: None,
            });

            inline_simple_bindings(&mut storage, [root], &FxHashSet::default());
            storage[root].kind.clone()
        });

        let reduction = reduction.unwrap().join().unwrap();
        let literal = Literal::Integer(1_999);
        assert_eq!(reduction, ExpressionKind::Literal { literal });
    }

    #[test]
    fn simplicity_preserves_abstraction_boundaries_and_recursive_globals() {
        let mut storage = Storage::default();
        let global = GlobalId::Generated(files::FileId::new(0), crate::tree::GeneratedGlobalId(0));
        let body = storage.allocate_expression(Expression {
            kind: ExpressionKind::Global {
                global: crate::tree::Global { id: global, item_name: "recursive".into() },
            },
            origin: None,
        });
        let globals = FxHashSet::default();
        let recursion = Recursion { globals: &globals, lazy_locals: FxHashSet::default() };
        assert!(is_simple_expression(&storage, body, &recursion));

        let globals = FxHashSet::from_iter([global]);
        let recursion = Recursion { globals: &globals, lazy_locals: FxHashSet::default() };
        assert!(!is_simple_expression(&storage, body, &recursion));

        for kind in [
            ExpressionKind::Abstraction { parameters: [].into(), body, implicit: false },
            ExpressionKind::UncurriedAbstraction { parameters: [].into(), body },
        ] {
            let abstraction = storage.allocate_expression(Expression { kind, origin: None });
            assert!(is_simple_expression(&storage, abstraction, &recursion));
        }
    }

    #[test]
    fn local_uses_counts_shared_subtree_occurrences() {
        let (mut storage, shared, _) = nested_arrays(3);
        let root = storage.allocate_expression(Expression {
            kind: ExpressionKind::Array { elements: [shared, shared, shared].into() },
            origin: None,
        });
        assert_eq!(local_uses(&storage, root, LocalId(0)), 3);
        assert_eq!(local_uses(&storage, root, LocalId(1)), 0);
    }

    #[test]
    fn substitution_does_not_descend_into_a_new_replacement() {
        let (mut storage, replacement, _) = nested_arrays(1);
        let target = storage.allocate_expression(Expression {
            kind: ExpressionKind::Local { parameter: parameter(0, "target") },
            origin: None,
        });
        substitute_local(&mut storage, target, &value_binding(replacement));
        assert_eq!(storage[target].kind, storage[replacement].kind);
        assert_eq!(local_uses(&storage, target, LocalId(0)), 1);
    }

    fn shared_negation() -> (Storage, ExpressionId, ExpressionId, ExpressionId, ExpressionId) {
        let (mut storage, local, value) = nested_arrays(0);
        let negation = storage.allocate_expression(Expression {
            kind: ExpressionKind::Unary { operator: UnaryOperator::IntegerNegate, value: local },
            origin: None,
        });
        let binding = storage.allocate_expression(Expression {
            kind: ExpressionKind::Let {
                recursive: false,
                bindings: [value_binding(value)].into(),
                body: negation,
            },
            origin: None,
        });
        (storage, local, value, negation, binding)
    }

    #[test]
    fn optimization_preserves_dfs_order_and_does_not_revisit_mutated_shared_nodes() {
        let (mut storage, local, value, negation, binding) = shared_negation();
        let later_negation = storage.allocate_expression(Expression {
            kind: ExpressionKind::Unary { operator: UnaryOperator::IntegerNegate, value: local },
            origin: None,
        });
        let root = storage.allocate_expression(Expression {
            kind: ExpressionKind::Array { elements: [binding, negation, later_negation].into() },
            origin: None,
        });
        inline_simple_bindings(&mut storage, [root], &FxHashSet::default());
        assert_eq!(storage[local].kind, storage[value].kind);
        assert_eq!(
            storage[binding].kind,
            ExpressionKind::Literal { literal: Literal::Integer(-42) }
        );
        assert_eq!(storage[later_negation].kind, storage[binding].kind);
        assert_eq!(
            storage[negation].kind,
            ExpressionKind::Unary { operator: UnaryOperator::IntegerNegate, value: local }
        );
    }

    #[test]
    fn optimization_revisits_mutated_shared_nodes_for_a_later_root() {
        let (mut storage, _, _, negation, binding) = shared_negation();
        inline_simple_bindings(&mut storage, [binding, negation], &FxHashSet::default());
        assert_eq!(
            storage[negation].kind,
            ExpressionKind::Literal { literal: Literal::Integer(-42) }
        );
    }

    #[test]
    fn reachability_visits_shared_nodes_once_even_with_a_cycle() {
        let (mut storage, _, leaf) = nested_arrays(0);
        let root = storage.allocate_expression(Expression {
            kind: ExpressionKind::TrivialEvidence,
            origin: None,
        });
        let cycle = ExpressionKind::Array { elements: [root, leaf, leaf].into() };
        storage.replace_expression_kind(root, cycle.clone());

        let mut reachability = ExpressionReachability::default();
        let mut reached = Vec::new();
        reachability.visit(&storage, [root], |kind| reached.push(kind.clone()));
        assert_eq!(reached, [cycle, storage[leaf].kind.clone()]);
        inline_simple_bindings(&mut storage, [root], &FxHashSet::default());
    }

    #[test]
    fn reachability_revisits_old_nodes_after_storage_growth_and_generation_wrap() {
        let (mut storage, other, leaf) = nested_arrays(0);
        let mut reachability = ExpressionReachability::default();
        reachability.visit(&storage, [leaf], |_| {});
        for _ in 1..u8::MAX {
            reachability.visit(&storage, [other], |_| {});
        }
        let kind = ExpressionKind::Array { elements: [leaf, leaf].into() };
        let root = storage.allocate_expression(Expression { kind, origin: None });
        let mut reached = Vec::new();
        reachability.visit(&storage, [root], |kind| reached.push(kind.clone()));
        assert_eq!(reached, [storage[root].kind.clone(), storage[leaf].kind.clone()]);
    }

    #[test]
    fn deep_record_updates_do_not_use_the_call_stack() {
        let (mut storage, local, replacement) = nested_arrays(0);
        let field = Field { identity: FieldIdentity::Label("field".into()), name: "field".into() };
        let mut updates: Arc<[RecordUpdate]> =
            Arc::from([RecordUpdate::Leaf { field: Field::clone(&field), expression: local }]);
        let mut retained = Vec::new();
        for _ in 0..100_000 {
            retained.push(Arc::clone(&updates));
            updates = Arc::from([RecordUpdate::Branch { field: Field::clone(&field), updates }]);
        }
        let root = storage.allocate_expression(Expression {
            kind: ExpressionKind::RecordUpdate { record: replacement, updates },
            origin: None,
        });

        assert_eq!(visited_children(&storage[root].kind), vec![replacement, local]);
        inline_simple_bindings(&mut storage, [root], &FxHashSet::default());
        assert_eq!(local_uses(&storage, root, LocalId(0)), 1);
        substitute_local(&mut storage, root, &value_binding(replacement));
        assert_eq!(local_uses(&storage, root, LocalId(0)), 0);

        // Retained levels keep recursive Arc destruction out of this traversal test.
        drop(storage);
        while let Some(updates) = retained.pop() {
            drop(updates);
        }
    }

    #[test]
    fn nested_record_updates_visit_in_order_and_stop_at_first_error() {
        let field = Field { identity: FieldIdentity::Label("field".into()), name: "field".into() };
        let kind = ExpressionKind::RecordUpdate {
            record: expression(0),
            updates: [
                RecordUpdate::Leaf { field: field.clone(), expression: expression(1) },
                RecordUpdate::Branch {
                    field: field.clone(),
                    updates: [
                        RecordUpdate::Leaf { field: field.clone(), expression: expression(2) },
                        RecordUpdate::Leaf { field: field.clone(), expression: expression(3) },
                    ]
                    .into(),
                },
                RecordUpdate::Leaf { field, expression: expression(4) },
            ]
            .into(),
        };
        assert_eq!(visited_children(&kind), (0..5).map(expression).collect::<Vec<_>>());

        let mut visited = Vec::new();
        let result = try_for_each_expression_child(&kind, |child| {
            visited.push(child);
            if child == expression(2) { Err(child) } else { Ok(()) }
        });
        assert_eq!(result, Err(expression(2)));
        assert_eq!(visited, (0..3).map(expression).collect::<Vec<_>>());
    }

    #[test]
    fn stylex_conditional_cases_visit_optional_markers_in_order() {
        let kind = ExpressionKind::StyleX(StyleXExpression::ConditionalValue {
            default: expression(0),
            cases: [
                StyleXConditionalCase {
                    condition: StyleXCondition::When {
                        relation: StyleXWhenRelation::Ancestor,
                        selector: expression(1),
                        marker: None,
                    },
                    value: expression(2),
                    origin: None,
                },
                StyleXConditionalCase {
                    condition: StyleXCondition::When {
                        relation: StyleXWhenRelation::Descendant,
                        selector: expression(3),
                        marker: Some(expression(4)),
                    },
                    value: expression(5),
                    origin: None,
                },
                StyleXConditionalCase {
                    condition: StyleXCondition::Expression(expression(6)),
                    value: expression(7),
                    origin: None,
                },
            ]
            .into(),
        });
        assert_eq!(visited_children(&kind), (0..8).map(expression).collect::<Vec<_>>());

        let mut visited = Vec::new();
        let result = try_for_each_expression_child(&kind, |child| {
            visited.push(child);
            if child == expression(4) { Err(child) } else { Ok(()) }
        });
        assert_eq!(result, Err(expression(4)));
        assert_eq!(visited, (0..5).map(expression).collect::<Vec<_>>());
    }
}
