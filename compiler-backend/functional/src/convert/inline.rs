use std::borrow::Cow;
use std::sync::Arc;

use files::FileId;
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::format_smolstr;

use crate::optimize::{for_each_expression_child, local_uses, reachable_expressions};
use crate::tree::{
    BinaryOperator, Declaration, DeclarationKind, Expression, ExpressionId, ExpressionKind, Field,
    FieldIdentity, Global, GlobalId, InstanceIdentity, Literal, Module, PatternKind, RecordField,
    Representation, Storage, SynthesizedEvidence,
};

use super::{Context, ConversionResult};

#[derive(Debug, PartialEq, Eq)]
enum Body {
    Identity,
    Selector(Field),
    Binary(BinaryOperator, Literal),
    Constant(Global, Option<Literal>),
    Curried,
    Closed(Global),
    SharedAlias,
    Delayed,
    MemberAlias(FileId, indexing::TermItemId),
    Dictionary(Option<GlobalId>),
    PartialMember(usize, GlobalId),
}

#[derive(PartialEq, Eq, Hash)]
enum Argument {
    Trivial,
    Symbol(lowering::StringLiteral),
    Instance(GlobalId),
    Constructed(ExpressionId),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Summary {
    arity: usize,
    body: Body,
}

pub(super) fn directives(source: &str, declarations: &[Declaration]) -> FxHashMap<GlobalId, usize> {
    let lines = source.lines().map(str::trim);
    let header = lines.take_while(|line| line.is_empty() || line.starts_with("--"));
    let directives = header.filter_map(|line| {
        let comment = line.strip_prefix("--")?.trim();
        let (name, directive) = comment.strip_prefix("@inline export ")?.split_once(' ')?;
        let arity = match directive.trim() {
            "never" => usize::MAX,
            "always" => 0,
            text => text.strip_prefix("arity=")?.parse().ok()?,
        };
        Some((name, arity))
    });
    let directives = directives.collect::<FxHashMap<_, _>>();

    let entries = declarations.iter().filter_map(|declaration| {
        let global = &declaration.global;
        Some((global.id, *directives.get(global.item_name.as_str())?))
    });
    entries.collect()
}

pub(super) fn closed_workers<Q>(
    context: &mut Context<'_, Q>,
    declarations: &mut Vec<Declaration>,
    directives: &FxHashMap<GlobalId, usize>,
) -> ConversionResult<FxHashMap<GlobalId, Summary>>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    use ExpressionKind as E;

    let mut summaries = FxHashMap::default();
    let mut vacuous = FxHashMap::<GlobalId, Global>::default();
    let mut workers = Vec::new();
    for declaration in declarations.iter() {
        let id = declaration.global.id;
        if !declaration.exported
            || declaration.recursive_group.is_some()
            || !matches!(id, GlobalId::Term(..))
            || directives.contains_key(&id)
        {
            continue;
        }

        let storage = &context.storage;
        let DeclarationKind::Value(root) = declaration.kind else { continue };
        let E::Abstraction { parameters, body, implicit: true } = &storage[root].kind else {
            continue;
        };
        let arity = parameters.len();
        let Some((function, args, _)) = call(storage, *body) else { continue };
        let E::Global { global } = &storage[function].kind else { continue };
        let GlobalId::Term(file, _) = global.id else { continue };
        let target_id = global.id;

        let arguments = if file != context.file_id {
            let [arg] = args.as_ref() else { continue };
            if !matches!(storage[*arg].kind, E::Literal { .. }) || context.module_is_virtual(file) {
                continue;
            }
            let Ok(module) = context.queries.functional(file)? else { continue };
            if !matches!(module.inline.get(&global.id).map(|s| &s.body), Some(Body::Curried)) {
                continue;
            }
            args.into_owned()
        } else {
            if !args
                .iter()
                .all(|&arg| matches!(storage[arg].kind, E::Local { .. } | E::TrivialEvidence))
            {
                continue;
            }
            let Some(target) = declarations.iter().find(|d| d.global.id == global.id) else {
                continue;
            };
            let DeclarationKind::Value(value) = target.kind else { continue };
            let E::Abstraction { parameters, body, implicit: true } = &storage[value].kind else {
                continue;
            };
            if target.recursive_group.is_some()
                || directives.contains_key(&global.id)
                || parameters.len() != args.len()
                || !matches!(storage[*body].kind, E::Abstraction { implicit: false, .. })
            {
                continue;
            }

            let unused = parameters.iter().all(|&pat| {
                let PatternKind::Variable(p) = &storage[pat].kind else { return false };
                local_uses(storage, *body, p.id) == 0
            });
            if !unused {
                continue;
            }

            if let Some(worker) = vacuous.get(&target_id) {
                summaries.insert(id, Summary { arity, body: Body::Closed(worker.clone()) });
                continue;
            }

            let count = args.len();
            vec![context.expression(E::TrivialEvidence); count]
        };

        let global = context
            .fresh_generated_global(format_smolstr!("$closed{}", context.next_generated_global))?;
        if file == context.file_id {
            vacuous.insert(target_id, global.clone());
        }

        let initializer = context.with_origin(declaration.origin, |ctx| {
            ctx.expression(E::Application {
                function,
                arguments: arguments.into(),
                synthetic: true,
            })
        });
        summaries.insert(id, Summary { arity, body: Body::Closed(global.clone()) });
        workers.push(Declaration {
            global,
            exported: true,
            recursive_group: None,
            kind: DeclarationKind::Value(initializer),
            origin: declaration.origin,
        });
    }

