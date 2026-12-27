use super::*;

#[derive(Clone)]
pub(super) enum Match {
    Bind(Parameter),
    Ignore,
    Literal(Literal),
    Constructor(Global, Vec<Match>),
}

impl Match {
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
    fn reflect_pattern(&self, env: &mut Env, id: PatternId, depth: usize) -> Option<Match> {
        self.tick()?;
        if depth > 24 {
            return None;
        }

        let module = env.module.clone();
        let storage = module.as_ref().map_or(&self.context.storage, |m| &m.storage);

        Some(match &storage[id].kind {
            PatternKind::Variable(p) => {
                let fresh = self.fresh(p.name.clone(), p.representation)?;
                env.bindings.push((p.id, Rc::new(Value::Local(fresh.clone()))));
                Match::Bind(fresh)
            }
            PatternKind::Wildcard => Match::Ignore,
            PatternKind::Literal(l) => Match::Literal(l.clone()),
            PatternKind::Constructor { global, arguments } => {
                self.visible(global)?;
                let args = arguments.iter().map(|p| self.reflect_pattern(env, *p, depth + 1));
                Match::Constructor(global.clone(), args.collect::<Option<_>>()?)
            }
            _ => return None,
        })
    }

    pub(super) fn case(
        &self,
        env: &Env,
        scrutinee: &V,
        alternatives: &[CaseAlternative],
    ) -> Option<V> {
        if self.stable(scrutinee) {
            self.protect(scrutinee, self.level.get())?;

            for arm in alternatives {
                let mut inner = env.clone();
                match self.match_pattern(&mut inner, arm.patterns[0], scrutinee) {
                    Some(false) => continue,
                    None => break,
                    Some(true) => {
                        if matches!(
                            self.storage(env)[arm.expression].kind,
                            ExpressionKind::Guarded { .. }
                        ) {
                            return None;
                        }

                        return Some(self.reduce(self.eval(&inner, arm.expression)?));
                    }
                }
            }
        }

        let mut arms = Vec::new();
        for arm in alternatives {
            if matches!(self.storage(env)[arm.expression].kind, ExpressionKind::Guarded { .. }) {
                return None;
            }

            let mut inner = env.clone();
            let pattern = self.reflect_pattern(&mut inner, arm.patterns[0], 0)?;
            arms.push((pattern, self.eval(&inner, arm.expression)?));
        }

        Some(Rc::new(Value::Case(scrutinee.clone(), arms)))
    }
}
