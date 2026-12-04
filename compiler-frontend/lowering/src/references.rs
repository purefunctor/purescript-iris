use std::sync::OnceLock;

use files::FileId;
use indexing::{DeriveId, InfixId, InstanceId, TermItemId, TypeItemId};
use la_arena::Idx;

use crate::{
    BinderId, BinderKind, ExpressionId, ExpressionKind, LoweredModule, LoweredTree, RecordPunId,
    TermOperatorId, TermVariableResolution, TypeId, TypeKind, TypeOperatorId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TermReference {
    Expression(ExpressionId),
    RecordPun(RecordPunId),
    Binder(BinderId),
    Operator(TermOperatorId),
    Infix(InfixId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TypeReference {
    Type(TypeId),
    Operator(TypeOperatorId),
    Infix(InfixId),
    Instance(InstanceId),
    Derive(DeriveId),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ReferenceIndex {
    terms: ReferenceList<TermItemId, TermReference>,
    types: ReferenceList<TypeItemId, TypeReference>,
}

impl ReferenceIndex {
    pub(crate) fn term(&mut self, item: (FileId, TermItemId), reference: TermReference) {
        self.terms.declarations.push((item, reference));
    }

    pub(crate) fn type_(&mut self, item: (FileId, TypeItemId), reference: TypeReference) {
        self.types.declarations.push((item, reference));
    }
}

impl LoweredModule {
    pub fn references_of_term(&self, file_id: FileId, term_id: TermItemId) -> &[TermReference] {
        self.references
            .terms
            .sorted(|entries| collect_term_references(&self.tree, entries))
            .of((file_id, term_id))
    }

    pub fn references_of_type(&self, file_id: FileId, type_id: TypeItemId) -> &[TypeReference] {
        self.references
            .types
            .sorted(|entries| collect_type_references(&self.tree, entries))
            .of((file_id, type_id))
    }
}

#[derive(Debug)]
struct ReferenceList<Id, Reference> {
    declarations: Vec<((FileId, Id), Reference)>,
    index: OnceLock<ItemReferences<(FileId, Id), Reference>>,
}

impl<Id, R> Default for ReferenceList<Id, R> {
    fn default() -> Self {
        ReferenceList { declarations: Vec::new(), index: OnceLock::new() }
    }
}

impl<I, R: Copy + Ord> ReferenceList<Idx<I>, R> {
    fn sorted(
        &self,
        collect: impl Fn(&mut Vec<((FileId, Idx<I>), R)>),
    ) -> &ItemReferences<(FileId, Idx<I>), R> {
        let build = || {
            let mut entries = self.declarations.clone();
            collect(&mut entries);
            ItemReferences::new(entries)
        };
        let sorted = self.index.get_or_init(&build);
        debug_assert!(*sorted == build());
        sorted
    }
}

impl<I, R: Copy + Ord> PartialEq for ReferenceList<Idx<I>, R> {
    fn eq(&self, other: &ReferenceList<Idx<I>, R>) -> bool {
        self.declarations == other.declarations
    }
}

impl<I, R: Copy + Ord> Eq for ReferenceList<Idx<I>, R> {}

#[derive(Debug, PartialEq, Eq)]
struct ItemReferences<Item, Reference> {
    items: Vec<(Item, usize)>,
    references: Vec<Reference>,
}

impl<I, Reference> ItemReferences<(FileId, Idx<I>), Reference>
where
    Reference: Copy + Ord,
{
    fn new(
        mut entries: Vec<((FileId, Idx<I>), Reference)>,
    ) -> ItemReferences<(FileId, Idx<I>), Reference> {
        entries.sort_unstable_by_key(|&((file, item), _)| {
            (u64::from(file.into_raw()) << 32) | u64::from(item.into_raw().into_u32())
        });
        let mut items = Vec::new();
        let mut references = Vec::with_capacity(entries.len());
        for group in entries.chunk_by(|a, b| a.0 == b.0) {
            let start = references.len();
            references.extend(group.iter().map(|&(_, reference)| reference));
            references[start..].sort_unstable();
            items.push((group[0].0, references.len()));
        }

        ItemReferences { items, references }
    }

    fn of(&self, item: (FileId, Idx<I>)) -> &[Reference] {
        match self.items.binary_search_by_key(&item, |(item, _)| *item) {
            Ok(index) => {
                let start = index.checked_sub(1).map_or(0, |prev| self.items[prev].1);
                &self.references[start..self.items[index].1]
            }
            Err(_) => &[],
        }
    }
}

fn collect_term_references(
    tree: &LoweredTree,
    terms: &mut Vec<((FileId, TermItemId), TermReference)>,
) {
    for (id, kind) in tree.iter_expression() {
        let resolution = match kind {
            ExpressionKind::Constructor { resolution }
            | ExpressionKind::OperatorName { resolution } => *resolution,
            ExpressionKind::Variable {
                resolution: Some(TermVariableResolution::Reference(file_id, term_id)),
            } => Some((*file_id, *term_id)),
            _ => None,
        };
        if let Some(item) = resolution {
            terms.push((item, TermReference::Expression(id)));
        }
    }

    for (id, resolution) in tree.iter_expression_pun() {
        if let TermVariableResolution::Reference(file_id, term_id) = resolution {
            terms.push(((file_id, term_id), TermReference::RecordPun(id)));
        }
    }

    for (id, kind) in tree.iter_binder() {
        if let BinderKind::Constructor { resolution: Some(item), .. } = kind {
            terms.push((*item, TermReference::Binder(id)));
        }
    }

    for (id, file_id, term_id) in tree.iter_term_operator() {
        terms.push(((file_id, term_id), TermReference::Operator(id)));
    }
}

fn collect_type_references(
    tree: &LoweredTree,
    types: &mut Vec<((FileId, TypeItemId), TypeReference)>,
) {
    for (id, kind) in tree.iter_type() {
        if let TypeKind::Constructor { resolution: Some(item) }
        | TypeKind::Operator { resolution: Some(item) } = kind
        {
            types.push((*item, TypeReference::Type(id)));
        }
    }

    for (id, file_id, type_id) in tree.iter_type_operator() {
        types.push(((file_id, type_id), TypeReference::Operator(id)));
    }
}