    declarations.extend(workers);
    Ok(summaries)
}

pub(super) fn summarize_exports(mut module: Module, core: &super::FunctionalCore) -> Module {
    for declaration in module.declarations.iter() {
        let directive = module.directives.get(&declaration.global.id).copied();
        if !module.inline.contains_key(&declaration.global.id)
            && let Some(summary) = summarize(&module, declaration, directive, core)
        {
            module.inline.insert(declaration.global.id, summary);
        }
    }

    module
}

fn summarize(
    module: &Module,
    declaration: &Declaration,
    directive: Option<usize>,
    core: &super::FunctionalCore,
) -> Option<Summary> {
    if !declaration.exported
        || declaration.recursive_group.is_some()
        || directive == Some(usize::MAX)
    {
        return None;
    }

    let DeclarationKind::Value(root) = declaration.kind else { return None };
    let storage = &module.storage;
    if let ExpressionKind::Application { function, arguments, .. } = &storage[root].kind
        && arguments.len() == 1
        && let ExpressionKind::Global { global } = &storage[*function].kind
        && let GlobalId::Term(file, term) = global.id
        && let Some(super::known::KnownTerm::DataFunctionUncurriedRunFn(arity @ 2..)) =
            core.known_terms.get(&(file, term))
    {
        return Some(Summary { arity: *arity, body: Body::Curried });
    }

    let ExpressionKind::Abstraction { parameters, body, implicit } = &storage[root].kind else {
        return None;
    };

    let arity = parameters.len();
    if directive.is_some_and(|n| n > arity) {
        return None;
    }

    let forced = directive.is_some();
    let argument = |id: ExpressionId| {
        let [pattern] = parameters.as_ref() else { return false };
        let PatternKind::Variable(binding) = &storage[*pattern].kind else { return false };
        let ExpressionKind::Local { parameter } = &storage[id].kind else { return false };
        binding.id == parameter.id
    };

    let body = match &storage[*body].kind {
        ExpressionKind::Local { .. } if argument(*body) => Body::Identity,
        ExpressionKind::Project { record, field } if (!implicit || forced) && argument(*record) => {
            Body::Selector(field.clone())
        }
        ExpressionKind::Binary { operator, left, right } if forced && argument(*left) => {
            let ExpressionKind::Literal { literal } = &storage[*right].kind else { return None };
            if matches!(literal, Literal::String(s) if s.as_utf16().len() > 32) {
                return None;
            }
            Body::Binary(*operator, literal.clone())
        }
        _ if !implicit => return None,
        ExpressionKind::Abstraction { implicit: false, .. } => Body::Delayed,
        ExpressionKind::Record { fields }
            if matches!(declaration.global.id, GlobalId::Instance(_)) =>
        {
            let mut delayed = None;
            for field in fields.iter() {
                match &storage[field.expression].kind {
                    ExpressionKind::Abstraction { parameters, .. } => {
                        if parameters.len() > 1
                            && let FieldIdentity::Member(file, term) = field.field.identity
                        {
                            let mut pattern = parameters[0];
                            while let PatternKind::Named { pattern: inner, .. } =
                                storage[pattern].kind
                            {
                                pattern = inner;
                            }

                            if !matches!(
                                storage[pattern].kind,
                                PatternKind::Variable(_) | PatternKind::Wildcard
                            ) {
                                continue;
                            }
                            delayed = Some(GlobalId::Term(file, term));
                        }
                    }
                    ExpressionKind::Local { .. } | ExpressionKind::Literal { .. } => continue,
                    ExpressionKind::Global { global }
                        if imported(global.id, module.file_id).is_some() =>
                    {
                        continue;
                    }
                    ExpressionKind::Application { function, arguments, .. }
                        if fields.len() == 1 =>
                    {
                        let [proxy] = arguments.as_ref() else { return None };
                        let ExpressionKind::Construct { arguments, .. } = &storage[*proxy].kind
                        else {
                            return None;
                        };
                        if !arguments.is_empty() {
                            return None;
                        }

                        let ExpressionKind::Application { function, arguments, .. } =
                            &storage[*function].kind
                        else {
                            return None;
                        };
                        let [dict] = arguments.as_ref() else { return None };
                        let ExpressionKind::Global { global } = &storage[*function].kind else {
                            return None;
                        };
                        let ExpressionKind::Local { parameter } = &storage[*dict].kind else {
                            return None;
                        };

                        let index = parameters.iter().position(|pattern| {
                            let kind = &storage[*pattern].kind;
                            matches!(kind, PatternKind::Variable(p) if p.id == parameter.id)
                        })?;
                        return Some(Summary {
                            arity,
                            body: Body::PartialMember(index, global.id),
                        });
                    }
                    _ => return None,
                }
            }

            Body::Dictionary(delayed)
        }
        ExpressionKind::Global { global } => {
            if let GlobalId::Term(file, _) = global.id
                && file == module.file_id
            {
                let target = module.declarations.iter().find(|d| d.global.id == global.id)?;
                if !target.exported && matches!(target.kind, DeclarationKind::Foreign { .. }) {
                    Body::SharedAlias
                } else if target.exported {
                    Body::Constant(global.clone(), None)
                } else {
                    return None;
                }
            } else {
                Body::Constant(global.clone(), None)
            }
        }
        ExpressionKind::Application { function, arguments, .. } => {
            let [value] = arguments.as_ref() else { return None };
            let ExpressionKind::Global { global } = &storage[*function].kind else { return None };
            let GlobalId::Term(file, term) = global.id else { return None };
            if argument(*value) {
                return Some(Summary { arity, body: Body::MemberAlias(file, term) });
            }

            let ExpressionKind::Literal { literal } = &storage[*value].kind else { return None };
            if matches!(literal, Literal::String(s) if s.as_utf16().len() > 32) {
                return None;
            }

            if file == module.file_id
                && !module.declarations.iter().any(|d| d.global.id == global.id && d.exported)
            {
                return None;
            }

            Body::Constant(global.clone(), Some(literal.clone()))
        }
        _ => return None,
    };

    Some(Summary { arity, body })
}

