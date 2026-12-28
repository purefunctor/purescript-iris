use super::*;

#[derive(Clone)]
pub(super) enum Match {
    Bind(Parameter),
    Ignore,
    Literal(Literal),
    Constructor(Global, Vec<Match>),
}

impl Match {
    fn refinement(&self) -> Option<Value> {
        match self {
            Match::Constructor(global, arguments) => {
                let fields = arguments.iter().map(|argument| {
                    let Match::Bind(parameter) = argument else { return None };
                    Some(Rc::new(Value::Local(parameter.clone(), None)))
                });
                Some(Value::Construct(global.clone(), fields.collect::<Option<_>>()?))
            }
            Match::Literal(literal) if !matches!(literal, Literal::Number(_)) => {
                Some(Value::Literal(literal.clone(), None))
            }
            _ => None,
        }
    }

    pub(super) fn emit<Q>(&self, context: &mut Context<'_, Q>) -> ConversionResult<PatternId>
    where
        Q: checking::ExternalQueries,
    {
        let kind = match self {
            Match::Bind(p) => PatternKind::Variable(p.clone()),
            Match::Ignore => PatternKind::Wildcard,
            Match::Literal(l) => PatternKind::Literal(l.clone()),
            Match::Constructor(global, patterns) => {
                context.register_dependency(file(global.id), None)?;
                let arguments =
                    patterns.iter().map(|p| p.emit(context)).collect::<ConversionResult<_>>()?;
                PatternKind::Constructor { global: global.clone(), arguments }
            }
        };

        Ok(context.pattern(kind))
    }
}

impl<Q> Eval<'_, '_, Q>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    fn reflect_pattern(
        &self,
        storage: &Storage,
        bindings: &mut Vec<(LocalId, V)>,
        id: PatternId,
        depth: usize,
    ) -> Option<Match> {
        self.tick()?;
        if depth > 24 {
            return None;
        }

        Some(match &storage[id].kind {
            PatternKind::Variable(p) => {
                let fresh = self.fresh(p.name.clone(), p.representation)?;
                bindings.push((p.id, Rc::new(Value::Local(fresh.clone(), None))));
                Match::Bind(fresh)
            }
            PatternKind::Wildcard => Match::Ignore,
            PatternKind::Literal(l) => Match::Literal(l.clone()),
            PatternKind::Constructor { global, arguments } => {
                self.visible(global)?;
                let args = arguments
                    .iter()
                    .map(|p| self.reflect_pattern(storage, bindings, *p, depth + 1));
                Match::Constructor(global.clone(), args.collect::<Option<_>>()?)
            }
            _ => return None,
        })
    }

    pub(super) fn case(
        &self,
        env: &Env,
        scrutinees: &[ExpressionId],
        alternatives: &[CaseAlternative],
    ) -> Option<V> {
        let values = scrutinees.iter().map(|id| self.eval(env, *id));
        let values = values.collect::<Option<Vec<_>>>()?;
        let stable: Vec<_> = values.iter().map(|v| self.stable(v)).collect();
        for (value, &stable) in values.iter().zip(&stable) {
            if stable {
                self.protect(value, self.level.get())?;
            }
        }

        let storage = self.storage(env);
        let mut arms = Vec::new();
        'arms: for arm in alternatives {
            let mut inner = env.nested(arm.patterns.len());
            let mut patterns = Vec::new();
            for (index, &pattern) in arm.patterns.iter().enumerate() {
                let value = &values[index];
                if stable[index] {
                    let start = inner.bindings.len();
                    match self.match_pattern(storage, &mut inner.bindings, pattern, value) {
                        Some(false) => continue 'arms,
                        Some(true) => {
                            patterns.push(Match::Ignore);
                            continue;
                        }
                        None => inner.bindings.truncate(start),
                    }
                }

                let pattern = self.reflect_pattern(storage, &mut inner.bindings, pattern, 0)?;
                let id = scrutinees[index];
                if let ExpressionKind::Local { parameter } = &storage[id].kind
                    && matches!(value.as_ref(), Value::Local(..))
                    && let Some(known) = pattern.refinement()
                {
                    let refined = Value::Saved(value.clone(), Rc::new(known));
                    inner.bindings.push((parameter.id, Rc::new(refined)));
                }
                patterns.push(pattern);
            }

            if matches!(storage[arm.expression].kind, ExpressionKind::Guarded { .. }) {
                return None;
            }

            let known = patterns.iter().all(|p| matches!(p, Match::Ignore));
            if known && arms.is_empty() && stable.iter().all(|&s| s) {
                self.simplified_match.set(true);
                return Some(self.reduce(self.eval(&inner, arm.expression)?));
            }

            if arms.is_empty() && (values.len() > 1 || env.module.is_some()) {
                if !self.expand_matches || (alternatives.len() > 4 && !self.forced.get()) {
                    return None;
                }
                self.expanded_match.set(true);
            }

            let origin = arm.origin.filter(|_| env.module.is_none());
            arms.push((patterns, self.eval(&inner, arm.expression)?, origin));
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
            && let Value::Local(local, _) = body.as_ref()
            && binding.id == local.id
            && prefix.iter().all(|(patterns, body, _)| {
                matches!(
                    (patterns.as_slice(), body.as_ref()),
                    ([Match::Constructor(pattern, fields)], Value::Construct(result, args))
                        if fields.is_empty() && args.is_empty() && pattern.id == result.id
                )
            })
        {
            self.simplified_match.set(true);
            return Some(self.reduce(value.clone()));
        }

        let mut values = values;
        for (i, stable) in stable.into_iter().enumerate().rev() {
            if stable && arms.iter().all(|(patterns, ..)| matches!(patterns[i], Match::Ignore)) {
                values.remove(i);
                for (patterns, ..) in &mut arms {
                    patterns.remove(i);
                }
            }
        }

        let simplified = values.len() < scrutinees.len() || arms.len() < alternatives.len();
        let result = Rc::new(Value::Case(values, arms));
        if simplified {
            self.simplified_match.set(true);
            return Some(self.reduce(result));
        }

        Some(result)
    }
}
