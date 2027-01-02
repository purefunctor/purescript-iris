use std::ops::ControlFlow;
use std::sync::Arc;

use functional::optimize::call;
use functional::tree::{
    BinaryOperator, CaseAlternative, Comparison, ExpressionId, ExpressionKind, FieldIdentity,
    Global, GlobalId, Literal, LocalId, Parameter, PatternId, PatternKind, Storage,
};
use itertools::{Itertools, izip};
use la_arena::Arena;
use smol_str::SmolStr;

use crate::normalize::apply::Spine;
use crate::normalize::policy::Specialization;
use crate::normalize::{
    Context, ConversionResult, Environment, Evaluator, KnownTerm, Lambda, Scratch, Value, ValueId,
    file, known, protect,
};

pub enum Mismatch {
    Definite,
    Unknown,
}

#[derive(Clone)]
pub enum Match {
    Bind(Parameter),
    Ignore,
    Literal(Literal),
    Constructor(Global, Vec<Match>),
}

impl Match {
    fn refinement(&self, arena: &mut Arena<Value>) -> Option<Value> {
        match self {
            Match::Constructor(global, arguments) => {
                let fields = arguments.iter().map(|argument| {
                    let Match::Bind(parameter) = argument else { return None };
                    Some(arena.alloc(Value::Local {
                        parameter: Parameter::clone(parameter),
                        origin: None,
                    }))
                });
                Some(Value::Construct {
                    constructor: Global::clone(global),
                    arguments: fields.collect::<Option<_>>()?,
                })
            }
            Match::Literal(literal) if !matches!(literal, Literal::Number(_)) => {
                Some(Value::Literal { literal: Literal::clone(literal), origin: None })
            }
            _ => None,
        }
    }

