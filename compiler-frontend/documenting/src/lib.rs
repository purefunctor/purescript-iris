mod annotation;

use std::hash::Hash;
use std::sync::Arc;

use rustc_hash::FxHashMap;

use indexing::{DeriveItemId, InstanceItemId, TermItemId, TypeItemId};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DocumentedModule {
    pub documentation: String,
    pub terms: FxHashMap<TermItemId, String>,
    pub types: FxHashMap<TypeItemId, String>,
    pub instances: FxHashMap<InstanceItemId, String>,
    pub derives: FxHashMap<DeriveItemId, String>,
}

pub fn document_module(
    source: &str,
    parsed: &parsing::ParsedModule,
    stabilized: &stabilizing::StabilizedModule,
    indexed: &indexing::IndexedModule,
) -> Arc<DocumentedModule> {
    let root = parsed.syntax_node();

    let annotations = annotation::Annotations::new(source, &root);
    let has_comments = source.contains("--");
    let documentation =
        if has_comments { annotation::module_documentation(source, parsed) } else { String::new() };

    let terms = document_items(indexed.items.iter_terms(), has_comments, |item| {
        annotation::term_documentation(stabilized, &annotations, item)
    });

    let types = document_items(indexed.items.iter_types(), has_comments, |item| {
        annotation::type_documentation(stabilized, &annotations, item)
    });

    let instances = document_items(indexed.items.iter_instances(), has_comments, |item| {
        annotation::instance_documentation(stabilized, &annotations, item.id)
    });

    let derives = document_items(indexed.items.iter_derives(), has_comments, |item| {
        annotation::derive_documentation(stabilized, &annotations, item.id)
    });

    Arc::new(DocumentedModule { documentation, terms, types, instances, derives })
}

fn document_items<Id: Eq + Hash, Item>(
    items: impl Iterator<Item = (Id, Item)>,
    has_comments: bool,
    document: impl Fn(Item) -> String,
) -> FxHashMap<Id, String> {
    if has_comments {
        items.map(|(id, item)| (id, document(item))).collect()
    } else {
        items.map(|(id, _)| (id, String::new())).collect()
    }
}
