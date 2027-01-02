use std::collections::hash_map::Entry;
use std::sync::Arc;

use building_types::QueryError;
use files::FileId;
use functional::tree::{
    Declaration, DeclarationKind, ExpressionId, ExpressionKind, FieldIdentity, Global, GlobalId,
    InlineHint, InstanceIdentity, MethodDirective, Module,
};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::Context;
use crate::inline::Directives;
use crate::normalize::policy::inline_application;
use crate::normalize::{Environment, Evaluator, KnownTerm, Value, ValueId, file, protect};

fn method_rules<'a>(
    module: Option<&'a Module>,
    module_name: &'a str,
    local: &'a [MethodDirective],
) -> impl DoubleEndedIterator<Item = &'a MethodDirective> {
    let name = module.map_or(module_name, |module| &module.name);
    let exports = module.map_or(local, |module| &module.method_directives);
    let exported = exports.iter().filter(|rule| rule.module.is_none());
    let overrides = local.iter().filter(move |rule| rule.module.as_deref() == Some(name));
    exported.chain(overrides)
}

pub struct Definitions<'a> {
    pub local: &'a [Declaration],
    pub directives: &'a Directives<'a>,
    pub closure_uses: &'a FxHashMap<GlobalId, usize>,
    pub modules: FxHashMap<FileId, Option<Arc<Module>>>,
    pub foreign: FxHashSet<GlobalId>,
    pub error: Option<QueryError>,
    indices: FxHashMap<GlobalId, usize>,
}

fn indices(declarations: &[Declaration]) -> impl Iterator<Item = (GlobalId, usize)> {
    declarations.iter().enumerate().map(|(index, declaration)| (declaration.global.id, index))
}

impl<'a> Definitions<'a> {
    pub fn new(
        local: &'a [Declaration],
        directives: &'a Directives<'a>,
        closure_uses: &'a FxHashMap<GlobalId, usize>,
    ) -> Definitions<'a> {
        Definitions {
            local,
            directives,
            closure_uses,
            modules: FxHashMap::default(),
            foreign: FxHashSet::default(),
            error: None,
            indices: indices(local).collect(),
        }
    }

    pub fn local_declaration(&self, id: GlobalId) -> Option<&Declaration> {
        self.local.get(*self.indices.get(&id)?)
    }

    pub fn module<Q>(&mut self, context: &Context<'_, Q>, id: FileId) -> Option<&Arc<Module>>
    where
        Q: crate::ExternalQueries,
    {
        match self.modules.entry(id) {
            Entry::Occupied(entry) => entry.into_mut().as_ref(),
            Entry::Vacant(_) if context.functional_core.module_is_virtual(id) => None,
            Entry::Vacant(entry) => {
                let result = context.queries.optimized(id).map_err(|e| self.error = Some(e));
                let module = result.ok()?.ok().map(|result| result.module);
                if let Some(module) = &module {
                    self.indices.extend(indices(&module.declarations));
                }

                entry.insert(module).as_ref()
            }
        }
    }

    pub fn resolve<Q>(
        &mut self,
        context: &Context<'_, Q>,
        id: GlobalId,
    ) -> Option<(&Declaration, Option<&Arc<Module>>)>
    where
        Q: crate::ExternalQueries,
    {
        if file(id) == context.file_id {
            return Some((self.local_declaration(id)?, None));
        }

        self.module(context, file(id))?;
        let module = self.modules.get(&file(id))?.as_ref()?;
        let declaration = module.declarations.get(*self.indices.get(&id)?)?;
        Some((declaration, Some(module)))
    }
}