    pub fn emit<Q>(&self, context: &mut Context<'_, Q>) -> ConversionResult<PatternId>
    where
        Q: checking::ExternalQueries,
    {
        let kind = match self {
            Match::Bind(parameter) => PatternKind::Variable(Parameter::clone(parameter)),
            Match::Ignore => PatternKind::Wildcard,
            Match::Literal(literal) => PatternKind::Literal(Literal::clone(literal)),
            Match::Constructor(global, patterns) => {
                context.register_dependency(file(global.id), None)?;
                let arguments = patterns
                    .iter()
                    .map(|pattern| pattern.emit(context))
                    .collect::<ConversionResult<_>>()?;
                PatternKind::Constructor { global: Global::clone(global), arguments }
            }
        };

        Ok(context.pattern(kind))
    }
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    fn reflect_pattern(
        &mut self,
        storage: &Storage,
        bindings: &mut Vec<(LocalId, ValueId)>,
        id: PatternId,
        depth: usize,
    ) -> Option<Match> {
        self.scratch.tick()?;
        if depth > 24 {
            return None;
        }

        Some(match &storage[id].kind {
            PatternKind::Variable(parameter) => {
                let fresh =
                    self.fresh(SmolStr::clone(&parameter.name), parameter.representation)?;
                bindings.push((parameter.id, self.reflect(&fresh)));
                Match::Bind(fresh)
            }
            PatternKind::Wildcard => Match::Ignore,
            PatternKind::Literal(literal) => Match::Literal(Literal::clone(literal)),
            PatternKind::Constructor { global, arguments } => {
                self.visible(global.id)?;
                let arguments = arguments
                    .iter()
                    .map(|pattern| self.reflect_pattern(storage, bindings, *pattern, depth + 1));

                Match::Constructor(Global::clone(global), arguments.collect::<Option<_>>()?)
            }
            _ => return None,
        })
    }

    fn ordering_case(
        &mut self,
        environment: &Environment,
        scrutinee: ExpressionId,
        alternatives: &[CaseAlternative],
    ) -> Option<ValueId> {
        let Specialization::Ordering { dictionary, operand, .. } = self.specialization? else {
            return None;
        };
        let storage = self.storage(environment.module.as_deref());
        let (head, arguments, _) = call(storage, scrutinee)?;
        let &[left, right] = arguments.as_ref() else { return None };
        let ExpressionKind::Project { record, field } = &storage[head].kind else { return None };
        let FieldIdentity::Member(file, term) = field.identity else { return None };
        if self.context.functional_core.known_terms.get(&(file, term))
            != Some(&KnownTerm::DataOrdCompare)
        {
            return None;
        }

        let evidence = self.evaluate(environment, *record)?;
        if !matches!(&self.values[evidence], Value::Global { global } if global.id == dictionary) {
            return None;
        }

        let known = &self.context.checked_core.known_terms;
        let branch = |constructor| {
            alternatives.iter().find_map(|arm| {
                let &[pattern] = arm.patterns.as_ref() else { return None };
                let PatternKind::Constructor { global, arguments } = &storage[pattern].kind else {
                    return None;
                };
                let GlobalId::Term(file, term) = global.id else { return None };
                (arguments.is_empty() && constructor == Some((file, term)))
                    .then_some(arm.expression)
            })
        };
        let less = branch(known.ordering_lt)?;
        let equal = branch(known.ordering_eq)?;
        let greater = branch(known.ordering_gt)?;

        let left = self.evaluate(environment, left)?;
        let right = self.evaluate(environment, right)?;
        if !matches!(&self.values[left], Value::Local { .. })
            || !matches!(&self.values[right], Value::Local { .. })
        {
            return None;
        }

        let mut test = |comparison| {
            let operator = BinaryOperator::Comparison { operand, comparison };
            self.binary(operator, left, right)
        };
        let is_equal = test(Comparison::Equal);
        let is_less = test(Comparison::LessThan);

        let less = self.evaluate(environment, less)?;
        let equal = self.evaluate(environment, equal)?;
        let greater = self.evaluate(environment, greater)?;
        let otherwise =
            self.values.alloc(Value::Branch { condition: is_equal, then: equal, else_: greater });
        self.candidate.progress.callbacks += 1;
        Some(self.alloc_reduced(Value::Branch { condition: is_less, then: less, else_: otherwise }))
    }

    pub fn case(
        &mut self,
        environment: &Environment,
        scrutinees: &[ExpressionId],
        alternatives: &[CaseAlternative],
    ) -> Option<ValueId> {
        if let [scrutinee] = scrutinees
            && alternatives.len() == 3
            && let Some(result) = self.ordering_case(environment, *scrutinee, alternatives)
        {
            return Some(result);
        }

        let values = scrutinees.iter().map(|id| self.evaluate(environment, *id));
        let values = values.collect::<Option<Vec<_>>>()?;
        let storage = self.storage(environment.module.as_deref());

        if let [value] = values.as_slice()
            && !self.stable(*value)
            && let [arm] = alternatives
            && let [pattern] = arm.patterns.as_ref()
        {
            let bindings = match (&storage[*pattern].kind, &self.values[*value]) {
                (
                    PatternKind::Constructor { global, arguments },
                    Value::Construct { constructor: head, arguments: fields },
                ) if global.id == head.id && arguments.len() == fields.len() => {
                    Some((arguments, fields.as_slice()))
                }
                (PatternKind::Variable(_), Value::Let { .. }) => {
                    Some((&arm.patterns, values.as_slice()))
                }
                (PatternKind::Variable(parameter), Value::Branch { .. })
                    if let ExpressionKind::UncurriedApplication { function, .. } =
                        storage[arm.expression].kind
                        && matches!(&storage[function].kind, ExpressionKind::Local { parameter: local } if local.id == parameter.id) =>
                {
                    Some((&arm.patterns, values.as_slice()))
                }
                _ => None,
            };

            if let Some((arguments, fields)) = bindings
                && arguments.iter().all(|&id| matches!(storage[id].kind, PatternKind::Variable(_)))
            {
                let continuation = Value::Closure {
                    environment: Environment::clone(environment),
                    patterns: Arc::clone(arguments),
                    offset: 0,
                    body: arm.expression,
                    kind: Lambda::Curried,
                };
                let fields = fields.to_vec();
                let continuation = self.values.alloc(continuation);
                let body = self.apply(continuation, Spine::curried(&fields))?;
                let body = self.match_result(storage, &arm.patterns, body, self.call_origin)?;
                self.candidate.observed.simplified_match = true;
                return Some(self.reduce(body));
            }
        }

        let stable = values.iter().map(|value| self.stable(*value)).collect_vec();

        for (value, &stable) in values.iter().zip(&stable) {
            if stable {
                protect(self.values, self.scratch, *value, self.level)?;
            }
        }

        let mut guards = Vec::new();
        let mut arms = Vec::new();
        'arms: for arm in alternatives {
            if arm.patterns.len() != scrutinees.len() {
                return None;
            }

            let mut inner = environment.nested(arm.patterns.len());
            let mut patterns = Vec::new();
            let inputs = izip!(arm.patterns.iter(), scrutinees, &values, &stable);
            for (&pattern, &id, value, &stable) in inputs {
                if stable {
                    match self.match_pattern(storage, &mut inner.bindings, pattern, *value) {
                        Err(Mismatch::Definite) => continue 'arms,
                        Ok(()) => {
                            patterns.push(Match::Ignore);
                            continue;
                        }
                        Err(Mismatch::Unknown) => {}
                    }
                }

                let pattern = self.reflect_pattern(storage, &mut inner.bindings, pattern, 0)?;
                if let ExpressionKind::Local { parameter } = &storage[id].kind
                    && matches!(&self.values[*value], Value::Local { .. })
                    && let Some(known) = pattern.refinement(self.values)
                {
                    let refined =
                        Value::Saved { original: *value, inner: self.values.alloc(known) };
                    inner.bindings.push((parameter.id, self.values.alloc(refined)));
                }
                patterns.push(pattern);
            }

            let known = patterns.iter().all(|pattern| matches!(pattern, Match::Ignore));
            let body = &storage[arm.expression].kind;
            if known && arms.is_empty() && stable.iter().all(|&is_stable| is_stable) {
                self.candidate.observed.simplified_match = true;
                let value = if let ExpressionKind::Guarded { alternatives } = body {
                    match self.guards(Some(&inner), alternatives, &mut guards)? {
                        ControlFlow::Break(value) => value,
                        ControlFlow::Continue(()) => continue,
                    }
                } else {
                    self.evaluate(&inner, arm.expression)?
                };
                let value = self.match_result(storage, &arm.patterns, value, self.call_origin)?;
                let value = self.finish_guards(guards, value);
                return Some(self.reduce(value));
            }

            if !guards.is_empty() || matches!(body, ExpressionKind::Guarded { .. }) {
                return None;
            }

            if arms.is_empty() && (values.len() > 1 || environment.module.is_some()) {
                if !self.expansion.matches
                    || (alternatives.len() > 4 && !self.candidate.observed.forced)
                {
                    return None;
                }
                self.candidate.observed.expanded_match = true;
            }

            let origin = arm.origin.filter(|_| environment.module.is_none());
            arms.push((patterns, self.evaluate(&inner, arm.expression)?, origin));
            if known {
                break;
            }
        }

        if arms.is_empty() {
            return None;
        }

        if let [value] = values.as_slice()
            && let Some(((patterns, body, _), prefix)) = arms.split_last()
            && let [Match::Bind(binding)] = patterns.as_slice()
            && let Value::Local { parameter: local, .. } = &self.values[*body]
            && binding.id == local.id
            && prefix.iter().all(|(patterns, body, _)| {
                matches!(
                    (patterns.as_slice(), &self.values[*body]),
                    (
                        [Match::Constructor(pattern, fields)],
                        Value::Construct { constructor, arguments }
                    ) if fields.is_empty() && arguments.is_empty() && pattern.id == constructor.id
                )
            })
        {
            self.candidate.observed.simplified_match = true;
            return Some(self.reduce(*value));
        }

        let mut values = values;
        for (i, stable) in stable.into_iter().enumerate().rev() {
            if stable
                && arms.iter().all(|(patterns, ..)| matches!(patterns.get(i), Some(Match::Ignore)))
            {
                values.remove(i);
                for (patterns, ..) in &mut arms {
                    patterns.remove(i);
                }
            }
        }

        let simplified = values.len() < scrutinees.len() || arms.len() < alternatives.len();
        let result = self.values.alloc(Value::Case { scrutinees: values, arms });
        if simplified {
            self.candidate.observed.simplified_match = true;
            return Some(self.reduce(result));
        }

        Some(result)
    }

