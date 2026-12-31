use building_types::QueryResult;
use functional::tree::{
    DeclarationKind, ExpressionId, ExpressionKind, FieldIdentity, GlobalId, Module, PatternKind,
};
use rustc_hash::FxHashSet;

use super::global_file;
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

        match &module.storage[root].kind {
            ExpressionKind::Application { .. } => {
                inert(queries, module, lazy, partials, root)?;
            }
            ExpressionKind::Record { fields } => {
                for field in fields.iter() {
                    inert(queries, module, lazy, partials, field.expression)?;
                }
            }
            _ => (),
        }
    }

    Ok(())
}

pub fn inert<Q>(
    queries: &Q,
    module: &Module,
    unavailable: &FxHashSet<GlobalId>,
    partials: &mut FxHashSet<ExpressionId>,
    expression: ExpressionId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    match &module.storage[expression].kind {
        ExpressionKind::Global { global } => Ok(!unavailable.contains(&global.id)),
        ExpressionKind::Literal { .. }
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Abstraction { .. }
        | ExpressionKind::UncurriedAbstraction { .. }
        | ExpressionKind::TrivialEvidence => Ok(true),
        ExpressionKind::Construct { arguments, .. } => Ok(arguments.is_empty()),
        ExpressionKind::Application { function, arguments, synthetic } => {
            if *synthetic
                && let [argument] = arguments.as_ref()
                && let ExpressionKind::Global { global: instance } = &module.storage[*argument].kind
                && matches!(instance.id, GlobalId::Instance(_))
                && !unavailable.contains(&instance.id)
                && let ExpressionKind::Global { global: selector } = &module.storage[*function].kind
                && !unavailable.contains(&selector.id)
                && let GlobalId::Term(file, term) = selector.id
                && has_member(queries, module, instance.id, &FieldIdentity::Member(file, term), 0)?
            {
                partials.insert(expression);
                return Ok(true);
            }

            let mut head = expression;
            let mut count = 0;
            while let ExpressionKind::Application { function, arguments, .. } =
                &module.storage[head].kind
            {
                if arguments.is_empty() {
                    return Ok(false);
                }
                for &argument in &**arguments {
                    if !inert(queries, module, unavailable, partials, argument)? {
                        return Ok(false);
                    }
                }
                count += arguments.len();
                head = *function;
            }

            if !inert(queries, module, unavailable, partials, head)?
                || pure_prefix(queries, module, head, 0)? < count
            {
                return Ok(false);
            }

            partials.insert(expression);
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn has_member<Q>(
    queries: &Q,
    module: &Module,
    instance: GlobalId,
    member: &FieldIdentity,
    depth: usize,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    if depth >= 32 {
        return Ok(false);
    }

    let file = global_file(instance);
    if file != module.file_id {
        let Ok(owner) = queries.functional(file)? else { return Ok(false) };
        return has_member(queries, &owner, instance, member, depth + 1);
    }

    let Some(declaration) =
        module.declarations.iter().find(|declaration| declaration.global.id == instance)
    else {
        return Ok(false);
    };
    let DeclarationKind::Value(root) = declaration.kind else { return Ok(false) };

    match &module.storage[root].kind {
        ExpressionKind::Record { fields } => {
            Ok(fields.iter().any(|field| field.field.identity == *member))
        }
        ExpressionKind::Global { global } if matches!(global.id, GlobalId::Instance(_)) => {
            has_member(queries, module, global.id, member, depth + 1)
        }
        _ => Ok(false),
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
        ExpressionKind::Global { global } => {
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
                if !matches!(
                    module.storage[parameter].kind,
                    PatternKind::Variable(_) | PatternKind::Wildcard
                ) {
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
                let simple = |id: ExpressionId| match &module.storage[id].kind {
                    ExpressionKind::Literal { .. } | ExpressionKind::TrivialEvidence => true,
                    ExpressionKind::Construct { arguments, .. } => arguments.is_empty(),
                    _ => false,
                };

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