impl<Q> Evaluator<'_, '_, Q>
where
    Q: crate::ExternalQueries,
{
    pub fn visible(&mut self, id: GlobalId) -> Option<()> {
        if file(id) == self.context.file_id {
            return Some(());
        }

        let (declaration, _) = self.definitions.resolve(self.context, id)?;
        if declaration.exported {
            return Some(());
        }

        if !matches!(declaration.kind, DeclarationKind::Foreign { .. }) {
            return None;
        }

        match self.context.queries.foreign_binding(file(id), &declaration.global.item_name) {
            Ok(binding) if binding.stable => {
                self.definitions.foreign.insert(id);
                Some(())
            }
            Ok(_) => None,
            Err(error) => {
                self.definitions.error = Some(error);
                None
            }
        }
    }

    pub fn lookup(
        &mut self,
        global: &Global,
    ) -> Option<(Environment, ExpressionId, Option<InlineHint>)> {
        let id = global.id;
        let directives = self.definitions.directives;
        let (declaration, module) = self.definitions.resolve(self.context, id)?;

        if declaration.recursive_group.is_some() {
            return None;
        }

        let DeclarationKind::Value(root) = declaration.kind else { return None };
        let hint = directives.hint(module.map(AsRef::as_ref), global);

        Some((
            Environment { module: module.cloned(), bindings: vec![], unfolded: true },
            root,
            hint,
        ))
    }

    pub fn definition(
        &mut self,
        global: &Global,
        arity: usize,
    ) -> Option<(Environment, ExpressionId)> {
        let (environment, root, hint) = self.lookup(global)?;

        match hint {
            Some(InlineHint::Explicit(minimum)) if arity < minimum => return None,
            Some(InlineHint::Explicit(_)) => self.progress.forced = true,
            Some(InlineHint::Preferred(minimum)) if arity >= minimum => {
                self.progress.preferred = true
            }
            _ if arity > 0 => {
                let storage = self.storage(environment.module.as_deref());
                if inline_application(storage, root, arity) {
                    self.progress.preferred = true;
                } else if self.progress.forced && environment.module.is_some() {
                    return None;
                }
            }
            _ => (),
        }

        Some((environment, root))
    }

    pub fn primitive_arity(&mut self, global: &Global, member: &str) -> Option<usize> {
        let (environment, _, hint) = self.lookup(global)?;
        if matches!(hint, Some(InlineHint::Explicit(1..))) {
            return None;
        }

        let module = environment.module.as_deref();
        let local = &self.definitions.directives.methods;
        let mut rules = method_rules(module, &self.context.module_name, local);
        let rule = rules.rfind(|rule| {
            !rule.applied && rule.instance == global.item_name && rule.member == member
        });

        match rule.map(|rule| rule.hint) {
            Some(InlineHint::Explicit(usize::MAX)) => None,
            Some(InlineHint::Explicit(minimum)) => Some(minimum),
            _ => Some(0),
        }
    }

    pub fn methods(&mut self, global: &Global, arguments: &[ValueId], value: ValueId) -> ValueId {
        let GlobalId::Instance(_) = global.id else { return value };
        let applied = !arguments.is_empty();

        let module = self.definitions.modules.get(&file(global.id)).cloned().flatten();
        let local = self.definitions.directives.methods.as_slice();
        let rules = method_rules(module.as_deref(), &self.context.module_name, local)
            .filter(|rule| rule.instance == global.item_name && rule.applied == applied);

        let mut rules = rules.peekable();
        let shared = matches!(
            &self.values[value],
            Value::Global { global: Global { id: GlobalId::Generated(..), .. } }
        );
        if !shared && rules.peek().is_none() {
            return value;
        }

        let mut record = value;
        for depth in self.depth..48 {
            let Value::Global { global: target } = &self.values[record] else { break };
            if self.scratch.tick().is_none() {
                return value;
            }

            let target = target.clone();
            let previous = self.depth;
            self.depth = depth + 1;
            let inner = self.unfold(&target, 0);
            self.depth = previous;

            let Some(inner) = inner else { return value };
            record = inner;
        }

        if rules.peek().is_none() {
            return record;
        }

        let record = match &self.values[record] {
            Value::Saved { inner, .. } => &self.values[*inner],
            other => other,
        };
        let Value::Record { fields } = record else { return value };
        let mut fields = fields.clone();

        for rule in rules {
            if let Some((_, member)) =
                fields.iter_mut().find(|(field, _)| field.name == rule.member)
            {
                let inner = match self.values[*member] {
                    Value::Method { member: value, .. } => value,
                    _ => *member,
                };
                *member = match rule.hint {
                    InlineHint::Default => inner,
                    hint => self.values.alloc(Value::Method { hint, member: inner }),
                };
            }
        }

        let retain = applied
            && fields.iter().any(|(_, member)| {
                matches!(
                    &self.values[*member],
                    Value::Method { hint: InlineHint::Explicit(usize::MAX), .. }
                )
            });
        let record = self.values.alloc(Value::Record { fields });

        if retain && self.stable(record) && arguments.iter().all(|value| self.stable(*value)) {
            let call = Value::Call {
                function: self.values.alloc(Value::Global { global: Global::clone(global) }),
                arguments: arguments.to_vec(),
                uncurried: false,
                synthetic: true,
                origin: self.call_origin,
            };
            let call = self.values.alloc(call);
            return self.values.alloc(Value::Saved { original: call, inner: record });
        }

        record
    }

    pub fn unfold(&mut self, global: &Global, arity: usize) -> Option<ValueId> {
        let (environment, root) = self.definition(global, arity)?;
        let storage = self.storage(environment.module.as_deref());

        if let ExpressionKind::Application { function, arguments, .. } = &storage[root].kind
            && let ExpressionKind::Global { global: head } = &storage[*function].kind
            && let GlobalId::Term(file, term) = head.id
            && let Some(
                KnownTerm::DataFunctionUncurriedRunFn(n)
                | KnownTerm::ControlMonadSTUncurriedRunSTFn(n)
                | KnownTerm::EffectUncurriedRunEffectFn(n),
            ) = self.context.functional_core.known_terms.get(&(file, term))
            && *n == arity
            && let [argument] = arguments.as_ref()
            && matches!(storage[*argument].kind, ExpressionKind::Global { .. })
        {
            let function = self.values.alloc(Value::Global { global: Global::clone(head) });
            let argument = self.evaluate(&environment, *argument)?;
            return Some(self.values.alloc(Value::Call {
                function,
                arguments: vec![argument],
                uncurried: false,
                synthetic: false,
                origin: self.call_origin,
            }));
        }

        let selection = match &storage[root].kind {
            ExpressionKind::Project { field, .. } => {
                arity > 0
                    && matches!(global.id, GlobalId::Term(..))
                    && matches!(field.identity, FieldIdentity::Member(..))
            }
            ExpressionKind::Application { function, arguments, synthetic: true } => {
                arity > 0
                    && matches!(global.id, GlobalId::Term(..))
                    && arguments.len() == 1
                    && matches!(storage[*function].kind, ExpressionKind::Global { .. })
            }
            _ => false,
        };

        let result = match storage[root].kind {
            ExpressionKind::Abstraction { .. }
            | ExpressionKind::UncurriedAbstraction { .. }
            | ExpressionKind::Literal { .. }
            | ExpressionKind::Global { .. } => self.evaluate(&environment, root)?,
            ref kind
                if selection
                    || matches!(
                        global.id,
                        GlobalId::Generated(..) | GlobalId::Instance(InstanceIdentity::Derived(..))
                    )
                    || matches!(
                        kind,
                        ExpressionKind::Record { .. } | ExpressionKind::Construct { .. }
                    ) =>
            {
                if !self.scratch.active.insert(global.id) {
                    return None;
                }
                let result = self.evaluate(&environment, root);
                self.scratch.active.remove(&global.id);
                result?
            }
            _ => return None,
        };

        if selection {
            let Value::Method { hint, member } = &self.values[result] else { return None };
            if let InlineHint::Explicit(minimum) = hint {
                if arity < *minimum {
                    return None;
                }

                if matches!(&self.values[*member], Value::Global { .. }) && self.stable(*member) {
                    self.progress.forced = true;
                    return Some(*member);
                }
            }
        }

        let directives = self.definitions.directives;
        if self.definitions.closure_uses.contains_key(&global.id)
            && let Value::Call { function, arguments, uncurried: false, .. } = &self.values[result]
            && let Value::Global { global: head } = &self.values[*function]
            && let Some(module) = self.definitions.module(self.context, file(head.id))
            && let Some(InlineHint::Explicit(minimum) | InlineHint::Preferred(minimum)) =
                directives.imported(module, head)
            && arguments.len() < minimum
            && arguments.len() + arity >= minimum
            && arguments.iter().all(|argument| self.stable(*argument))
        {
            return Some(result);
        }

        if !self.stable(result) {
            if matches!(self.values[result], Value::Record { .. }) {
                self.scratch.records.insert(global.id, result);
            }

            return None;
        }

        let result = match &self.values[result] {
            Value::Saved { inner, .. }
                if matches!(&self.values[*inner], Value::Record { .. } | Value::Closure { .. }) =>
            {
                *inner
            }
            _ => result,
        };
        let result = self.methods(global, &[], result);
        protect(self.values, self.scratch, result, usize::MAX)?;

        Some(result)
    }
}
