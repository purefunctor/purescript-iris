use functional::optimize::{
    ExpressionReachability, call, for_each_expression_child, is_abstraction,
};
use functional::tree::{
    DeclarationKind, EffectExpression, ExpressionId, ExpressionKind, Field, FieldIdentity,
    GlobalId, Literal, PatternKind, PrimitiveType, Representation, Storage,
};
use rustc_hash::FxHashSet;

use crate::normalize::{
    Environment, Evaluator, Lambda, LocalBinding, PendingExpression, Value, ValueId, file, unnamed,
};

const WORKER_LIMIT: usize = 60;
pub const QUOTE_LIMIT: usize = 176;

pub fn inline_application(storage: &Storage, root: ExpressionId, arity: usize) -> bool {
    let parameters = match &storage[root].kind {
        ExpressionKind::Global { .. } => return true,
        ExpressionKind::Abstraction { parameters, .. }
        | ExpressionKind::UncurriedAbstraction { parameters, .. } => parameters,
        _ => return false,
    };

    let mut pending = vec![root];
    let mut size = 0;
    let mut closed = true;
    while let Some(id) = pending.pop() {
        let kind = &storage[id].kind;
        closed &= !matches!(kind, ExpressionKind::Global { .. });
        size += 1;
        if size >= 64 || (!closed && (size >= 16 || arity < parameters.len())) {
            return false;
        }

        for_each_expression_child(kind, |child| pending.push(child));
    }

    true
}

pub fn can_reduce(storage: &Storage, id: ExpressionId) -> bool {
    let local = |id: ExpressionId| matches!(storage[id].kind, ExpressionKind::Local { .. });
    match &storage[id].kind {
        ExpressionKind::Application { function, arguments, .. }
        | ExpressionKind::UncurriedApplication { function, arguments, .. } => {
            !local(*function) || !arguments.iter().copied().all(local)
        }
        ExpressionKind::Project { record, .. } => !local(*record),
        ExpressionKind::Binary { left, right, .. } => !local(*left) || !local(*right),
        ExpressionKind::Unary { value, .. } => !local(*value),
        ExpressionKind::Index { .. }
        | ExpressionKind::Case { .. }
        | ExpressionKind::Guarded { .. }
        | ExpressionKind::IfThenElse { .. }
        | ExpressionKind::Let { recursive: false, .. }
        | ExpressionKind::LetPattern { .. }
        | ExpressionKind::Effect { effect: EffectExpression::Bind { .. } } => true,
        _ => false,
    }
}

pub fn case_cost(arms: usize) -> usize {
    6 + 4 * arms
}

#[derive(Default)]
pub struct Cost {
    pub structure: usize,
    pub text: usize,
    pub dictionary_worker: bool,
    pub globals: Vec<GlobalId>,
}

impl Cost {
    fn total(&self) -> usize {
        self.structure + self.text
    }

    pub fn add_literal(&mut self, literal: &Literal) {
        self.structure += 1;
        if let Literal::String(text) = literal {
            self.text += text.as_utf16().len().saturating_sub(16) / 3;
        }
    }
}

pub fn cost(storage: &Storage, root: ExpressionId) -> Cost {
    let mut pending = vec![root];
    let mut cost = Cost::default();

    while let Some(id) = pending.pop() {
        let kind = &storage[id].kind;
        match kind {
            ExpressionKind::Global { global } => {
                cost.globals.push(global.id);
                cost.structure += 1;
            }
            ExpressionKind::Application { arguments, .. }
            | ExpressionKind::UncurriedApplication { arguments, synthetic: true, .. } => {
                cost.structure += 2 * arguments.len().max(1);
            }
            ExpressionKind::Abstraction { parameters, .. } => {
                cost.structure += 3 * parameters.len();
            }
            ExpressionKind::Let { bindings, .. } => cost.structure += 4 * bindings.len(),
            ExpressionKind::Case { alternatives, .. } => {
                cost.structure += case_cost(alternatives.len())
            }
            ExpressionKind::Literal { literal } => cost.add_literal(literal),
            ExpressionKind::Record { fields } => cost.structure += 1 + fields.len() * 3,
            ExpressionKind::Project { field, .. } => cost.structure += 1 + field.name.len() / 3,
            ExpressionKind::SynthesizedEvidence { .. } => cost.structure += 8,
            _ => cost.structure += 1,
        }

        if cost.structure > QUOTE_LIMIT {
            cost.globals.clear();
            ExpressionReachability::default().visit(storage, [root], |kind| {
                if let ExpressionKind::Global { global } = kind {
                    cost.globals.push(global.id);
                }
            });
            break;
        }

        for_each_expression_child(kind, |child| pending.push(child));
    }

    cost
}

