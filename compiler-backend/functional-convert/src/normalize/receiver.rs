use building_types::QueryResult;
use files::FileId;
use functional::tree::{
    DeclarationKind, ExpressionId, ExpressionKind, Field, FieldIdentity, GlobalId, Guard, Literal,
    Origin, Parameter, PatternId, PatternKind, Representation, Storage,
};
use la_arena::{Arena, ArenaMap};
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

use crate::Context;
use crate::normalize::{
    Environment, Evaluator, Lambda, LocalBinding, Value, ValueId, file, result, unnamed,
};

#[derive(PartialEq)]
pub enum Receiver {
    Detached,
    Namespace(FileId),
    Record,
}

pub fn is_record_projection(values: &Arena<Value>, value: ValueId) -> bool {
    matches!(
        &values[result(values, value)],
        Value::Project { field: Field { identity: FieldIdentity::Label(_), .. }, .. }
    )
}

fn destructures(storage: &Storage, pattern: PatternId) -> bool {
    matches!(
        unnamed(storage, pattern),
        PatternKind::Constructor { .. } | PatternKind::Record(_) | PatternKind::Array(_)
    )
}

pub struct Immediate {
    pub tests: FxHashSet<ExpressionId>,
    pub lambdas: FxHashSet<ExpressionId>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum InlineStage {
    Ready(usize),
    Statement,
}

impl InlineStage {
    fn folded(self) -> InlineStage {
        match self {
            InlineStage::Ready(depth) => InlineStage::Ready(depth + 1),
            InlineStage::Statement => InlineStage::Statement,
        }
    }

    fn after_test(self, passes: usize) -> InlineStage {
        match self {
            InlineStage::Ready(depth @ 1..) => InlineStage::Ready(depth + passes),
            _ => self,
        }
    }
}

fn inline_stages<Q>(
    context: &Context<'_, Q>,
    tests: &FxHashSet<ExpressionId>,
) -> ArenaMap<ExpressionId, InlineStage>
where
    Q: crate::ExternalQueries,
{
    let storage = &context.storage;
    let mut stages = ArenaMap::default();
    for (id, expression) in storage.expressions() {
        let stage = |id| stages.get(id).copied().unwrap_or(InlineStage::Statement);
        let result = match &expression.kind {
            ExpressionKind::Project { record, .. } if context.folded_projections.contains(&id) => {
                stage(*record).max(InlineStage::Ready(1))
            }
            ExpressionKind::Project { record, .. } => stage(*record),
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let bindings = bindings.iter().map(|binding| stage(binding.expression));
                bindings.fold(stage(*body), InlineStage::max)
            }
            ExpressionKind::Abstraction { .. }
                if let Some(Origin::Expression(source)) = expression.origin
                    && matches!(
                        context.lowered.tree.get_expression_kind(source),
                        Some(lowering::ExpressionKind::Constructor { .. })
                    ) =>
            {
                InlineStage::Ready(0)
            }
            ExpressionKind::Application { function, arguments, synthetic: true } => {
                let global =
                    |&id: &ExpressionId| matches!(storage[id].kind, ExpressionKind::Global { .. });
                let trivial = |&id: &ExpressionId| {
                    matches!(storage[id].kind, ExpressionKind::TrivialEvidence)
                };
                match &storage[*function].kind {
                    ExpressionKind::Global { .. } if arguments.iter().all(global) => {
                        InlineStage::Ready(0)
                    }
                    ExpressionKind::Abstraction { implicit: true, body, parameters }
                        if parameters.len() == arguments.len() && arguments.iter().all(trivial) =>
                    {
                        stage(*body).max(InlineStage::Ready(1))
                    }
                    _ => InlineStage::Statement,
                }
            }
            ExpressionKind::IfThenElse { condition, then, .. } if tests.contains(condition) => {
                let condition = stage(*condition).after_test(2);
                condition.max(stage(*then)).folded()
            }
            ExpressionKind::Guarded { .. }
                if let Some((test, body)) = first_guard(storage, id)
                    && tests.contains(&test) =>
            {
                stage(test).max(stage(body))
            }
            ExpressionKind::Case { scrutinees, alternatives }
                if let Some(arm) = alternatives.first() =>
            {
                let body = stage(arm.expression);
                let selected = match boolean_test(storage, scrutinees, &arm.patterns) {
                    Some(test)
                        if conditional_guard(storage, arm.expression)
                            && tests.contains(&arm.expression) =>
                    {
                        let bound = matches!(storage[test].kind, ExpressionKind::Let { .. });
                        if bound {
                            tests.contains(&test) && body == InlineStage::Ready(0)
                        } else {
                            tests.contains(&id)
                        }
                    }
                    Some(test) => unconditional(context, test) || tests.contains(&test),
                    None => {
                        simple_patterns(storage, &arm.patterns)
                            && (alternatives.len() == 1 || tests.contains(&arm.expression))
                    }
                };

                if selected {
                    let input = |&id: &ExpressionId| match storage[id].kind {
                        ExpressionKind::Let { .. } => stage(id).max(InlineStage::Ready(1)),
                        _ => stage(id),
                    };
                    scrutinees.iter().map(input).fold(body, InlineStage::max).folded()
                } else {
                    InlineStage::Statement
                }
            }
            _ if context.expression_is_stable(id) => InlineStage::Ready(0),
            _ => InlineStage::Statement,
        };
        stages.insert(id, result);
    }

