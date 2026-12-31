use building_types::QueryResult;
use functional::tree::{
    Binding, DeclarationKind, ExpressionId, ExpressionKind, FieldIdentity, GlobalId, Module,
    PatternKind, Storage,
};
use rustc_hash::FxHashSet;

use super::global_file;
use super::inline::{is_abstraction, pattern_can_inline};
use crate::ExternalQueries;

pub fn pure_partials<Q>(
    queries: &Q,
    module: &Module,
    lazy: &FxHashSet<GlobalId>,
    direct: &FxHashSet<GlobalId>,
    partials: &mut FxHashSet<ExpressionId>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    for declaration in &*module.declarations {
        let DeclarationKind::Value(root) = declaration.kind else { continue };
        let id = declaration.global.id;
        if declaration.recursive_group.is_some() || lazy.contains(&id) || direct.contains(&id) {
            continue;
        }

        inert(queries, module, lazy, partials, &[], root)?;
    }

    Ok(())
}

pub fn inert<Q>(
    queries: &Q,
    module: &Module,
    unavailable: &FxHashSet<GlobalId>,
    partials: &mut FxHashSet<ExpressionId>,
    locals: &[Binding],
    expression: ExpressionId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    match &module.storage[expression].kind {
        ExpressionKind::Global { global } => return Ok(!unavailable.contains(&global.id)),
        ExpressionKind::Local { parameter } => {
            return Ok(locals.iter().any(|binding| binding.parameter.id == parameter.id));
        }
        ExpressionKind::Literal { .. }
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Abstraction { .. }
        | ExpressionKind::UncurriedAbstraction { .. }
        | ExpressionKind::SynthesizedEvidence { .. }
        | ExpressionKind::TrivialEvidence => return Ok(true),
        ExpressionKind::Construct { arguments, .. } => return Ok(arguments.is_empty()),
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
                if *recursive && !is_abstraction(&module.storage[binding.expression].kind) {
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
        ExpressionKind::UncurriedApplication { function, arguments, .. } => {
            if !inert_factory(queries, module, *function, arguments.len())? {
                return Ok(false);
            }

            for &argument in arguments.iter() {
                if !inert(queries, module, unavailable, partials, locals, argument)? {
                    return Ok(false);
                }
            }
        }
        ExpressionKind::Application { .. } => {
            let mut head = expression;
            let mut count = 0;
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

            if pure_prefix(queries, module, head, 0)? < count
                && !inert_evidence(queries, module, expression)?
            {
                return Ok(false);
            }
        }
        _ => return Ok(false),
    }

    partials.insert(expression);
    Ok(true)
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

    Ok(forwarded && pure_prefix(queries, module, *function, 0)? >= arguments.len())
}

fn member_selection(
    storage: &Storage,
    expression: ExpressionId,
) -> Option<(FieldIdentity, ExpressionId)> {
    let ExpressionKind::Application { function, arguments, synthetic: true } =
        &storage[expression].kind
    else {
        return None;
    };
    let ExpressionKind::Global { global } = &storage[*function].kind else { return None };
    let GlobalId::Term(file, term) = global.id else { return None };
    let &[dictionary] = arguments.as_ref() else { return None };

    Some((FieldIdentity::Member(file, term), dictionary))
}

fn inert_evidence<Q>(queries: &Q, module: &Module, expression: ExpressionId) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    if let Some((member, dictionary)) = member_selection(&module.storage, expression) {
        return Ok(member_prefix(queries, module, dictionary, &member, 0, 0)?.is_some());
    }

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

    for field in fields.iter() {
        let kind = &storage[field.expression].kind;
        if is_abstraction(kind) {
            continue;
        }

        let (selection, applied) =
            if let ExpressionKind::Application { function, arguments, .. } = kind
                && !arguments.is_empty()
                && arguments.iter().all(|&id| simple_argument(&storage[id].kind))
            {
                (*function, arguments.len())
            } else {
                (field.expression, 0)
            };

        let Some((member, dictionary)) = member_selection(storage, selection) else {
            return Ok(false);
        };
        let ExpressionKind::Local { parameter } = &storage[dictionary].kind else {
            return Ok(false);
        };

        let supplied = parameters.iter().zip(arguments.iter()).find(|&(&pattern, _)| {
            matches!(&storage[pattern].kind, PatternKind::Variable(p) if p.id == parameter.id)
        });
        let Some((_, &argument)) = supplied else { return Ok(false) };

        let prefix = member_prefix(queries, module, argument, &member, 0, 0)?;
        if prefix.is_none_or(|prefix| prefix < applied) {
            return Ok(false);
        }
    }

    Ok(true)
}

