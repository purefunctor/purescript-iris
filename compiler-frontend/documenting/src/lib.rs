mod annotation;

use std::sync::Arc;

use la_arena::Idx;

use indexing::{DeriveItemId, InstanceItemId, TermItemId, TypeItemId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDocumentation<Id> {
    count: usize,
    entries: Vec<(Id, String)>,
}

impl<Id> Default for ItemDocumentation<Id> {
    fn default() -> Self {
        Self { count: 0, entries: Vec::new() }
    }
}

impl<Item> ItemDocumentation<Idx<Item>> {
    pub fn get(&self, id: &Idx<Item>) -> Option<&str> {
        if id.into_raw().into_u32() as usize >= self.count {
            return None;
        }
        let found = self.entries.binary_search_by_key(id, |(id, _)| *id);
        Some(found.map_or("", |position| self.entries[position].1.as_str()))
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DocumentedModule {
    pub documentation: String,
    pub terms: ItemDocumentation<TermItemId>,
    pub types: ItemDocumentation<TypeItemId>,
    pub instances: ItemDocumentation<InstanceItemId>,
    pub derives: ItemDocumentation<DeriveItemId>,
}

pub fn unannotated_module(
    source: &str,
    indexed: &indexing::IndexedModule,
) -> Option<Arc<DocumentedModule>> {
    if memchr::memchr_iter(b'|', source.as_bytes())
        .any(|pipe| source[..pipe].trim_end_matches(' ').ends_with("--"))
    {
        return None;
    }
    Some(Arc::new(DocumentedModule {
        documentation: String::new(),
        terms: ItemDocumentation { count: indexed.items.iter_terms().len(), entries: Vec::new() },
        types: ItemDocumentation { count: indexed.items.iter_types().len(), entries: Vec::new() },
        instances: ItemDocumentation {
            count: indexed.items.iter_instances().len(),
            entries: Vec::new(),
        },
        derives: ItemDocumentation {
            count: indexed.items.iter_derives().len(),
            entries: Vec::new(),
        },
    }))
}

pub fn document_module(
    source: &str,
    parsed: &parsing::ParsedModule,
    stabilized: &stabilizing::StabilizedModule,
    indexed: &indexing::IndexedModule,
) -> Arc<DocumentedModule> {
    let root = parsed.syntax_node();

    let annotations = annotation::Annotations::new(source, &root);
    let documentation = annotation::module_documentation(source, parsed);

    let terms = document_items(indexed.items.iter_terms(), |item| {
        annotation::term_documentation(stabilized, &annotations, item)
    });

    let types = document_items(indexed.items.iter_types(), |item| {
        annotation::type_documentation(stabilized, &annotations, item)
    });

    let instances = document_items(indexed.items.iter_instances(), |item| {
        annotation::instance_documentation(stabilized, &annotations, item.id)
    });

    let derives = document_items(indexed.items.iter_derives(), |item| {
        annotation::derive_documentation(stabilized, &annotations, item.id)
    });

    Arc::new(DocumentedModule { documentation, terms, types, instances, derives })
}

fn document_items<Id, Item>(
    items: impl ExactSizeIterator<Item = (Id, Item)>,
    document: impl Fn(Item) -> String,
) -> ItemDocumentation<Id> {
    let count = items.len();
    let entries = items.filter_map(|(id, item)| {
        let documentation = document(item);
        (!documentation.is_empty()).then_some((id, documentation))
    });
    let entries = entries.collect();
    ItemDocumentation { count, entries }
}