    stages
}

fn refutable<Q>(context: &Context<'_, Q>, patterns: &[PatternId]) -> QueryResult<bool>
where
    Q: crate::ExternalQueries,
{
    let mut pending = patterns.to_vec();
    while let Some(pattern) = pending.pop() {
        match unnamed(&context.storage, pattern) {
            PatternKind::Literal(_) | PatternKind::Array(_) => return Ok(true),
            PatternKind::Record(fields) => pending.extend(fields.iter().map(|field| field.pattern)),
            PatternKind::Constructor { global, arguments } => {
                let GlobalId::Term(file, term) = global.id else { return Ok(true) };
                let indexed = context.indexed_module(file)?;
                let Some(parent) = indexed.constructor_type(term) else { return Ok(true) };
                if indexed.data_constructors(parent).nth(1).is_some() {
                    return Ok(true);
                }

                pending.extend(arguments.iter().copied());
            }
            _ => (),
        }
    }

    Ok(false)
}

#[derive(Clone, Copy)]
enum ReturnPosition {
    Sole,
    Tested,
    Inherit(ExpressionId),
    BeforeFolding(Option<ExpressionId>, InlineStage),
    Fallthrough(ExpressionId),
    AfterStatement,
}

fn simple_patterns(storage: &Storage, patterns: &[PatternId]) -> bool {
    patterns.iter().all(|&pattern| {
        matches!(unnamed(storage, pattern), PatternKind::Variable(_) | PatternKind::Wildcard)
    })
}

fn boolean_test(
    storage: &Storage,
    scrutinees: &[ExpressionId],
    patterns: &[PatternId],
) -> Option<ExpressionId> {
    let mut test = None;
    for (&scrutinee, &pattern) in scrutinees.iter().zip(patterns) {
        match unnamed(storage, pattern) {
            PatternKind::Variable(_) | PatternKind::Wildcard => (),
            PatternKind::Literal(Literal::Boolean(true)) if test.is_none() => {
                test = Some(scrutinee);
            }
            _ => return None,
        }
    }

    test
}

fn has_pattern(guards: &[Guard]) -> bool {
    guards.iter().any(|guard| matches!(guard, Guard::Pattern { .. }))
}

fn first_guard(
    storage: &Storage,
    expression: ExpressionId,
) -> Option<(ExpressionId, ExpressionId)> {
    let ExpressionKind::Guarded { alternatives } = &storage[expression].kind else {
        return None;
    };

    let arm = alternatives.first()?;
    let &[Guard::Boolean(test)] = arm.guards.as_ref() else { return None };
    Some((test, arm.expression))
}

fn conditional_guard(storage: &Storage, expression: ExpressionId) -> bool {
    let Some((test, body)) = first_guard(storage, expression) else {
        return matches!(storage[expression].kind, ExpressionKind::Guarded { .. });
    };

    !matches!(storage[test].kind, ExpressionKind::Literal { literal: Literal::Boolean(true) })
        || matches!(
            storage[body].kind,
            ExpressionKind::Case { .. } | ExpressionKind::IfThenElse { .. }
        )
}

fn ends_in_continuation(storage: &Storage, expression: ExpressionId) -> bool {
    let ExpressionKind::Guarded { alternatives } = &storage[expression].kind else {
        return false;
    };

    alternatives.last().is_some_and(|arm| arm.guards.len() > 1 || has_pattern(&arm.guards))
}

fn unconditional<Q>(context: &Context<'_, Q>, test: ExpressionId) -> bool {
    match &context.storage[test].kind {
        ExpressionKind::Literal { literal: Literal::Boolean(true) } => true,
        ExpressionKind::Global { global } if let GlobalId::Term(file, term) = global.id => {
            context.checked_core.known_terms.otherwise == Some((file, term))
        }
        _ => false,
    }
}

fn guard_position<Q>(
    context: &Context<'_, Q>,
    stages: &ArenaMap<ExpressionId, InlineStage>,
    guards: &[Guard],
    mut position: ReturnPosition,
    branch: impl Fn(ExpressionId) -> ReturnPosition,
) -> QueryResult<ReturnPosition>
where
    Q: crate::ExternalQueries,
{
    let last_pattern = guards.iter().rposition(|guard| matches!(guard, Guard::Pattern { .. }));
    for (index, guard) in guards.iter().enumerate() {
        match guard {
            Guard::Boolean(test) if guards.len() > 1 && unconditional(context, *test) => {
                continue;
            }
            Guard::Boolean(test)
                if last_pattern.is_some_and(|last| index < last)
                    && matches!(branch(*test), ReturnPosition::BeforeFolding(..)) =>
            {
                if let Some(Guard::Pattern { expression, .. }) = guards.get(index + 1)
                    && (matches!(stages[*expression], InlineStage::Ready(1..))
                        || matches!(context.storage[*expression].kind, ExpressionKind::Let { .. }))
                {
                    position = ReturnPosition::Sole;
                }
            }
            Guard::Boolean(test) => {
                position = match (position, branch(*test)) {
                    (ReturnPosition::Inherit(_), next) => next,
                    (
                        ReturnPosition::BeforeFolding(_, first),
                        ReturnPosition::BeforeFolding(_, next),
                    ) if last_pattern.is_none() => {
                        ReturnPosition::BeforeFolding(None, first.max(next).after_test(1))
                    }
                    _ => ReturnPosition::Sole,
                };
            }
            Guard::Pattern { pattern, expression } => {
                if refutable(context, &[*pattern])? {
                    position = ReturnPosition::Sole;
                } else if stages[*expression] == InlineStage::Statement {
                    position = ReturnPosition::AfterStatement;
                }
            }
        }
    }

    Ok(position)
}

pub fn immediate<Q>(context: &Context<'_, Q>) -> QueryResult<Immediate>
where
    Q: crate::ExternalQueries,
{
    let mut tests = immediate_tests(&context.storage, &FxHashSet::default());
    let mut lambdas = immediate_lambdas(context, &tests)?;
    if lambdas.is_empty() {
        return Ok(Immediate { tests, lambdas });
    }

    for _ in 0..context.storage.expression_count() {
        let substituted = immediate_tests(&context.storage, &lambdas);
        if substituted == tests {
            break;
        }

        tests = substituted;
        lambdas = immediate_lambdas(context, &tests)?;
    }

    Ok(Immediate { tests, lambdas })
}

fn trivial_inputs<Q>(context: &Context<'_, Q>, origin: Option<Origin>) -> bool {
    use lowering::ExpressionKind as Source;

    let tree = &context.lowered.tree;
    let Some(Origin::Expression(source)) = origin else { return false };
    let Some(Source::CaseOf { trunk, .. }) = tree.get_expression_kind(source) else {
        return false;
    };

    trunk.iter().copied().all(|mut id| {
        if matches!(tree.get_expression_kind(id), Some(Source::Section)) {
            return true;
        }

        loop {
            let Some(source) = tree.get_expression_kind(id) else { return false };
            id = match source {
                Source::Parenthesized { parenthesized: Some(inner) }
                | Source::Typed { expression: Some(inner), .. }
                | Source::RecordAccess { record: Some(inner), .. } => *inner,
                Source::Do { statements, .. }
                    if let &[statement] = statements.as_ref()
                        && let Some(lowering::DoStatement::Discard { expression: Some(inner) }) =
                            tree.get_do_statement(statement) =>
                {
                    *inner
                }
                Source::Variable { .. }
                | Source::Array { .. }
                | Source::Record { .. }
                | Source::Boolean { .. }
                | Source::Char { .. }
                | Source::String { .. }
                | Source::Integer { .. }
                | Source::Number { .. } => return true,
                _ => return false,
            };
        }
    })
}

fn immediate_lambdas<Q>(
    context: &Context<'_, Q>,
    tests: &FxHashSet<ExpressionId>,
) -> QueryResult<FxHashSet<ExpressionId>>
where
    Q: crate::ExternalQueries,
{
    let storage = &context.storage;
    let mut lambdas = FxHashSet::default();

    let candidates = storage.expressions().filter_map(|(id, expression)| {
        let ExpressionKind::Application { function, arguments, .. } = &expression.kind else {
            return None;
        };
        let &[argument] = arguments.as_ref() else { return None };
        let lambda = matches!(storage[*function].kind, ExpressionKind::Abstraction { .. });
        lambda.then_some((id, *function, argument))
    });

    let candidates = candidates.collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(lambdas);
    }

    let stages = inline_stages(context, tests);
    let transparent = |id| stages[id] != InlineStage::Statement;
    let mut positions = ArenaMap::default();
    for (id, expression) in storage.expressions() {
        let branch = |condition, parent| {
            if tests.contains(&condition)
                || matches!(storage[condition].kind, ExpressionKind::Literal { .. })
            {
                ReturnPosition::BeforeFolding(parent, stages[condition])
            } else {
                ReturnPosition::Sole
            }
        };

        match &expression.kind {
            ExpressionKind::Abstraction { body, .. } => {
                positions.insert(*body, ReturnPosition::Sole);
            }
            ExpressionKind::Let { bindings, body, .. }
                if bindings.iter().all(|binding| transparent(binding.expression)) =>
            {
                positions.insert(*body, ReturnPosition::Inherit(id));
            }
            ExpressionKind::LetPattern { value, body, .. } if transparent(*value) => {
                positions.insert(*body, ReturnPosition::Inherit(id));
            }
            ExpressionKind::IfThenElse { condition, then, .. } => {
                positions.insert(*then, branch(*condition, Some(id)));
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                let transparent_inputs = scrutinees.iter().copied().all(transparent);
                let trivial = trivial_inputs(context, expression.origin);
                let mut continuation = false;
                for (index, arm) in alternatives.iter().enumerate() {
                    let first = index == 0 && transparent_inputs;
                    let guarded = ends_in_continuation(storage, arm.expression);
                    let fallback = guarded && index + 1 < alternatives.len();
                    let wildcard = arm
                        .patterns
                        .iter()
                        .all(|&pattern| matches!(storage[pattern].kind, PatternKind::Wildcard));
                    let erased = first_guard(storage, arm.expression).is_some_and(|(test, _)| {
                        stages[test] == InlineStage::Ready(0) && tests.contains(&test)
                    });
                    let binds_input = trivial && !transparent_inputs && (!wildcard || erased);

                    let test = boolean_test(storage, scrutinees, &arm.patterns);
                    let folded = test.map(|test| branch(test, first.then_some(id)));
                    let position =
                        if let Some(position @ ReturnPosition::BeforeFolding(..)) = folded {
                            match (fallback, continuation) {
                                (true, _) => ReturnPosition::AfterStatement,
                                (_, true) => ReturnPosition::Sole,
                                _ => position,
                            }
                        } else if refutable(context, &arm.patterns)? {
                            ReturnPosition::Tested
                        } else if continuation && !fallback && !binds_input {
                            ReturnPosition::Sole
                        } else if first && !fallback {
                            ReturnPosition::Inherit(id)
                        } else {
                            ReturnPosition::AfterStatement
                        };

                    positions.insert(arm.expression, position);
                    continuation = guarded;
                }
            }
            ExpressionKind::Guarded { alternatives } => {
                let branch = |condition| branch(condition, Some(id));
                let mut position = ReturnPosition::Inherit(id);
                for (index, arm) in alternatives.iter().enumerate() {
                    if index + 1 < alternatives.len() && has_pattern(&arm.guards) {
                        position = ReturnPosition::Fallthrough(id);
                    }

                    let guarded = guard_position(context, &stages, &arm.guards, position, branch)?;
                    positions.insert(arm.expression, guarded);
                    position = ReturnPosition::Fallthrough(id);
                }
            }
            _ => (),
        }
    }

    for (application, function, argument) in candidates.into_iter().rev() {
        if !transparent(argument) {
            continue;
        }

        let mut call = application;
        while let Some(&position) = positions.get(call) {
            match position {
                ReturnPosition::Inherit(parent) => call = parent,
                ReturnPosition::BeforeFolding(parent, stage) if stages[argument] > stage => {
                    let Some(parent) = parent else { break };
                    call = parent;
                }
                ReturnPosition::Fallthrough(parent) => {
                    if !matches!(positions.get(parent), Some(ReturnPosition::Tested)) {
                        break;
                    }
                    call = parent;
                }
                ReturnPosition::AfterStatement => break,
                ReturnPosition::Sole
                | ReturnPosition::Tested
                | ReturnPosition::BeforeFolding(..) => {
                    lambdas.insert(function);
                    if stages[argument] == InlineStage::Ready(0)
                        && let ExpressionKind::Abstraction { body, .. } = storage[function].kind
                    {
                        positions.insert(
                            body,
                            ReturnPosition::BeforeFolding(Some(application), InlineStage::Ready(0)),
                        );
                    }
                    break;
                }
            }
        }
    }

    Ok(lambdas)
}

#[derive(Clone, Copy, PartialEq)]
enum Dependency {
    Alias,
    Fold,
    BeforeFolding,
}

fn immediate_tests(
    storage: &Storage,
    lambdas: &FxHashSet<ExpressionId>,
) -> FxHashSet<ExpressionId> {
    let mut bindings = FxHashMap::default();
    let mut pending = Vec::new();

    let binder = |pattern: PatternId| match &storage[pattern].kind {
        PatternKind::Variable(parameter) | PatternKind::Named { parameter, .. } => {
            Some(parameter.id)
        }
        _ => None,
    };

    for (id, expression) in storage.expressions() {
        match &expression.kind {
            ExpressionKind::Literal { literal: Literal::Boolean(true) } => {
                pending.push((id, false))
            }
            ExpressionKind::Let { recursive: false, bindings: group, .. } => {
                for binding in group.iter() {
                    bindings.insert(binding.parameter.id, binding.expression);
                }
            }
            ExpressionKind::LetPattern { pattern, value, .. } => {
                if let Some(local) = binder(*pattern) {
                    bindings.insert(local, *value);
                }
            }
            ExpressionKind::Application { function, arguments, .. }
                if lambdas.contains(function)
                    && let [argument] = arguments.as_ref()
                    && let ExpressionKind::Abstraction { parameters, body, .. } =
                        &storage[*function].kind
                    && !matches!(storage[*body].kind, ExpressionKind::Abstraction { .. })
                    && let [pattern] = parameters.as_ref()
                    && let Some(local) = binder(*pattern) =>
            {
                bindings.insert(local, *argument);
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                for arm in alternatives.iter() {
                    for (&pattern, &value) in arm.patterns.iter().zip(scrutinees.iter()) {
                        if let Some(local) = binder(pattern) {
                            bindings.insert(local, value);
                        }
                    }
                }
            }
            _ => (),
        }
    }

    if pending.is_empty() {
        return FxHashSet::default();
    }

    let mut dependents = ArenaMap::<ExpressionId, Vec<_>>::default();
    let mut needs_both = FxHashSet::default();
    for (id, expression) in storage.expressions() {
        let (value, condition, dependency) = match &expression.kind {
            ExpressionKind::Local { parameter } => {
                let Some(&value) = bindings.get(&parameter.id) else { continue };
                (value, None, Dependency::Alias)
            }
            ExpressionKind::Let { recursive: false, body, .. } => (*body, None, Dependency::Alias),
            ExpressionKind::IfThenElse { condition, then, .. } => {
                (*then, Some(*condition), Dependency::Fold)
            }
            ExpressionKind::Guarded { .. } if let Some((test, body)) = first_guard(storage, id) => {
                (body, Some(test), Dependency::Fold)
            }
            ExpressionKind::Case { scrutinees, alternatives }
                if let Some(arm) = alternatives.first() =>
            {
                let test = boolean_test(storage, scrutinees, &arm.patterns);
                if test.is_none() && !simple_patterns(storage, &arm.patterns) {
                    continue;
                }

                let binds = arm.patterns.iter().any(|&pattern| binder(pattern).is_some());
                let dependency = if let Some(test) = test
                    && conditional_guard(storage, arm.expression)
                {
                    if binds
                        && !matches!(
                            storage[test].kind,
                            ExpressionKind::Literal { .. } | ExpressionKind::Local { .. }
                        )
                    {
                        continue;
                    }

                    Dependency::BeforeFolding
                } else if test.is_some() || binds {
                    Dependency::Fold
                } else {
                    Dependency::Alias
                };

                (arm.expression, test, dependency)
            }
            _ => continue,
        };

        if let Some(test) = condition {
            dependents.entry(value).or_default().push((id, Dependency::Fold));
            dependents.entry(test).or_default().push((id, dependency));
            needs_both.insert(id);
        } else {
            dependents.entry(value).or_default().push((id, dependency));
        }
    }

    let mut tests = FxHashSet::default();
    while let Some((id, folded)) = pending.pop() {
        tests.insert(id);
        let Some(next) = dependents.get(id) else { continue };
        for &(dependent, dependency) in next {
            if folded && dependency == Dependency::BeforeFolding {
                continue;
            }
            if !needs_both.remove(&dependent) {
                pending.push((dependent, folded || dependency != Dependency::Alias));
            }
        }
    }

    tests
}

pub fn direct_projection(storage: &Storage, id: ExpressionId) -> bool {
    direct_target(storage, id, None)
        .is_some_and(|target| matches!(storage[target].kind, ExpressionKind::Project { .. }))
}

fn direct_target(
    storage: &Storage,
    mut id: ExpressionId,
    tests: Option<&FxHashSet<ExpressionId>>,
) -> Option<ExpressionId> {
    let literal_true = |test: ExpressionId| match &storage[test].kind {
        ExpressionKind::Literal { literal: Literal::Boolean(true) } => true,
        ExpressionKind::Local { .. } => tests.is_some_and(|tests| tests.contains(&test)),
        _ => false,
    };

    let literal_branch = |mut id: ExpressionId| {
        while let ExpressionKind::IfThenElse { condition, then, else_ } = storage[id].kind {
            id = match storage[condition].kind {
                ExpressionKind::Literal { literal: Literal::Boolean(false) } => else_,
                _ if literal_true(condition) => then,
                ExpressionKind::IfThenElse { .. }
                    if tests.is_some_and(|tests| tests.contains(&condition)) =>
                {
                    then
                }
                _ => return None,
            };
        }

        Some(id)
    };

    loop {
        id = literal_branch(id)?;
        id = match &storage[id].kind {
            ExpressionKind::LetPattern { pattern, body, .. } => {
                if destructures(storage, *pattern) {
                    return None;
                }
                *body
            }
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let mut pending: Vec<_> =
                    bindings.iter().map(|binding| binding.expression).collect();
                while let Some(value) = pending.pop() {
                    match &storage[value].kind {
                        ExpressionKind::Literal { .. } | ExpressionKind::Local { .. } => {}
                        ExpressionKind::Application { function, arguments, synthetic: true }
                            if matches!(storage[*function].kind, ExpressionKind::Global { .. }) =>
                        {
                            pending.extend(arguments.iter().copied());
                        }
                        ExpressionKind::Project { record, .. } => pending.push(*record),
                        ExpressionKind::Let { recursive: false, bindings, body } => {
                            pending.extend(bindings.iter().map(|binding| binding.expression));
                            pending.push(*body);
                        }
                        _ => return None,
                    }
                }

                *body
            }
            ExpressionKind::Guarded { alternatives } => {
                let first = alternatives.first()?;
                let [Guard::Boolean(test)] = first.guards.as_ref() else { return None };
                if !literal_true(literal_branch(*test)?) {
                    return None;
                }

                first.expression
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                let first = alternatives.first()?;
                for (&pattern, &scrutinee) in first.patterns.iter().zip(scrutinees.iter()) {
                    if destructures(storage, pattern) {
                        return None;
                    }
                    let PatternKind::Literal(expected) = unnamed(storage, pattern) else {
                        continue;
                    };
                    let test = if conditional_guard(storage, first.expression) {
                        scrutinee
                    } else {
                        literal_branch(scrutinee)?
                    };
                    if *expected != Literal::Boolean(true) || !literal_true(test) {
                        return None;
                    }
                }

                first.expression
            }
            _ => return Some(id),
        };
    }
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn call_target(&self, environment: &Environment, id: ExpressionId) -> Option<ExpressionId> {
        let storage = self.storage(environment.module.as_deref());
        let local = environment.module.is_none() && !environment.unfolded;
        direct_target(storage, id, local.then_some(&self.immediate.tests))
    }

    pub fn is_qualified(&self, value: ValueId) -> bool {
        self.candidate.qualified.contains(&value)
    }

    pub fn substitutable_projection(&self, environment: &Environment, id: ExpressionId) -> bool {
        let storage = self.storage(environment.module.as_deref());
        if matches!(storage[id].kind, ExpressionKind::Let { .. }) {
            return false;
        }

        let ExpressionKind::Project { mut record, .. } = storage[id].kind else {
            return self.call_target(environment, id).is_some_and(|target| {
                matches!(storage[target].kind, ExpressionKind::Project { .. })
            });
        };

        while let ExpressionKind::Project { record: inner, .. } = storage[record].kind {
            record = inner;
        }

        matches!(storage[record].kind, ExpressionKind::Local { .. } | ExpressionKind::Global { .. })
    }

    pub fn preserves_receiver(&mut self, source: ExpressionId, value: ValueId) -> bool {
        if self.needs_detachment(value) {
            return false;
        }

        !self.projects_field(value)
            || (!matches!(self.values[value], Value::Let { .. })
                && direct_projection(&self.context.storage, source))
    }

    fn needs_detachment(&mut self, value: ValueId) -> bool {
        let Value::Global { global } = &self.values[value] else { return false };
        file(global.id) != self.context.file_id
            && !self.is_qualified(value)
            && self.changes_receiver(global.id, Receiver::Detached)
    }

    pub fn changes_receiver(&mut self, global: GlobalId, receiver: Receiver) -> bool {
        let mut id = global;
        for _ in self.depth..48 {
            let Some((declaration, module)) = self.definitions.resolve(self.context, id) else {
                return true;
            };

            if id == global {
                let target = if module.is_some() && declaration.exported {
                    Receiver::Namespace(file(id))
                } else {
                    Receiver::Detached
                };
                if receiver == target {
                    return false;
                }
            }

            if let DeclarationKind::Foreign { .. } = declaration.kind {
                let name = &declaration.global.item_name;
                return match self.context.queries.foreign_binding(file(id), name) {
                    Ok(binding) => !binding.receiver_independent,
                    Err(error) => {
                        self.definitions.error = Some(error);
                        true
                    }
                };
            }

            let DeclarationKind::Value(root) = declaration.kind else { return true };
            let storage = module.map_or(&self.context.storage, |module| &module.storage);
            match &storage[root].kind {
                ExpressionKind::Abstraction { .. }
                | ExpressionKind::UncurriedAbstraction { .. } => return false,
                ExpressionKind::Global { global } => id = global.id,
                _ => return true,
            }
        }

        true
    }

    pub fn detach_call(&mut self, mut call: Value) -> Option<Value> {
        let (Value::Call { function, origin, .. } | Value::EffectCall { function, origin, .. }) =
            &mut call
        else {
            return Some(call);
        };
        let origin = *origin;
        if !self.needs_detachment(*function) {
            return Some(call);
        }

        let Value::Global { global } = &self.values[*function] else { return None };
        let parameter = self.fresh(SmolStr::clone(&global.item_name), Representation::Heap)?;
        let local =
            self.values.alloc(Value::Local { parameter: Parameter::clone(&parameter), origin });
        let value = std::mem::replace(function, local);
        let binding = LocalBinding { parameter, value, origin };

        Some(Value::Let { binding, body: self.values.alloc(call) })
    }

    pub fn can_substitute_callee(&self, value: ValueId) -> bool {
        match &self.values[value] {
            Value::Original { expression: id } => {
                let storage = &self.context.storage;
                let mut kind = &storage[*id].kind;
                if matches!(kind, ExpressionKind::Application { .. }) {
                    return true;
                }

                loop {
                    kind = match kind {
                        ExpressionKind::Let { recursive: false, body, .. } => &storage[*body].kind,
                        ExpressionKind::Case { alternatives, .. } => {
                            let [arm] = alternatives.as_ref() else { return false };
                            &storage[arm.expression].kind
                        }
                        ExpressionKind::IfThenElse { condition, then, else_ } => {
                            let ExpressionKind::Literal { literal: Literal::Boolean(test) } =
                                storage[*condition].kind
                            else {
                                return false;
                            };
                            &storage[if test { *then } else { *else_ }].kind
                        }
                        ExpressionKind::Abstraction { .. }
                        | ExpressionKind::UncurriedAbstraction { .. } => return true,
                        _ => return false,
                    };
                }
            }
            Value::Call { .. } => !self.adapts_record_field(value),
            Value::DirectProjection { .. } => true,
            Value::Project { field, .. } => matches!(field.identity, FieldIdentity::Member(..)),
            _ => false,
        }
    }

    fn adapter_call(&self, value: ValueId) -> Option<(&[ValueId], usize, bool)> {
        let Value::Call { function, arguments, uncurried: false, .. } = &self.values[value] else {
            return None;
        };

        let Value::Global { global } = &self.values[*function] else { return None };
        let (arity, uncurried) = self.known_term(global)?.function_adapter()?;

        Some((arguments, arity, uncurried))
    }

    fn projects_field(&self, value: ValueId) -> bool {
        match &self.values[value] {
            Value::Original { expression: id } => direct_projection(&self.context.storage, *id),
            _ => is_record_projection(self.values, value),
        }
    }

    pub fn adapts_record_field(&self, value: ValueId) -> bool {
        let Some(([callback, ..], _, false)) = self.adapter_call(result(self.values, value)) else {
            return false;
        };

        self.projects_field(*callback)
    }

    pub fn stable_adapter(&self, value: ValueId) -> Option<(ValueId, usize, bool)> {
        let ([callback], arity, uncurried) = self.adapter_call(value)? else { return None };

        match &self.values[*callback] {
            Value::Local { .. } => {}
            Value::Saved { original, .. }
                if matches!(&self.values[*original], Value::Local { .. }) => {}
            Value::Saved { inner, .. } => {
                let Value::Closure { patterns, offset: 0, kind: Lambda::Curried, .. } =
                    &self.values[*inner]
                else {
                    return None;
                };

                if patterns.len() < arity {
                    return None;
                }
            }
            Value::Call { .. } => {
                self.stable_adapter(*callback)?;
            }
            _ => return None,
        }

        Some((*callback, arity, uncurried))
    }

    pub fn match_result(
        &mut self,
        storage: &Storage,
        patterns: &[PatternId],
        mut body: ValueId,
        origin: Option<Origin>,
    ) -> Option<ValueId> {
        if !patterns.iter().any(|&pattern| destructures(storage, pattern)) {
            return Some(body);
        }

        let mut lets = Vec::new();
        if is_record_projection(self.values, body) {
            body = self.strict(body, "result", Representation::Uniform, origin, &mut lets)?;
        }

        self.detach_callback(result(self.values, body));
        Some(self.wrap(lets, body))
    }

    pub fn detach_callback(&mut self, mut callback: ValueId) {
        while let Some(([inner], ..)) = self.adapter_call(callback) {
            callback = *inner;
        }

        if let Value::Local { parameter, .. } = &self.values[callback] {
            self.candidate.detached.push(parameter.id);
        }
    }
}