fn member_prefix<Q>(
    queries: &Q,
    module: &Module,
    dictionary: ExpressionId,
    member: &FieldIdentity,
    applied: usize,
    depth: usize,
) -> QueryResult<Option<usize>>
where
    Q: ExternalQueries,
{
    if depth >= 32 {
        return Ok(None);
    }

    match &module.storage[dictionary].kind {
        ExpressionKind::Global { global } => {
            let Ok(owner) = queries.functional(global_file(global.id))? else {
                return Ok(None);
            };
            let Some(declaration) = owner.declarations.iter().find(|d| d.global.id == global.id)
            else {
                return Ok(None);
            };
            let DeclarationKind::Value(root) = declaration.kind else { return Ok(None) };
            member_prefix(queries, &owner, root, member, applied, depth + 1)
        }
        ExpressionKind::Application { function, arguments, .. } if !arguments.is_empty() => {
            member_prefix(queries, module, *function, member, applied + arguments.len(), depth + 1)
        }
        ExpressionKind::UncurriedApplication { function, arguments, .. } => {
            let Some(body) = factory_body(module, *function, arguments.len()) else {
                return Ok(None);
            };
            member_prefix(queries, module, body, member, applied, depth + 1)
        }
        ExpressionKind::Abstraction { parameters, body, .. }
            if parameters.len() == applied && applied > 0 =>
        {
            member_prefix(queries, module, *body, member, 0, depth + 1)
        }
        ExpressionKind::Record { fields } if applied == 0 => {
            let Some(field) = fields.iter().find(|f| f.field.identity == *member) else {
                return Ok(None);
            };
            Ok(Some(pure_prefix(queries, module, field.expression, depth + 1)?))
        }
        _ => Ok(None),
    }
}

fn simple_argument(kind: &ExpressionKind) -> bool {
    match kind {
        ExpressionKind::Literal { .. } | ExpressionKind::TrivialEvidence => true,
        ExpressionKind::Construct { arguments, .. } => arguments.is_empty(),
        _ => false,
    }
}

fn pure_prefix<Q>(
    queries: &Q,
    module: &Module,
    expression: ExpressionId,
    depth: usize,
) -> QueryResult<usize>
where
    Q: ExternalQueries,
{
    if depth >= 32 {
        return Ok(0);
    }

    match &module.storage[expression].kind {
        ExpressionKind::Global { global } | ExpressionKind::Constructor { global } => {
            let file = global_file(global.id);
            let imported;
            let owner = if file == module.file_id {
                module
            } else {
                let Ok(source) = queries.functional(file)? else { return Ok(0) };
                imported = source;
                &imported
            };
            let Some(declaration) =
                owner.declarations.iter().find(|declaration| declaration.global.id == global.id)
            else {
                return Ok(0);
            };

            match declaration.kind {
                DeclarationKind::Foreign { .. } => {
                    queries.foreign_pure_prefix(file, &global.item_name)
                }
                DeclarationKind::Value(value) => pure_prefix(queries, owner, value, depth + 1),
                DeclarationKind::Constructor { arity, .. } => Ok(arity.saturating_sub(1)),
            }
        }
        ExpressionKind::Application { function, arguments, .. } if !arguments.is_empty() => {
            let prefix = pure_prefix(queries, module, *function, depth + 1)?;
            Ok(prefix.saturating_sub(arguments.len()))
        }
        ExpressionKind::Abstraction { parameters, body, .. } => {
            for (index, &parameter) in parameters.iter().enumerate() {
                if !pattern_can_inline(&module.storage, parameter) {
                    return Ok(index);
                }
            }

            let mut result = *body;
            if let ExpressionKind::Let { bindings, body, .. } = &module.storage[result].kind
                && let [binding] = &**bindings
            {
                let local = |id: ExpressionId| {
                    matches!(
                        &module.storage[id].kind,
                        ExpressionKind::Local { parameter } if parameter.id == binding.parameter.id
                    )
                };
                let simple = |id: ExpressionId| simple_argument(&module.storage[id].kind);

                if local(*body) {
                    result = binding.expression;
                } else if let ExpressionKind::Application { function, arguments, .. } =
                    &module.storage[*body].kind
                    && local(*function)
                    && !arguments.is_empty()
                    && arguments.iter().copied().all(simple)
                    && let ExpressionKind::Abstraction { .. } =
                        module.storage[binding.expression].kind
                {
                    let prefix = pure_prefix(queries, module, binding.expression, depth + 1)?;
                    if prefix >= arguments.len() {
                        return Ok(parameters.len() + prefix - arguments.len());
                    }
                } else if let ExpressionKind::Application { function, arguments, .. } =
                    &module.storage[binding.expression].kind
                    && let ExpressionKind::Global { global } = &module.storage[*function].kind
                    && global_file(global.id) != module.file_id
                    && !arguments.is_empty()
                    && arguments.iter().copied().all(simple)
                    && pure_prefix(queries, module, *function, depth + 1)? >= arguments.len()
                {
                    result = *body;
                }
            }

            match &module.storage[result].kind {
                ExpressionKind::Abstraction { .. }
                | ExpressionKind::UncurriedAbstraction { .. } => {
                    Ok(parameters.len() + pure_prefix(queries, module, result, depth + 1)?)
                }
                ExpressionKind::Record { fields }
                    if fields.iter().all(|field| {
                        matches!(
                            module.storage[field.expression].kind,
                            ExpressionKind::Abstraction { .. }
                                | ExpressionKind::UncurriedAbstraction { .. }
                                | ExpressionKind::Literal { .. }
                                | ExpressionKind::TrivialEvidence
                        )
                    }) =>
                {
                    Ok(parameters.len())
                }
                _ => Ok(parameters.len().saturating_sub(1)),
            }
        }
        _ => Ok(0),
    }
}
