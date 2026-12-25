use building_types::QueryResult;
use indexing::InstanceSourceItemId;

use crate::context::CheckContext;
use crate::core::walk::{TypeWalker, WalkAction, walk_type};
use crate::core::{Name, Type, TypeFlags, TypeId};
use crate::state::CheckState;
use crate::tree::{CheckedTree, TermDeclarationKind, TypeDeclarationKind};
use crate::{DictionaryInterface, ExternalQueries};

#[derive(Default)]
struct CollectNames {
    names: Vec<Name>,
}

impl TypeWalker for CollectNames {
    fn visit<Q: ExternalQueries>(
        &mut self,
        _state: &mut CheckState,
        context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<WalkAction> {
        match *t {
            Type::Forall(binder, _) => self.names.push(context.lookup_forall_binder(binder).name),
            Type::Rigid(name, _, _) => self.names.push(name),
            _ => {}
        }
        Ok(WalkAction::Continue)
    }

    fn may_visit(&self, flags: TypeFlags) -> bool {
        flags.has_rigid()
    }
}

pub(crate) fn expose_names<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    type_id: TypeId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    if state.checked.local_names.is_empty() {
        return Ok(());
    }

    let mut collected = CollectNames::default();
    walk_type(state, context, type_id, &mut collected)?;
    for name in collected.names {
        if let Some(text) = state.checked.local_names.remove(&name) {
            state.checked.names.insert(name, text);
        }
    }
    Ok(())
}

pub(crate) fn finish_interface<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let tree = &state.checked.tree;

    let mut newtype_fields = Vec::new();
    for (type_id, declaration) in tree.iter_types() {
        if let TypeDeclarationKind::Newtype(data) = &tree[declaration].declaration {
            let field = match *data.constructors {
                [constructor] => match &tree[constructor].kind {
                    TermDeclarationKind::Constructor(constructor) => match *constructor.arguments {
                        [field] => Some(field),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            };
            newtype_fields.push((type_id, field));
        }
    }

    let constructor_arities = tree.iter_terms().filter_map(|(term_id, declaration)| {
        let TermDeclarationKind::Constructor(constructor) = &tree[declaration].kind else {
            return None;
        };
        Some((term_id, constructor.arguments.len()))
    });
    let constructor_arities = constructor_arities.collect();

    let dictionaries = context.grouped.instance_sources.iter();
    let dictionaries = dictionaries.map(|&source| dictionary_interface(tree, source));
    let dictionaries = dictionaries.collect();

    state.checked.newtype_fields.extend(newtype_fields);
    state.checked.constructor_arities = constructor_arities;
    state.checked.dictionaries = dictionaries;

    if cfg!(debug_assertions) {
        assert_names_exposed(state, context)?;
    }
    Ok(())
}

fn dictionary_interface(
    tree: &CheckedTree,
    source: InstanceSourceItemId,
) -> Option<DictionaryInterface> {
    let declaration = match source {
        InstanceSourceItemId::Instance(item_id) => tree.lookup_instance(item_id),
        InstanceSourceItemId::Derive(item_id) => tree.lookup_derive(item_id),
    };
    let declaration = &tree[declaration?];
    let TermDeclarationKind::Instance(instance) = &declaration.kind else { return None };
    Some(DictionaryInterface { type_id: declaration.type_id, class: instance.class })
}

fn assert_names_exposed<Q>(state: &mut CheckState, context: &CheckContext<Q>) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let interface = &state.checked.interface;
    let mut types = Vec::new();
    let mut collected = CollectNames::default();

    types.extend(interface.type_item_kinds.values().copied());
    types.extend(interface.term_item_types.values().copied());
    types.extend(interface.newtype_fields.values().copied().flatten());
    types.extend(interface.dictionaries.iter().flatten().map(|dictionary| dictionary.type_id));

    let data = interface.data_declarations.values().flat_map(|data| data.type_parameters.iter());
    let classes = interface.classes.values();
    let classes =
        classes.flat_map(|class| class.kind_binders.iter().chain(&*class.type_parameters));
    for &binder in data.chain(classes) {
        let binder = context.lookup_forall_binder(binder);
        collected.names.push(binder.name);
        types.push(binder.kind);
    }
    for synonym in interface.synonyms.values() {
        types.extend([synonym.kind, synonym.expansion]);
        collected.names.extend(synonym.parameters.iter().map(|parameter| parameter.name));
        types.extend(synonym.parameters.iter().map(|parameter| parameter.kind));
    }
    for class in interface.classes.values() {
        types.push(class.canonical);
        types.extend(class.superclasses.iter().map(|superclass| superclass.constraint));
        types.extend(class.members.iter().map(|member| member.field_type));
    }
    for instance in interface.instances.values().chain(interface.derived_instances.values()) {
        types.extend([instance.signature, instance.matchable]);
    }

    for type_id in types {
        walk_type(state, context, type_id, &mut collected)?;
    }
    for name in collected.names {
        assert!(
            !state.checked.local_names.contains_key(&name),
            "invariant violated: the checked interface mentions the local name {name:?}",
        );
    }
    Ok(())
}
