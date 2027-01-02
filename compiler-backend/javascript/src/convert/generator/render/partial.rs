use building_types::QueryResult;
use functional::tree::{
    Binding, Declaration, DeclarationKind, EffectExpression, ExpressionId, ExpressionKind,
    FieldIdentity, GlobalId, Module, PatternId, PatternKind, Storage,
};
use rustc_hash::FxHashSet;

use crate::ExternalQueries;
use crate::convert::generator::render::global_file;
use crate::convert::generator::render::inline::{is_abstraction, pattern_can_inline};

#[derive(Clone, Copy)]
pub struct Unavailable<'a> {
    pub direct: &'a FxHashSet<GlobalId>,
    pub through_call: &'a FxHashSet<GlobalId>,
}

pub fn pure_partials<Q>(
    queries: &Q,
    module: &Module,
    declarations: &[(&Declaration, bool)],
    lazy: &FxHashSet<GlobalId>,
    direct: &FxHashSet<GlobalId>,
    partials: &mut FxHashSet<ExpressionId>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let pending = declarations.iter().filter_map(|(declaration, _)| {
        let DeclarationKind::Value(root) = declaration.kind else { return None };
        (!is_abstraction(&module.storage[root].kind)).then_some(declaration.global.id)
    });
    let mut pending = pending.collect::<FxHashSet<_>>();

    for &(declaration, cyclic) in declarations {
        let DeclarationKind::Value(root) = declaration.kind else { continue };
        let id = declaration.global.id;
        if cyclic || lazy.contains(&id) {
            continue;
        }

        if declaration.recursive_group.is_none() && !direct.contains(&id) {
            let unavailable = Unavailable { direct: &pending, through_call: &pending };
            inert(queries, module, unavailable, partials, &[], root)?;
        }

        pending.remove(&id);
    }

    Ok(())
}

pub fn inert<Q>(
    queries: &Q,
    module: &Module,
    unavailable: Unavailable<'_>,
    partials: &mut FxHashSet<ExpressionId>,
    locals: &[Binding],
    expression: ExpressionId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    match &module.storage[expression].kind {
        ExpressionKind::Global { global } => return Ok(!unavailable.direct.contains(&global.id)),
        ExpressionKind::Local { parameter } => {
            return Ok(locals.iter().any(|binding| binding.parameter.id == parameter.id));
        }
        ExpressionKind::Literal { .. }
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Abstraction { .. }
        | ExpressionKind::UncurriedAbstraction { .. }
        | ExpressionKind::SynthesizedEvidence { .. }
        | ExpressionKind::TrivialEvidence => return Ok(true),
        ExpressionKind::Array { elements: arguments }
        | ExpressionKind::Construct { arguments, .. }
        | ExpressionKind::UncurriedApplication { arguments, .. } => {
            if let ExpressionKind::UncurriedApplication { function, .. } =
                &module.storage[expression].kind
                && !inert_factory(
                    queries,
                    module,
                    unavailable.through_call,
                    *function,
                    arguments.len(),
                )?
            {
                return Ok(false);
            }

            for &argument in arguments.iter() {
                if !inert(queries, module, unavailable, partials, locals, argument)? {
                    return Ok(false);
                }
            }
        }
        ExpressionKind::Record { fields } => {
            let mut pure = true;
            for field in fields.iter() {
                pure &= inert(queries, module, unavailable, partials, locals, field.expression)?;
            }

            if !pure {
                return Ok(false);
            }
        }
        ExpressionKind::Let { recursive, bindings, body } => {
            for binding in bindings.iter() {
                if *recursive && !inert_recursive_binding(&module.storage, binding.expression) {
                    return Ok(false);
                }

                if !inert(queries, module, unavailable, partials, locals, binding.expression)? {
                    return Ok(false);
                }
            }

            if !inert(queries, module, unavailable, partials, bindings, *body)? {
                return Ok(false);
            }
        }
        ExpressionKind::Effect {
            effect: EffectExpression::UncurriedApplication { function, arguments },
        } => {
            for &capture in std::iter::once(function).chain(arguments.iter()) {
                if !inert(queries, module, unavailable, partials, locals, capture)? {
                    return Ok(false);
                }
            }
        }
        ExpressionKind::Application { .. } => {
            let mut head = expression;
            let mut count = 0;
            let mut proof = Prefix::new(queries, unavailable.through_call);
            while let ExpressionKind::Application { function, arguments, .. } =
                &module.storage[head].kind
            {
                if arguments.is_empty() {
                    return Ok(false);
                }
                for &argument in &**arguments {
                    if !inert(queries, module, unavailable, partials, locals, argument)? {
                        return Ok(false);
                    }
                }

                if let Some(prefix) = proof.selection(module, head, None)? {
                    if prefix < count {
                        return Ok(false);
                    }

                    partials.insert(expression);
                    return Ok(true);
                }

                count += arguments.len();
                head = *function;
            }

            if let ExpressionKind::Local { parameter } = &module.storage[head].kind {
                let Some(binding) = locals.iter().find(|b| b.parameter.id == parameter.id) else {
                    return Ok(false);
                };
                head = binding.expression;
            } else if !inert(queries, module, unavailable, partials, locals, head)? {
                return Ok(false);
            }

            if proof.function(module, head)? < count
                && !inert_evidence(queries, module, unavailable.through_call, expression)?
            {
                return Ok(false);
            }
        }
        _ => return Ok(false),
    }

    partials.insert(expression);
    Ok(true)
}