pub(super) fn imported(id: GlobalId, current: FileId) -> Option<FileId> {
    let file = match id {
        GlobalId::Term(file, _)
        | GlobalId::Instance(
            InstanceIdentity::Declared(file, _) | InstanceIdentity::Derived(file, _),
        ) => file,
        GlobalId::Generated(..) => return None,
    };
    (file != current).then_some(file)
}

fn value_roots(declarations: &[Declaration]) -> impl Iterator<Item = ExpressionId> {
    declarations.iter().filter_map(|d| match d.kind {
        DeclarationKind::Value(root) => Some(root),
        _ => None,
    })
}

pub(super) fn call(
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

pub(super) fn inline_imports<Q>(
    context: &mut Context<'_, Q>,
    declarations: &mut Vec<Declaration>,
) -> ConversionResult<FxHashSet<GlobalId>>
where
    Q: checking::ExternalQueries + crate::ExternalQueries,
{
    let mut imports = FxHashMap::default();
    let mut dictionaries = FxHashMap::default();
    let mut delayed = FxHashMap::default();
    let mut forwarders = FxHashSet::default();
    let mut closed = Vec::new();
    let mut groups = FxHashMap::<(GlobalId, Vec<Argument>), Vec<ExpressionId>>::default();

    let reachable = reachable_expressions(&context.storage, value_roots(declarations));
    for id in reachable.iter() {
        let storage = &context.storage;
        if let ExpressionKind::Global { global } | ExpressionKind::Constructor { global } =
            &storage[id].kind
            && imported(global.id, context.file_id).is_some()
        {
            context.runtime_references.insert(global.id);
        }

        let Some((head, args, synthetic)) = call(storage, id) else { continue };
        if !synthetic && matches!(args, Cow::Owned(_)) {
            continue;
        }
        let ExpressionKind::Global { global } = &storage[head].kind else { continue };
        let Some(file) = imported(global.id, context.file_id) else { continue };

        let module = match imports.entry(file) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                if context.module_is_virtual(file) {
                    continue;
                }
                entry.insert(context.queries.functional(file)?.ok())
            }
        };

        let Some(summary) = module.as_ref().and_then(|m| m.inline.get(&global.id)) else {
            continue;
        };
        if summary.arity != args.len() {
            continue;
        }

        let evidence = |arg: &ExpressionId| match &storage[*arg].kind {
            ExpressionKind::TrivialEvidence => Some(Argument::Trivial),
            ExpressionKind::SynthesizedEvidence {
                evidence: SynthesizedEvidence::IsSymbol(symbol),
            } => Some(Argument::Symbol(symbol.clone())),
            ExpressionKind::Global { global }
                if matches!(global.id, GlobalId::Instance(_))
                    && imported(global.id, context.file_id).is_some() =>
            {
                Some(Argument::Instance(global.id))
            }
            _ => dictionaries.get(arg).copied().map(Argument::Constructed),
        };

        let kind = match &summary.body {
            Body::Curried => continue,
            Body::Identity => {
                let value = args[0];
                context.storage.replace_expression(id, value);
                continue;
            }
            Body::Selector(field) => {
                ExpressionKind::Project { record: args[0], field: field.clone() }
            }
            Body::Binary(operator, literal) => {
                let left = args[0];
                let kind = ExpressionKind::Literal { literal: literal.clone() };
                let right = context
                    .storage
                    .allocate_expression(Expression { kind, origin: storage[id].origin });
                ExpressionKind::Binary { operator: *operator, left, right }
            }
            _ if !synthetic => continue,
            Body::MemberAlias(file, term) => {
                if let Some(key @ Argument::Instance(_)) = evidence(&args[0])
                    && matches!(
                        context.indexed_module(*file)?.items[*term].kind,
                        indexing::IndexedTermItemKind::ClassMember { .. }
                    )
                {
                    groups.entry((global.id, vec![key])).or_default().push(id);
                }
                continue;
            }
            Body::Dictionary(_) | Body::PartialMember(..) => {
                if let Body::PartialMember(index, member) = summary.body
                    && delayed.get(&args[index]) != Some(&member)
                {
                    continue;
                }

                let Some(keys) = args.iter().map(evidence).collect::<Option<Vec<_>>>() else {
                    continue;
                };

                let group = groups.entry((global.id, keys)).or_default();
                group.push(id);
                dictionaries.insert(id, group[0]);
                if let Body::Dictionary(Some(member)) = summary.body {
                    delayed.insert(id, member);
                }
                continue;
            }
            Body::Delayed => {
                let Some(keys) = args.iter().map(evidence).collect::<Option<Vec<_>>>() else {
                    continue;
                };
                forwarders.insert(id);
                groups.entry((global.id, keys)).or_default().push(id);
                continue;
            }
            _ if !args.iter().all(|arg| evidence(arg).is_some()) => continue,
            Body::Closed(target) => {
                forwarders.insert(id);
                closed.push((id, target.clone()));
                continue;
            }
            Body::SharedAlias => {
                groups.entry((global.id, Vec::new())).or_default().push(id);
                continue;
            }
            Body::Constant(target, literal) => {
                let Some(file) = imported(target.id, context.file_id) else { continue };
                if context.module_is_virtual(file) {
                    continue;
                }

                let origin = storage[id].origin;
                let wrapper = global.id;
                context.register_dependency(file, None)?;

                let kind = ExpressionKind::Global { global: target.clone() };
                if let Some(literal) = literal {
                    if let Ok(module) = context.queries.functional(file)?
                        && matches!(
                            module.inline.get(&target.id).map(|s| &s.body),
                            Some(Body::Curried)
                        )
                    {
                        forwarders.insert(id);
                        groups.entry((wrapper, Vec::new())).or_default().push(id);
                    }

                    let function = context.storage.allocate_expression(Expression { kind, origin });
                    let kind = ExpressionKind::Literal { literal: literal.clone() };
                    let value = context.storage.allocate_expression(Expression { kind, origin });
                    ExpressionKind::Application {
                        function,
                        arguments: Arc::from([value]),
                        synthetic: false,
                    }
                } else {
                    kind
                }
            }
        };

        context.storage.replace_expression_kind(id, kind);
    }

    context.hoist_closed_evidence(declarations)?;

    if !forwarders.is_empty() {
        for root in value_roots(declarations) {
            forwarders.remove(&root);
        }

        for id in reachable.iter() {
            let kind = &context.storage[id].kind;
            if let ExpressionKind::Application { arguments, .. } = kind {
                for arg in arguments.iter() {
                    forwarders.remove(arg);
                }
            } else {
                for_each_expression_child(kind, |child| {
                    forwarders.remove(&child);
                });
            }
        }
    }

    for (id, global) in closed {
        if forwarders.contains(&id) {
            context.storage.replace_expression_kind(id, ExpressionKind::Global { global });
        }
    }

    let groups = groups.into_iter().map(|((global, arguments), mut group)| {
        let summary = imported(global, context.file_id)
            .and_then(|file| imports[&file].as_ref())
            .and_then(|module| module.inline.get(&global))
            .map(|s| &s.body);

        if matches!(summary, Some(Body::Delayed | Body::Constant(..))) {
            group.retain(|id| forwarders.contains(id));
            if group.len() < 3 {
                group.clear();
            }
        }

        let closure = matches!(summary, Some(Body::Delayed))
            && !arguments.iter().any(|arg| matches!(arg, Argument::Constructed(_)));
        (group, closure)
    });

    let mut closures = FxHashSet::default();
    let mut groups = groups.filter(|(group, _)| group.len() > 1).collect::<Vec<_>>();
    if groups.is_empty() {
        factor_evidence(context, declarations, &imports)?;
        return Ok(closures);
    }

    groups.sort_by_key(|(group, _)| group[0]);
    let reachable = reachable_expressions(&context.storage, value_roots(declarations));
    for (group, _) in &mut groups {
        group.retain(|id| {
            reachable.contains(id)
                && matches!(context.storage[*id].kind, ExpressionKind::Application { .. })
        });

        if let Some((&first, rest)) = group.split_first() {
            for &id in rest {
                let kind = context.storage[first].kind.clone();
                context.storage.replace_expression_kind(id, kind);
            }
        }
    }

    let reachable = reachable_expressions(&context.storage, value_roots(declarations));
    for (mut group, closure) in groups {
        group.retain(|id| reachable.contains(id));
        if group.len() < 2 {
            continue;
        }

        let first = group[0];
        let global = context.fresh_generated_global(format_smolstr!(
            "$specialized{}",
            context.next_generated_global
        ))?;
        let kind = ExpressionKind::Global { global: global.clone() };
        let initializer = context.storage.relocate_expression(first, kind.clone());
        for &id in &group[1..] {
            context.storage.replace_expression_kind(id, kind.clone());
        }

        if closure {
            closures.insert(global.id);
        }

        declarations.push(Declaration {
            global,
            exported: false,
            recursive_group: None,
            kind: DeclarationKind::Value(initializer),
            origin: context.storage[initializer].origin,
        });
    }

    factor_evidence(context, declarations, &imports)?;
    Ok(closures)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Symbol,
    Trivial,
    Value,
}

