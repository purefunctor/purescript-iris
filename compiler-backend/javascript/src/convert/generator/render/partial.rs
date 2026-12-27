use building_types::QueryResult;
use functional::tree::{
    DeclarationKind, ExpressionId, ExpressionKind, GlobalId, Module, PatternKind,
};
use rustc_hash::FxHashSet;

use super::global_file;
use crate::ExternalQueries;

pub(super) fn pure_partials<Q>(
    queries: &Q,
    module: &Module,
    lazy: &FxHashSet<GlobalId>,
) -> QueryResult<FxHashSet<ExpressionId>>
where
    Q: ExternalQueries,
{
    let mut partials = FxHashSet::default();
    for declaration in &*module.declarations {
        let DeclarationKind::Value(root) = declaration.kind else { continue };
        if declaration.recursive_group.is_some() || lazy.contains(&declaration.global.id) {
            continue;
        }

        match &module.storage[root].kind {
            ExpressionKind::Application { synthetic: false, .. } => {
                inert(queries, module, lazy, &mut partials, root)?;
            }
            ExpressionKind::Record { fields } => {
                for field in fields.iter() {
                    inert(queries, module, lazy, &mut partials, field.expression)?;
                }
            }
            _ => (),
        }
    }

    Ok(partials)
}

fn inert<Q>(
    queries: &Q,
    module: &Module,
    lazy: &FxHashSet<GlobalId>,
    partials: &mut FxHashSet<ExpressionId>,
    expression: ExpressionId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    match &module.storage[expression].kind {
        ExpressionKind::Global { global } => Ok(!lazy.contains(&global.id)),
        ExpressionKind::Literal { .. }
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Abstraction { .. }
        | ExpressionKind::UncurriedAbstraction { .. }
        | ExpressionKind::TrivialEvidence => Ok(true),
        ExpressionKind::Construct { arguments, .. } => Ok(arguments.is_empty()),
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
                    if !inert(queries, module, lazy, partials, argument)? {
                        return Ok(false);
                    }
                }
                count += arguments.len();
                head = *function;
            }

            if !inert(queries, module, lazy, partials, head)?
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
            let Some(declaration) = owner.declarations.iter().find(|d| d.global.id == global.id)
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
                && let ExpressionKind::Local { parameter } = &module.storage[*body].kind
                && parameter.id == binding.parameter.id
            {
                result = binding.expression;
            }

            match module.storage[result].kind {
                ExpressionKind::Abstraction { .. }
                | ExpressionKind::UncurriedAbstraction { .. } => {
                    Ok(parameters.len() + pure_prefix(queries, module, result, depth + 1)?)
                }
                _ => Ok(parameters.len().saturating_sub(1)),
            }
        }
        _ => Ok(0),
    }
}