fn inert_recursive_binding(storage: &Storage, expression: ExpressionId) -> bool {
    match &storage[expression].kind {
        ExpressionKind::Record { fields } => fields.iter().all(|field| {
            let kind = &storage[field.expression].kind;
            is_abstraction(kind)
                || matches!(kind, ExpressionKind::Literal { .. } | ExpressionKind::TrivialEvidence)
        }),
        kind => is_abstraction(kind),
    }
}

fn factory_body(module: &Module, function: ExpressionId, arity: usize) -> Option<ExpressionId> {
    let storage = &module.storage;
    let ExpressionKind::Global { global } = &storage[function].kind else { return None };
    let declaration = module.declarations.iter().find(|d| d.global.id == global.id)?;
    let DeclarationKind::Value(value) = declaration.kind else { return None };
    let ExpressionKind::UncurriedAbstraction { parameters, body } = &storage[value].kind else {
        return None;
    };
    if parameters.len() != arity
        || !parameters.iter().all(|&id| matches!(storage[id].kind, PatternKind::Variable(_)))
    {
        return None;
    }

    Some(*body)
}

fn inert_factory<Q>(
    queries: &Q,
    module: &Module,
    unavailable: &FxHashSet<GlobalId>,
    function: ExpressionId,
    arity: usize,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let storage = &module.storage;
    let Some(body) = factory_body(module, function, arity) else { return Ok(false) };
    let ExpressionKind::Application { function, arguments, .. } = &storage[body].kind else {
        return Ok(false);
    };
    let ExpressionKind::Global { global } = &storage[*function].kind else { return Ok(false) };
    if global_file(global.id) == module.file_id || arguments.is_empty() {
        return Ok(false);
    }

    let forwarded = arguments.iter().all(|&argument| match &storage[argument].kind {
        ExpressionKind::Local { .. } | ExpressionKind::TrivialEvidence => true,
        ExpressionKind::Record { fields } => {
            fields.iter().all(|field| is_abstraction(&storage[field.expression].kind))
        }
        _ => false,
    });

    Ok(forwarded
        && Prefix::new(queries, unavailable).function(module, *function)? >= arguments.len())
}

fn member_selection(
    storage: &Storage,
    expression: ExpressionId,
) -> Option<(FieldIdentity, ExpressionId)> {
    match &storage[expression].kind {
        ExpressionKind::Project { record, field }
            if matches!(field.identity, FieldIdentity::Member(..)) =>
        {
            Some((field.identity.clone(), *record))
        }
        ExpressionKind::Application { function, arguments, synthetic: true } => {
            let ExpressionKind::Global { global } = &storage[*function].kind else { return None };
            let GlobalId::Term(file, term) = global.id else { return None };
            let &[dictionary] = arguments.as_ref() else { return None };

            Some((FieldIdentity::Member(file, term), dictionary))
        }
        _ => None,
    }
}

fn inert_evidence<Q>(
    queries: &Q,
    module: &Module,
    unavailable: &FxHashSet<GlobalId>,
    expression: ExpressionId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let ExpressionKind::Application { function, arguments, synthetic: true } =
        &module.storage[expression].kind
    else {
        return Ok(false);
    };
    let ExpressionKind::Global { global } = &module.storage[*function].kind else {
        return Ok(false);
    };
    let GlobalId::Instance(_) = global.id else { return Ok(false) };

    let Ok(owner) = queries.functional(global_file(global.id))? else {
        return Ok(false);
    };
    let Some(declaration) = owner.declarations.iter().find(|d| d.global.id == global.id) else {
        return Ok(false);
    };
    let DeclarationKind::Value(root) = declaration.kind else { return Ok(false) };

    let storage = &owner.storage;
    let ExpressionKind::Abstraction { parameters, body, implicit: true } = &storage[root].kind
    else {
        return Ok(false);
    };
    if parameters.len() != arguments.len()
        || !parameters.iter().all(|&id| matches!(storage[id].kind, PatternKind::Variable(_)))
    {
        return Ok(false);
    }

    let ExpressionKind::Record { fields } = &storage[*body].kind else {
        return Ok(false);
    };

    let supplied = Evidence { module, parameters, arguments };
    for field in fields.iter() {
        let mut proof = Prefix::new(queries, unavailable);
        if !proof.operand(&owner, field.expression, &[], Some(&supplied))? {
            return Ok(false);
        }
    }

    Ok(true)
}