#[derive(Clone, Copy)]
pub enum Specialization {
    Method,
    Dictionary,
    Ordering { argument: ExpressionId, dictionary: GlobalId, operand: PrimitiveType, limit: usize },
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn normal_form(&mut self, entry: &PendingExpression) -> Option<ValueId> {
        let PendingExpression { id, generated, .. } = *entry;
        let storage = &self.context.builder.storage;
        if let ExpressionKind::Guarded { alternatives } = &storage[id].kind {
            return self.guarded(None, alternatives);
        }

        let value = self.evaluate(&Environment::default(), id)?;
        if self.progress.reductions == 0 {
            return None;
        }

        if let Some(method) = generated {
            if let Value::Project {
                field: Field { identity: FieldIdentity::Member(..), .. }, ..
            } = &self.values[value]
            {
                return None;
            }

            self.specialization = self.imported_worker(id, method, value);
            match self.specialization {
                Some(Specialization::Method) => {
                    self.scratch.shared.remove(&value);
                    return self.quote_within(value, WORKER_LIMIT);
                }
                Some(Specialization::Ordering { argument, limit, .. }) => {
                    let body = self.quote_within(value, limit)?;
                    let binding = LocalBinding {
                        parameter: self.fresh("ordering".into(), Representation::Heap)?,
                        value: self.values.alloc(Value::Original { expression: argument }),
                        origin: storage[argument].origin,
                    };
                    return Some(self.values.alloc(Value::Let { binding, body }));
                }
                Some(Specialization::Dictionary) | None => (),
            }
        }

        if entry.declaration
            && entry.round == 0
            && self.progress.forced
            && let Value::Closure { environment, .. } = &self.values[value]
            && !self.can_specialize(environment)
            && self.dictionary_application(id)
        {
            self.specialization = Some(Specialization::Dictionary);
        }

        let mut score = Cost::default();
        let normal = self.quote(value, &mut score, 0)?;
        if score.dictionary_worker
            && score.globals.iter().any(|id| !matches!(id, GlobalId::Term(..)))
        {
            return None;
        }

        let original = cost(storage, id);
        let size = original.total();
        let limit = if entry.round > 0 {
            size.saturating_sub(1)
        } else if self.progress.forced {
            size + QUOTE_LIMIT
        } else if self.progress.preferred {
            size + 6
        } else {
            size
        };
        if score.total() > limit {
            return None;
        }

        self.check_initializers(original.globals, &score.globals)?;
        Some(normal)
    }

    fn dictionary_application(&self, id: ExpressionId) -> bool {
        let storage = &self.context.builder.storage;
        let Some((head, arguments, true)) = call(storage, id) else { return false };
        let instance = |&argument: &ExpressionId| {
            let ExpressionKind::Global { global } = &storage[argument].kind else { return false };
            matches!(global.id, GlobalId::Instance(_))
        };

        matches!(storage[head].kind, ExpressionKind::Global { .. })
            && arguments.iter().all(instance)
    }

    fn imported_worker(
        &mut self,
        root: ExpressionId,
        method: GlobalId,
        value: ValueId,
    ) -> Option<Specialization> {
        let Value::Closure { environment, body, kind, .. } = &self.values[value] else {
            return None;
        };
        let module = environment.module.as_ref()?;
        if !matches!(module.storage[*body].kind, ExpressionKind::Let { recursive: true, .. }) {
            return None;
        }

        let storage = &self.context.builder.storage;
        let ExpressionKind::Application { arguments, .. } = &storage[root].kind else {
            return None;
        };
        let &[argument] = arguments.as_ref() else { return None };
        let ExpressionKind::Global { global: dictionary } = &storage[argument].kind else {
            return None;
        };
        if !matches!(dictionary.id, GlobalId::Instance(_)) {
            return None;
        }

        if environment.bindings.is_empty()
            && self.is_dictionary_member(value)
            && self.exclusive_use(root, dictionary.id, Some(method))
        {
            return Some(Specialization::Method);
        }

        if *kind != Lambda::Curried {
            return None;
        }

        let uses = self.definitions.closure_uses.get(&method)?;
        let operand = self.ordering_operand(dictionary, 0, 8)?.operand;
        let limit = (uses * 5).min(WORKER_LIMIT);
        Some(Specialization::Ordering { argument, dictionary: dictionary.id, operand, limit })
    }

    fn is_dictionary_member(&self, value: ValueId) -> bool {
        self.scratch.shared.keys().any(|&record| {
            self.values[record].dictionary().is_some_and(|fields| {
                fields.len() > 1 && fields.iter().any(|(_, field)| *field == value)
            })
        })
    }

    fn quote_within(&mut self, value: ValueId, limit: usize) -> Option<ValueId> {
        let mut score = Cost::default();
        let normal = self.quote(value, &mut score, 0)?;
        (score.total() <= limit).then_some(normal)
    }