fn factor_evidence<Q>(
    context: &mut Context<'_, Q>,
    declarations: &mut Vec<Declaration>,
    imports: &FxHashMap<FileId, Option<Arc<Module>>>,
) -> ConversionResult<()>
where
    Q: checking::ExternalQueries,
{
    let reachable = reachable_expressions(&context.storage, value_roots(declarations));
    let mut shapes = FxHashMap::default();
    for id in reachable.iter() {
        let Some((head, args, true)) = call(&context.storage, id) else { continue };
        let ExpressionKind::Global { global } = &context.storage[head].kind else { continue };
        let Some(file) = imported(global.id, context.file_id) else { continue };
        let Some(module) = imports.get(&file).and_then(Option::as_ref) else { continue };

        let Some(Summary { arity, body: Body::Dictionary(_) }) = module.inline.get(&global.id)
        else {
            continue;
        };
        if args.len() != *arity {
            continue;
        }

        let slots = args.iter().map(|arg| match &context.storage[*arg].kind {
            ExpressionKind::SynthesizedEvidence { evidence: SynthesizedEvidence::IsSymbol(_) } => {
                Slot::Symbol
            }
            ExpressionKind::TrivialEvidence => Slot::Trivial,
            _ => Slot::Value,
        });
        let slots = slots.collect::<Vec<_>>();
        if slots.contains(&Slot::Symbol) {
            let site = (id, head, args.into_owned());
            shapes.entry((global.id, slots)).or_insert_with(Vec::new).push(site);
        }
    }

    let mut shapes = shapes.into_iter().filter(|(_, sites)| sites.len() >= 6).collect::<Vec<_>>();
    shapes.sort_by_key(|(_, sites)| sites[0].0);

    for ((_, slots), sites) in shapes {
        let global = context
            .fresh_generated_global(format_smolstr!("$build{}", context.next_generated_global))?;
        let mut parameters = Vec::new();
        let mut arguments = Vec::new();
        for slot in &slots {
            if *slot == Slot::Trivial {
                arguments.push(context.expression(ExpressionKind::TrivialEvidence));
                continue;
            }

            let parameter = context.fresh_parameter("arg".into(), Representation::Heap)?;
            let value = context.expression(ExpressionKind::Local { parameter: parameter.clone() });
            parameters.push(context.pattern(PatternKind::Variable(parameter)));
            arguments.push(if *slot == Slot::Symbol {
                symbol_record(context, value)
            } else {
                value
            });
        }

        let body = context.expression(ExpressionKind::Application {
            function: sites[0].1,
            arguments: arguments.into(),
            synthetic: true,
        });
        let factory = context.expression(ExpressionKind::UncurriedAbstraction {
            parameters: parameters.into(),
            body,
        });
        let function = context.expression(ExpressionKind::Global { global: global.clone() });

        for (id, _, args) in sites {
            let mut arguments = Vec::new();
            for (arg, slot) in args.into_iter().zip(&slots) {
                match slot {
                    Slot::Trivial => (),
                    Slot::Value => arguments.push(arg),
                    Slot::Symbol => {
                        let ExpressionKind::SynthesizedEvidence {
                            evidence: SynthesizedEvidence::IsSymbol(symbol),
                        } = &context.storage[arg].kind
                        else {
                            unreachable!()
                        };

                        let literal = Literal::String(symbol.clone());
                        let origin = context.storage[arg].origin;
                        let kind = ExpressionKind::Literal { literal };
                        arguments
                            .push(context.storage.allocate_expression(Expression { kind, origin }));
                    }
                }
            }

            context.storage.replace_expression_kind(
                id,
                ExpressionKind::UncurriedApplication {
                    function,
                    arguments: arguments.into(),
                    synthetic: true,
                },
            );
        }

        declarations.push(Declaration {
            global,
            exported: false,
            recursive_group: None,
            kind: DeclarationKind::Value(factory),
            origin: None,
        });
    }

    let reachable = reachable_expressions(&context.storage, value_roots(declarations));
    let symbols = reachable.iter().filter_map(|id| match &context.storage[id].kind {
        ExpressionKind::SynthesizedEvidence { evidence: SynthesizedEvidence::IsSymbol(symbol) } => {
            Some((id, symbol.clone()))
        }
        _ => None,
    });
    let symbols = symbols.collect::<Vec<_>>();
    if symbols.len() < 4 {
        return Ok(());
    }

    let global = context.fresh_generated_global("$symbol".into())?;
    let parameter = context.fresh_parameter("name".into(), Representation::Heap)?;
    let value = context.expression(ExpressionKind::Local { parameter: parameter.clone() });
    let record = symbol_record(context, value);
    let factory = context.parameter_abstraction([parameter], record);
    let function = context.expression(ExpressionKind::Global { global: global.clone() });

    for (id, symbol) in symbols {
        let kind = ExpressionKind::Literal { literal: Literal::String(symbol) };
        let origin = context.storage[id].origin;
        let argument = context.storage.allocate_expression(Expression { kind, origin });
        let kind = ExpressionKind::Application {
            function,
            arguments: Arc::from([argument]),
            synthetic: true,
        };
        context.storage.replace_expression_kind(id, kind);
    }

    declarations.push(Declaration {
        global,
        exported: false,
        recursive_group: None,
        kind: DeclarationKind::Value(factory),
        origin: None,
    });

    Ok(())
}

fn symbol_record<Q>(context: &mut Context<'_, Q>, value: ExpressionId) -> ExpressionId
where
    Q: checking::ExternalQueries,
{
    let proxy = context.pattern(PatternKind::Wildcard);
    let expression = context.abstraction(vec![proxy], value);
    let field = context.label_field("reflectSymbol".into());
    let fields = Arc::from([RecordField { field, expression }]);
    context.expression(ExpressionKind::Record { fields })
}