struct Evidence<'a> {
    module: &'a Module,
    parameters: &'a [PatternId],
    arguments: &'a [ExpressionId],
}

struct Prefix<'a, Q> {
    queries: &'a Q,
    unavailable: &'a FxHashSet<GlobalId>,
    remaining: usize,
}

impl<'a, Q> Prefix<'a, Q>
where
    Q: ExternalQueries,
{
    fn new(queries: &'a Q, unavailable: &'a FxHashSet<GlobalId>) -> Prefix<'a, Q> {
        Prefix { queries, unavailable, remaining: 64 }
    }

    fn selection(
        &mut self,
        module: &Module,
        expression: ExpressionId,
        supplied: Option<&Evidence<'_>>,
    ) -> QueryResult<Option<usize>> {
        let storage = &module.storage;
        let Some((member, dictionary)) = member_selection(storage, expression) else {
            return Ok(None);
        };

        let ExpressionKind::Local { parameter } = &storage[dictionary].kind else {
            return self.member(module, dictionary, &member, 0);
        };
        let Some(evidence) = supplied else { return Ok(None) };

        let mut pairs = evidence.parameters.iter().zip(evidence.arguments);
        let argument = pairs.find(|&(&pattern, _)| {
            matches!(&storage[pattern].kind, PatternKind::Variable(p) if p.id == parameter.id)
        });
        let Some((_, &argument)) = argument else { return Ok(None) };

        self.member(evidence.module, argument, &member, 0)
    }

    fn member(
        &mut self,
        module: &Module,
        dictionary: ExpressionId,
        member: &FieldIdentity,
        applied: usize,
    ) -> QueryResult<Option<usize>> {
        if self.remaining == 0 {
            return Ok(None);
        }
        self.remaining -= 1;

        match &module.storage[dictionary].kind {
            ExpressionKind::Global { global } => {
                let Ok(owner) = self.queries.functional(global_file(global.id))? else {
                    return Ok(None);
                };
                let Some(declaration) =
                    owner.declarations.iter().find(|d| d.global.id == global.id)
                else {
                    return Ok(None);
                };
                let DeclarationKind::Value(root) = declaration.kind else { return Ok(None) };
                self.member(&owner, root, member, applied)
            }
            ExpressionKind::Application { function, arguments, .. } if !arguments.is_empty() => {
                self.member(module, *function, member, applied + arguments.len())
            }
            ExpressionKind::UncurriedApplication { function, arguments, .. } => {
                let Some(body) = factory_body(module, *function, arguments.len()) else {
                    return Ok(None);
                };
                self.member(module, body, member, applied)
            }
            ExpressionKind::Let { recursive: false, bindings, body } => {
                let ExpressionKind::Local { parameter } = &module.storage[*body].kind else {
                    return Ok(None);
                };
                let Some(binding) = bindings.iter().find(|b| b.parameter.id == parameter.id) else {
                    return Ok(None);
                };

                self.member(module, binding.expression, member, applied)
            }
            ExpressionKind::Abstraction { parameters, body, .. }
                if parameters.len() == applied && applied > 0 =>
            {
                self.member(module, *body, member, 0)
            }
            ExpressionKind::Record { fields } if applied == 0 => {
                let Some(field) = fields.iter().find(|f| f.field.identity == *member) else {
                    return Ok(None);
                };
                Ok(Some(self.function(module, field.expression)?))
            }
            _ => Ok(None),
        }
    }

    fn function(&mut self, module: &Module, expression: ExpressionId) -> QueryResult<usize> {
        if self.remaining == 0 {
            return Ok(0);
        }
        self.remaining -= 1;

        match &module.storage[expression].kind {
            ExpressionKind::Global { global } | ExpressionKind::Constructor { global } => {
                let file = global_file(global.id);
                let imported;
                let owner = if file == module.file_id {
                    module
                } else {
                    let Ok(source) = self.queries.functional(file)? else { return Ok(0) };
                    imported = source;
                    &imported
                };
                let Some(declaration) = owner
                    .declarations
                    .iter()
                    .find(|declaration| declaration.global.id == global.id)
                else {
                    return Ok(0);
                };

                match declaration.kind {
                    DeclarationKind::Foreign { .. } => {
                        self.queries.foreign_pure_prefix(file, &global.item_name)
                    }
                    DeclarationKind::Value(value) => self.function(owner, value),
                    DeclarationKind::Constructor { arity, .. } => Ok(arity.saturating_sub(1)),
                }
            }
            ExpressionKind::Application { function, arguments, .. } if !arguments.is_empty() => {
                if let Some(prefix) = self.selection(module, expression, None)? {
                    return Ok(prefix);
                }

                let prefix = self.function(module, *function)?;
                Ok(prefix.saturating_sub(arguments.len()))
            }
            ExpressionKind::Project { .. } => {
                Ok(self.selection(module, expression, None)?.unwrap_or(0))
            }
            ExpressionKind::Abstraction { parameters, body, .. } => {
                for (index, &parameter) in parameters.iter().enumerate() {
                    if !pattern_can_inline(&module.storage, parameter) {
                        return Ok(index);
                    }
                }

                match self.result(module, *body, &[], None)? {
                    Some(prefix) => Ok(parameters.len() + prefix),
                    None => Ok(parameters.len().saturating_sub(1)),
                }
            }
            _ => Ok(0),
        }
    }

    fn operand(
        &mut self,
        module: &Module,
        expression: ExpressionId,
        locals: &[Binding],
        supplied: Option<&Evidence<'_>>,
    ) -> QueryResult<bool> {
        match &module.storage[expression].kind {
            ExpressionKind::Global { global } => Ok(!self.unavailable.contains(&global.id)),
            ExpressionKind::Literal { .. }
            | ExpressionKind::TrivialEvidence
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Local { .. } => Ok(true),
            _ => Ok(self.result(module, expression, locals, supplied)?.is_some()),
        }
    }

    fn result(
        &mut self,
        module: &Module,
        expression: ExpressionId,
        locals: &[Binding],
        supplied: Option<&Evidence<'_>>,
    ) -> QueryResult<Option<usize>> {
        if self.remaining == 0 {
            return Ok(None);
        }
        self.remaining -= 1;

        let storage = &module.storage;
        match &storage[expression].kind {
            ExpressionKind::Abstraction { .. } | ExpressionKind::UncurriedAbstraction { .. } => {
                Ok(Some(self.function(module, expression)?))
            }
            ExpressionKind::Local { parameter } => {
                let Some(binding) = locals.iter().find(|b| b.parameter.id == parameter.id) else {
                    return Ok(Some(0));
                };
                Ok(Some(self.function(module, binding.expression)?))
            }
            ExpressionKind::Global { global } if !self.unavailable.contains(&global.id) => {
                Ok(Some(self.function(module, expression)?))
            }
            ExpressionKind::Literal { .. }
            | ExpressionKind::TrivialEvidence
            | ExpressionKind::Constructor { .. } => Ok(Some(0)),
            ExpressionKind::Array { elements: arguments }
            | ExpressionKind::Construct { arguments, .. } => {
                for &argument in arguments.iter() {
                    if !self.operand(module, argument, locals, supplied)? {
                        return Ok(None);
                    }
                }

                Ok(Some(0))
            }
            ExpressionKind::Record { fields } => {
                for field in fields.iter() {
                    if !self.operand(module, field.expression, locals, supplied)? {
                        return Ok(None);
                    }
                }

                Ok(Some(0))
            }
            ExpressionKind::Let { recursive, bindings, body } => {
                for binding in bindings.iter() {
                    if *recursive && !inert_recursive_binding(storage, binding.expression) {
                        return Ok(None);
                    }

                    if !self.operand(module, binding.expression, locals, supplied)? {
                        return Ok(None);
                    }
                }

                self.result(module, *body, bindings, supplied)
            }
            ExpressionKind::Application { function, arguments, .. } if !arguments.is_empty() => {
                for &argument in arguments.iter() {
                    if !self.operand(module, argument, locals, supplied)? {
                        return Ok(None);
                    }
                }

                if let Some(prefix) = self.selection(module, expression, supplied)? {
                    return Ok(Some(prefix));
                }

                let Some(prefix) = self.result(module, *function, locals, supplied)? else {
                    return Ok(None);
                };

                Ok(prefix.checked_sub(arguments.len()))
            }
            ExpressionKind::Project { record, .. } => {
                if !self.operand(module, *record, locals, supplied)? {
                    return Ok(None);
                }

                let prefix = self.selection(module, expression, supplied)?;
                Ok(Some(prefix.unwrap_or(0)))
            }
            _ => Ok(None),
        }
    }
}