    pub fn check_initializers(
        &mut self,
        original: impl IntoIterator<Item = GlobalId>,
        globals: &[GlobalId],
    ) -> Option<()> {
        let removed = original.into_iter().filter(|id| !globals.contains(id));
        let mut pending = removed.map(|id| (id, 0)).collect::<Vec<_>>();
        let mut seen = FxHashSet::default();
        let mut expressions = ExpressionReachability::default();
        let mut visit = |storage: &Storage, root, pending: &mut Vec<_>| {
            expressions.visit(storage, [root], |kind| {
                if let ExpressionKind::Global { global } = kind
                    && !globals.contains(&global.id)
                {
                    pending.push((global.id, 0));
                }
            });
        };

        while let Some((id, arity)) = pending.pop() {
            if !seen.insert((id, arity)) {
                continue;
            }

            let (declaration, module) = self.definitions.resolve(self.context, id)?;
            let storage = module.map_or(&self.context.builder.storage, |module| &module.storage);
            let root = match declaration.kind {
                DeclarationKind::Value(root) => root,
                _ if arity == 0 => continue,
                DeclarationKind::Foreign { .. } => {
                    let name = &declaration.global.item_name;
                    let result = self.context.queries.foreign_binding(file(id), name);
                    let binding =
                        result.map_err(|error| self.definitions.error = Some(error)).ok()?;
                    if binding.stable && arity <= binding.pure_prefix {
                        continue;
                    }
                    return None;
                }
                _ => return None,
            };

            if declaration.recursive_group.is_some() && !is_abstraction(storage, root) {
                return None;
            }

            let mut values = vec![applied_body(storage, root, arity)?];
            while let Some(value) = values.pop() {
                match &storage[value].kind {
                    ExpressionKind::Abstraction { .. }
                    | ExpressionKind::UncurriedAbstraction { .. }
                    | ExpressionKind::Global { .. }
                    | ExpressionKind::SynthesizedEvidence { .. }
                    | ExpressionKind::TrivialEvidence
                    | ExpressionKind::Literal { .. }
                    | ExpressionKind::Constructor { .. } => (),
                    ExpressionKind::Array { elements }
                    | ExpressionKind::Construct { arguments: elements, .. } => {
                        values.extend(elements.iter().copied());
                    }
                    ExpressionKind::Record { fields } => {
                        values.extend(fields.iter().map(|field| field.expression));
                    }
                    ExpressionKind::Project { record, field }
                        if matches!(field.identity, FieldIdentity::Member(..))
                            && matches!(storage[*record].kind, ExpressionKind::Local { .. }) => {}
                    ExpressionKind::Application { .. } if arity == 0 => {
                        let (head, arguments, _) = call(storage, value)?;
                        let ExpressionKind::Global { global } = &storage[head].kind else {
                            return None;
                        };

                        pending.push((global.id, arguments.len()));
                        values.extend(arguments.iter().copied());
                    }
                    _ => return None,
                }
            }

            visit(storage, root, &mut pending);
        }

        Some(())
    }

    fn exclusive_use(
        &self,
        root: ExpressionId,
        target: GlobalId,
        method: Option<GlobalId>,
    ) -> bool {
        let storage = &self.context.builder.storage;
        let roots =
            self.definitions.local.iter().filter_map(|declaration| match declaration.kind {
                DeclarationKind::Value(id) => Some(id),
                _ => None,
            });

        let mut pending = roots.collect::<Vec<_>>();
        let mut seen = FxHashSet::default();
        while let Some(id) = pending.pop() {
            if id == root || !seen.insert(id) {
                continue;
            }

            match &storage[id].kind {
                ExpressionKind::Global { global }
                    if global.id == target || Some(global.id) == method =>
                {
                    return false;
                }
                ExpressionKind::Application { function, arguments, .. }
                    if let ExpressionKind::Global { global } = &storage[*function].kind
                        && Some(global.id) == method =>
                {
                    pending.extend(arguments.iter().copied());
                }
                kind => for_each_expression_child(kind, |child| pending.push(child)),
            }
        }

        true
    }
}

fn applied_body(
    storage: &Storage,
    mut value: ExpressionId,
    mut arity: usize,
) -> Option<ExpressionId> {
    while arity > 0 {
        let ExpressionKind::Abstraction { parameters, body, .. } = &storage[value].kind else {
            return None;
        };

        let irrefutable = parameters.iter().take(arity).all(|&parameter| {
            matches!(unnamed(storage, parameter), PatternKind::Variable(_) | PatternKind::Wildcard)
        });
        if !irrefutable {
            return None;
        }
        if arity < parameters.len() {
            break;
        }

        arity -= parameters.len();
        value = *body;
    }

    Some(value)
}