    pub fn match_pattern(
        &self,
        storage: &Storage,
        bindings: &mut Vec<(LocalId, ValueId)>,
        id: PatternId,
        value: ValueId,
    ) -> Result<(), Mismatch> {
        let start = bindings.len();
        let result = decide(self.values, self.scratch, storage, bindings, id, value);
        if result.is_err() {
            bindings.truncate(start);
        }

        result
    }
}

fn decide(
    values: &Arena<Value>,
    scratch: &Scratch,
    storage: &Storage,
    bindings: &mut Vec<(LocalId, ValueId)>,
    id: PatternId,
    value: ValueId,
) -> Result<(), Mismatch> {
    scratch.tick().ok_or(Mismatch::Unknown)?;

    match (&storage[id].kind, &values[known(values, value)]) {
        (PatternKind::Wildcard, _) => (),
        (PatternKind::Variable(parameter), _) => {
            bindings.push((parameter.id, value));
        }
        (PatternKind::Named { parameter, pattern }, _) => {
            bindings.push((parameter.id, value));
            decide(values, scratch, storage, bindings, *pattern, value)?;
        }
        (PatternKind::Literal(expected), Value::Literal { literal: actual, .. })
            if !matches!(expected, Literal::Number(_))
                && std::mem::discriminant(expected) == std::mem::discriminant(actual) =>
        {
            if expected != actual {
                return Err(Mismatch::Definite);
            }
        }
        (PatternKind::Constructor { global, .. }, Value::Construct { constructor, .. })
            if global.id != constructor.id =>
        {
            return Err(if global.item_name == constructor.item_name {
                Mismatch::Unknown
            } else {
                Mismatch::Definite
            });
        }
        (PatternKind::Array(patterns), Value::Array { items }) if patterns.len() != items.len() => {
            return Err(Mismatch::Definite);
        }
        (
            PatternKind::Constructor { arguments: patterns, .. },
            Value::Construct { arguments: items, .. },
        )
        | (PatternKind::Array(patterns), Value::Array { items })
            if patterns.len() == items.len() =>
        {
            for (&pattern, &item) in patterns.iter().zip(items) {
                decide(values, scratch, storage, bindings, pattern, item)?;
            }
        }
        (PatternKind::Record(fields), Value::Record { fields: items }) => {
            for field in fields.iter() {
                let (_, item) = items
                    .iter()
                    .rev()
                    .find(|(key, _)| key.identity == field.field.identity)
                    .ok_or(Mismatch::Unknown)?;
                decide(values, scratch, storage, bindings, field.pattern, *item)?;
            }
        }
        _ => return Err(Mismatch::Unknown),
    }

    Ok(())
}
