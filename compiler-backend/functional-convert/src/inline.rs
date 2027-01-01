mod factor;

use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use files::FileId;
use functional::optimize::{
    ExpressionVisitation, for_each_expression_child, local_uses, reachable_expressions,
};
use functional::tree::{
    Declaration, DeclarationKind, Expression, ExpressionId, ExpressionKind, Field, FieldIdentity,
    Global, GlobalId, InlineBody, InlineHint, InlineSummary, InstanceIdentity, Literal,
    MethodDirective, Module, PatternKind, Storage, SynthesizedEvidence,
};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::inline::factor::factor_evidence;
use crate::known::KnownTerm;
use crate::{Context, ConversionResult, FunctionalCore};

#[derive(PartialEq, Eq, Hash)]
enum Argument {
    Trivial,
    Symbol(lowering::StringLiteral),
    Instance(GlobalId),
    Constructed(ExpressionId),
}

#[derive(Default)]
pub struct Directives<'a> {
    pub local: FxHashMap<GlobalId, InlineHint>,
    pub exports: FxHashMap<GlobalId, InlineHint>,
    pub methods: Vec<MethodDirective>,
    qualified: FxHashMap<(&'a str, &'a str), InlineHint>,
}

impl Directives<'_> {
    pub fn hint(&self, module: Option<&Module>, global: &Global) -> Option<InlineHint> {
        match module {
            Some(module) => self.imported(module, global),
            None => self.local.get(&global.id).copied(),
        }
    }

    pub fn imported(&self, module: &Module, global: &Global) -> Option<InlineHint> {
        let key = (module.name.as_str(), global.item_name.as_str());
        self.qualified.get(&key).or_else(|| module.directives.get(&global.id)).copied()
    }
}

pub fn directives<'a>(
    source: &'a str,
    module_name: &str,
    declarations: &[Declaration],
) -> Directives<'a> {
    let lines = source.lines().map(str::trim);
    let header = lines.take_while(|line| line.is_empty() || line.starts_with("--"));
    let hints = header.filter_map(|line| {
        let comment = line.strip_prefix("--")?.trim();
        let text = comment.strip_prefix("@inline ")?.trim_start();
        let export = text.strip_prefix("export ");
        Some((export.is_some(), false, export.unwrap_or(text).trim_start()))
    });
    let defaults = include_str!("inline/defaults.txt").lines().filter_map(|line| {
        let target = line.strip_prefix(module_name)?.strip_prefix('.')?;
        if target.starts_with(char::is_uppercase) {
            return None;
        }

        Some((true, true, target))
    });

    let mut result = Directives::default();
    let exports = defaults.chain(hints).filter_map(|(export, builtin, text)| {
        let (name, directive) = text.split_once(char::is_whitespace)?;
        let hint = match directive.trim() {
            "default" => InlineHint::Default,
            "never" => InlineHint::Explicit(usize::MAX),
            "always" if builtin => InlineHint::Preferred(0),
            "always" => InlineHint::Explicit(0),
            text => {
                let number = text.strip_prefix("arity")?.trim_start().strip_prefix('=')?;
                let arity = number.trim().parse().ok()?;
                if builtin { InlineHint::Preferred(arity) } else { InlineHint::Explicit(arity) }
            }
        };

        if let Some((path, member)) = name.rsplit_once('.') {
            if !export && path.rsplit('.').next()?.starts_with(char::is_uppercase) {
                result.qualified.insert((path, member), hint);
                return None;
            }

            let factory = path.strip_suffix("(..)");
            let path = factory.unwrap_or(path);
            let (module, instance) = if export {
                (None, path)
            } else {
                let (module, instance) = path.rsplit_once('.')?;
                (Some(module.into()), instance)
            };

            result.methods.push(MethodDirective {
                module,
                instance: instance.into(),
                applied: factory.is_some(),
                member: member.into(),
                hint,
            });
            return None;
        }

        export.then_some((name, hint))
    });
    let exports = exports.collect::<FxHashMap<_, _>>();

    for declaration in declarations {
        let global = &declaration.global;
        let name = global.item_name.as_str();
        let export = exports.get(name);
        if let Some(&hint) = export {
            result.exports.insert(global.id, hint);
        }
        if let Some(&hint) = result.qualified.get(&(module_name, name)).or(export) {
            result.local.insert(global.id, hint);
        }
    }

    result
}

pub fn closed_workers<Q>(
    context: &mut Context<'_, Q>,
    declarations: &mut Vec<Declaration>,
    directives: &FxHashMap<GlobalId, InlineHint>,
) -> ConversionResult<FxHashMap<GlobalId, InlineSummary>>
where
    Q: crate::ExternalQueries,
{
    let mut summaries = FxHashMap::default();
    let mut vacuous = FxHashMap::<GlobalId, Global>::default();
    let mut workers = Vec::new();

    for declaration in declarations.iter() {
        let id = declaration.global.id;
        if !declaration.exported
            || declaration.recursive_group.is_some()
            || !matches!(id, GlobalId::Term(..))
            || matches!(directives.get(&id), Some(InlineHint::Explicit(_)))
        {
            continue;
        }

        let storage = &context.storage;
        let DeclarationKind::Value(root) = declaration.kind else { continue };
        let ExpressionKind::Abstraction { parameters, body, implicit: true } = &storage[root].kind
        else {
            continue;
        };
        let arity = parameters.len();
        let Some((function, arguments, _)) = call(storage, *body) else { continue };
        let ExpressionKind::Global { global } = &storage[function].kind else { continue };
        let GlobalId::Term(file, _) = global.id else { continue };
        let target_id = global.id;
        let target_name = global.item_name.clone();

        let arguments = if file != context.file_id {
            let [argument] = arguments.as_ref() else { continue };
            if !matches!(storage[*argument].kind, ExpressionKind::Literal { .. })
                || context.module_is_virtual(file)
            {
                continue;
            }
            let Ok(module) = context.queries.functional(file)? else { continue };
            if !matches!(
                module.inline.get(&global.id).map(|summary| &summary.body),
                Some(InlineBody::Curried)
            ) {
                continue;
            }
            arguments.into_owned()
        } else {
            if !arguments.iter().all(|&argument| {
                matches!(
                    storage[argument].kind,
                    ExpressionKind::Local { .. } | ExpressionKind::TrivialEvidence
                )
            }) {
                continue;
            }
            let Some(target) =
                declarations.iter().find(|declaration| declaration.global.id == global.id)
            else {
                continue;
            };
            let DeclarationKind::Value(value) = target.kind else { continue };
            let ExpressionKind::Abstraction { parameters, body, implicit: true } =
                &storage[value].kind
            else {
                continue;
            };
            if target.recursive_group.is_some()
                || matches!(directives.get(&global.id), Some(InlineHint::Explicit(_)))
                || parameters.len() != arguments.len()
                || !matches!(
                    storage[*body].kind,
                    ExpressionKind::Abstraction { implicit: false, .. }
                )
            {
                continue;
            }

            let unused = parameters.iter().all(|&pattern| {
                let PatternKind::Variable(parameter) = &storage[pattern].kind else { return false };
                local_uses(storage, *body, parameter.id) == 0
            });

            if !unused {
                continue;
            }

            if let Some(worker) = vacuous.get(&target_id) {
                summaries.insert(
                    id,
                    InlineSummary { arity, body: InlineBody::Closed(Global::clone(worker)) },
                );
                continue;
            }

            let count = arguments.len();
            vec![context.expression(ExpressionKind::TrivialEvidence); count]
        };

        let global = context.fresh_specialization("closed", file, &target_name)?;
        if file == context.file_id {
            vacuous.insert(target_id, Global::clone(&global));
        }

        let initializer = context.with_origin(declaration.origin, |ctx| {
            ctx.expression(ExpressionKind::Application {
                function,
                arguments: arguments.into(),
                synthetic: true,
            })
        });

        summaries
            .insert(id, InlineSummary { arity, body: InlineBody::Closed(Global::clone(&global)) });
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

pub fn summarize_exports(mut module: Module, core: &FunctionalCore) -> Module {
    for declaration in module.declarations.iter() {
        let directive = match module.directives.get(&declaration.global.id) {
            Some(InlineHint::Explicit(arity)) => Some(*arity),
            _ => None,
        };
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
    core: &FunctionalCore,
) -> Option<InlineSummary> {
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
        && let Some(KnownTerm::DataFunctionUncurriedRunFn(arity @ 2..)) =
            core.known_terms.get(&(file, term))
    {
        return Some(InlineSummary { arity: *arity, body: InlineBody::Curried });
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
        ExpressionKind::Local { .. } if argument(*body) => InlineBody::Identity,
        ExpressionKind::Project { record, field } if (!implicit || forced) && argument(*record) => {
            InlineBody::Selector(Field::clone(field))
        }
        ExpressionKind::Binary { operator, left, right } if forced && argument(*left) => {
            let ExpressionKind::Literal { literal } = &storage[*right].kind else { return None };
            if matches!(literal, Literal::String(text) if text.as_utf16().len() > 32) {
                return None;
            }

            InlineBody::Binary(*operator, Literal::clone(literal))
        }
        _ if !implicit => return None,
        ExpressionKind::Abstraction { implicit: false, .. } => InlineBody::Delayed,
        ExpressionKind::Record { fields }
            if matches!(declaration.global.id, GlobalId::Instance(_)) =>
        {
            let mut delayed = None;
            for field in fields.iter() {
                match &storage[field.expression].kind {
                    ExpressionKind::Abstraction { parameters, .. } => {
                        if let [first, _, ..] = parameters.as_ref()
                            && let FieldIdentity::Member(file, term) = field.field.identity
                        {
                            let mut pattern = *first;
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
                        let [dictionary] = arguments.as_ref() else { return None };
                        let ExpressionKind::Global { global } = &storage[*function].kind else {
                            return None;
                        };
                        let ExpressionKind::Local { parameter } = &storage[*dictionary].kind else {
                            return None;
                        };

                        let index = parameters.iter().position(|pattern| {
                            let kind = &storage[*pattern].kind;
                            matches!(kind, PatternKind::Variable(p) if p.id == parameter.id)
                        })?;
                        return Some(InlineSummary {
                            arity,
                            body: InlineBody::PartialMember(index, global.id),
                        });
                    }
                    _ => return None,
                }
            }

            InlineBody::Dictionary(delayed)
        }
        ExpressionKind::Global { global } => {
            if let GlobalId::Term(file, _) = global.id
                && file == module.file_id
            {
                let target = module
                    .declarations
                    .iter()
                    .find(|declaration| declaration.global.id == global.id)?;
                if !target.exported && matches!(target.kind, DeclarationKind::Foreign { .. }) {
                    InlineBody::SharedAlias
                } else if target.exported {
                    InlineBody::Constant(Global::clone(global), None)
                } else {
                    return None;
                }
            } else {
                InlineBody::Constant(Global::clone(global), None)
            }
        }
        ExpressionKind::Application { function, arguments, .. } => {
            let [value] = arguments.as_ref() else { return None };
            let ExpressionKind::Global { global } = &storage[*function].kind else { return None };
            let GlobalId::Term(file, term) = global.id else { return None };
            if argument(*value) {
                return Some(InlineSummary { arity, body: InlineBody::MemberAlias(file, term) });
            }

            let ExpressionKind::Literal { literal } = &storage[*value].kind else { return None };
            if matches!(literal, Literal::String(text) if text.as_utf16().len() > 32) {
                return None;
            }

            if file == module.file_id
                && !module
                    .declarations
                    .iter()
                    .any(|declaration| declaration.global.id == global.id && declaration.exported)
            {
                return None;
            }

            InlineBody::Constant(Global::clone(global), Some(Literal::clone(literal)))
        }
        _ => return None,
    };

    Some(InlineSummary { arity, body })
}

pub fn imported(id: GlobalId, current: FileId) -> Option<FileId> {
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
    declarations.iter().filter_map(|declaration| match declaration.kind {
        DeclarationKind::Value(root) => Some(root),
        _ => None,
    })
}

pub fn call(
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

    let mut spine = arguments.iter().rev().copied().collect_vec();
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

pub fn inline_imports<Q>(
    context: &mut Context<'_, Q>,
    declarations: &mut Vec<Declaration>,
    directives: &Directives<'_>,
) -> ConversionResult<FxHashMap<GlobalId, usize>>
where
    Q: crate::ExternalQueries,
{
    let mut imports = FxHashMap::default();
    let mut dictionaries = FxHashMap::default();
    let mut delayed = FxHashMap::default();
    let mut forwarders = FxHashSet::default();
    let mut closed = Vec::new();
    let mut groups = FxHashMap::<(Global, Vec<Argument>), Vec<ExpressionId>>::default();

    let reachable = reachable_expressions(&context.storage, value_roots(declarations));
    let mut callees = ExpressionVisitation::default();
    callees.reset();

    for id in reachable.iter() {
        if let ExpressionKind::Application { function, .. }
        | ExpressionKind::UncurriedApplication { function, .. } = context.storage[id].kind
        {
            callees.insert(&context.storage, function);
        }
    }

    for id in reachable.iter() {
        let storage = &context.storage;
        if let ExpressionKind::Global { global } | ExpressionKind::Constructor { global } =
            &storage[id].kind
            && imported(global.id, context.file_id).is_some()
        {
            context.runtime_references.insert(global.id);
        }

        let Some((head, arguments, synthetic)) = call(storage, id) else { continue };
        if !synthetic && matches!(arguments, Cow::Owned(_)) {
            continue;
        }
        let ExpressionKind::Global { global } = &storage[head].kind else { continue };
        let Some(file) = imported(global.id, context.file_id) else { continue };

        let module = match imports.entry(file) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                if context.module_is_virtual(file) {
                    continue;
                }
                entry.insert(context.queries.functional(file)?.ok())
            }
        };

        let Some(module) = module.as_ref() else { continue };
        let Some(summary) = module.inline.get(&global.id) else { continue };
        if summary.arity != arguments.len() {
            continue;
        }

        if matches!(
            summary.body,
            InlineBody::Identity
                | InlineBody::Selector(_)
                | InlineBody::Binary(..)
                | InlineBody::Closed(_)
                | InlineBody::Constant(..)
        ) && let Some(InlineHint::Explicit(minimum)) = directives.imported(module, global)
            && arguments.len() < minimum
        {
            continue;
        }

        let evidence = |argument: &ExpressionId| match &storage[*argument].kind {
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
            _ => dictionaries.get(argument).copied().map(Argument::Constructed),
        };

        let kind = match &summary.body {
            InlineBody::Curried => continue,
            InlineBody::Identity | InlineBody::Selector(_) if callees.contains(&id) => continue,
            InlineBody::Identity => {
                let &[value] = arguments.as_ref() else { continue };
                context.storage.replace_expression(id, value);
                continue;
            }
            InlineBody::Selector(field) => {
                let &[record] = arguments.as_ref() else { continue };
                ExpressionKind::Project { record, field: Field::clone(field) }
            }
            InlineBody::Binary(operator, literal) => {
                let &[left] = arguments.as_ref() else { continue };
                let kind = ExpressionKind::Literal { literal: Literal::clone(literal) };
                let right = context
                    .storage
                    .allocate_expression(Expression { kind, origin: storage[id].origin });
                ExpressionKind::Binary { operator: *operator, left, right }
            }
            _ if !synthetic => continue,
            InlineBody::MemberAlias(file, term) => {
                if let [argument] = arguments.as_ref()
                    && let Some(key @ Argument::Instance(_)) = evidence(argument)
                    && matches!(
                        context.indexed_module(*file)?.items[*term].kind,
                        indexing::IndexedTermItemKind::ClassMember { .. }
                    )
                {
                    groups.entry((Global::clone(global), vec![key])).or_default().push(id);
                }
                continue;
            }
            InlineBody::Dictionary(_) | InlineBody::PartialMember(..) => {
                if let InlineBody::PartialMember(index, member) = summary.body
                    && arguments.get(index).and_then(|id| delayed.get(id)) != Some(&member)
                {
                    continue;
                }

                let Some(keys) = arguments.iter().map(evidence).collect::<Option<Vec<_>>>() else {
                    continue;
                };

                let group = groups.entry((Global::clone(global), keys)).or_default();
                dictionaries.insert(id, group.first().copied().unwrap_or(id));
                group.push(id);
                if let InlineBody::Dictionary(Some(member)) = summary.body {
                    delayed.insert(id, member);
                }
                continue;
            }
            InlineBody::Delayed => {
                let Some(keys) = arguments.iter().map(evidence).collect::<Option<Vec<_>>>() else {
                    continue;
                };
                forwarders.insert(id);
                groups.entry((Global::clone(global), keys)).or_default().push(id);
                continue;
            }
            _ if !arguments.iter().all(|argument| evidence(argument).is_some()) => continue,
            InlineBody::Closed(target) => {
                forwarders.insert(id);
                closed.push((id, Global::clone(target)));
                continue;
            }
            InlineBody::SharedAlias => {
                groups.entry((Global::clone(global), Vec::new())).or_default().push(id);
                continue;
            }
            InlineBody::Constant(target, literal) => {
                let Some(file) = imported(target.id, context.file_id) else { continue };
                if context.module_is_virtual(file) {
                    continue;
                }

                let origin = storage[id].origin;
                let wrapper = Global::clone(global);
                context.register_dependency(file, None)?;

                let kind = ExpressionKind::Global { global: Global::clone(target) };
                if let Some(literal) = literal {
                    if let Ok(module) = context.queries.functional(file)?
                        && matches!(
                            module.inline.get(&target.id).map(|summary| &summary.body),
                            Some(InlineBody::Curried)
                        )
                    {
                        forwarders.insert(id);
                        groups.entry((wrapper, Vec::new())).or_default().push(id);
                    }

                    let function = context.storage.allocate_expression(Expression { kind, origin });
                    let kind = ExpressionKind::Literal { literal: Literal::clone(literal) };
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
                for argument in arguments.iter() {
                    forwarders.remove(argument);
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

    let groups = groups.into_iter().filter_map(|((global, arguments), mut group)| {
        let file = imported(global.id, context.file_id)?;
        let module = imports.get(&file)?.as_ref()?;
        let body = &module.inline.get(&global.id)?.body;

        if matches!(body, InlineBody::Delayed | InlineBody::Constant(..)) {
            group.retain(|id| forwarders.contains(id));
            if group.len() < 3 {
                return None;
            }
        }

        let closure = matches!(body, InlineBody::Delayed)
            && !arguments.iter().any(|argument| matches!(argument, Argument::Constructed(_)));
        Some((group, closure, file, global.item_name))
    });

    let mut closures = FxHashMap::default();
    let mut groups = groups.filter(|(group, ..)| group.len() > 1).collect_vec();
    if groups.is_empty() {
        factor_evidence(context, declarations, &imports)?;
        return Ok(closures);
    }

    groups.sort_by_key(|(group, ..)| group.first().copied());
    let reachable = reachable_expressions(&context.storage, value_roots(declarations));
    for (group, ..) in &mut groups {
        group.retain(|id| {
            reachable.contains(id)
                && matches!(context.storage[*id].kind, ExpressionKind::Application { .. })
        });

        if let Some((&first, rest)) = group.split_first() {
            for &id in rest {
                let kind = ExpressionKind::clone(&context.storage[first].kind);
                context.storage.replace_expression_kind(id, kind);
            }
        }
    }

    let reachable = reachable_expressions(&context.storage, value_roots(declarations));
    for (mut group, closure, file, name) in groups {
        group.retain(|id| reachable.contains(id));
        let Some((&first, rest)) = group.split_first() else { continue };
        if rest.is_empty() {
            continue;
        }

        let global = context.fresh_specialization("specialized", file, &name)?;
        let kind = ExpressionKind::Global { global: Global::clone(&global) };
        let initializer = context.storage.relocate_expression(first, ExpressionKind::clone(&kind));

        for &id in rest {
            context.storage.replace_expression_kind(id, ExpressionKind::clone(&kind));
        }

        if closure {
            closures.insert(global.id, group.len());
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
