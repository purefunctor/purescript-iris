use std::ops;

use smol_str::SmolStr;

use crate::{
    DeriveId, DeriveItemId, ExportKind, IndexedDeriveItem, IndexedInstanceItem, IndexedModule,
    IndexedTermItemKind, IndexedTypeItemKind, InstanceChainId, InstanceId, InstanceItemId,
    InstanceSourceItemId, TermItemId, TypeItemId,
};

#[derive(Debug, PartialEq, Eq)]
pub struct IndexedInterface {
    pub name: Option<SmolStr>,
    pub kind: ExportKind,
    terms: Box<[TermInterface]>,
    types: Box<[TypeInterface]>,
    instances: Box<[IndexedInstanceItem]>,
    derives: Box<[IndexedDeriveItem]>,
    instance_sources: Box<[InstanceSourceItemId]>,
    instance_chains: Box<[(InstanceId, InstanceChainId, u32)]>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TermInterface {
    pub name: Option<SmolStr>,
    pub kind: TermInterfaceKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermInterfaceKind {
    ClassMember { parent: TypeItemId },
    Constructor { type_id: Option<TypeItemId>, exported: bool },
    Foreign,
    Operator,
    Value,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TypeInterface {
    pub name: Option<SmolStr>,
    pub kind: TypeInterfaceKind,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TypeInterfaceKind {
    Data { constructors: Box<[TermItemId]> },
    Newtype { constructors: Box<[TermItemId]> },
    Synonym,
    Class { members: Box<[TermItemId]> },
    Foreign,
    Operator,
}

impl IndexedInterface {
    pub fn new(indexed: &IndexedModule) -> IndexedInterface {
        let terms = indexed.items.terms.values().map(|item| {
            let kind = match item.kind {
                IndexedTermItemKind::ClassMember { parent, .. } => {
                    TermInterfaceKind::ClassMember { parent }
                }
                IndexedTermItemKind::Constructor { type_id, .. } => {
                    TermInterfaceKind::Constructor { type_id, exported: item.exported }
                }
                IndexedTermItemKind::Foreign { .. } => TermInterfaceKind::Foreign,
                IndexedTermItemKind::Operator { .. } => TermInterfaceKind::Operator,
                IndexedTermItemKind::Value { .. } => TermInterfaceKind::Value,
            };
            TermInterface { name: item.name.clone(), kind }
        });
        let types = indexed.items.types.values().map(|item| {
            let kind = match &item.kind {
                IndexedTypeItemKind::Data { constructors, .. } => {
                    TypeInterfaceKind::Data { constructors: constructors.as_slice().into() }
                }
                IndexedTypeItemKind::Newtype { constructors, .. } => {
                    TypeInterfaceKind::Newtype { constructors: constructors.as_slice().into() }
                }
                IndexedTypeItemKind::Synonym { .. } => TypeInterfaceKind::Synonym,
                IndexedTypeItemKind::Class { members, .. } => {
                    TypeInterfaceKind::Class { members: members.as_slice().into() }
                }
                IndexedTypeItemKind::Foreign { .. } => TypeInterfaceKind::Foreign,
                IndexedTypeItemKind::Operator { .. } => TypeInterfaceKind::Operator,
            };
            TypeInterface { name: item.name.clone(), kind }
        });
        IndexedInterface {
            name: indexed.name.clone(),
            kind: indexed.kind,
            terms: terms.collect(),
            types: types.collect(),
            instances: indexed.items.instances.values().cloned().collect(),
            derives: indexed.items.derives.values().cloned().collect(),
            instance_sources: indexed.items.instance_sources.as_slice().into(),
            instance_chains: indexed.pairs.instance_chain.as_slice().into(),
        }
    }

    pub fn iter_terms(&self) -> impl Iterator<Item = (TermItemId, &TermInterface)> {
        let terms = self.terms.iter().enumerate();
        terms.map(|(index, term)| (TermItemId::from_raw((index as u32).into()), term))
    }

    pub fn iter_instances(&self) -> impl Iterator<Item = &IndexedInstanceItem> {
        self.instances.iter()
    }

    pub fn instance_sources(&self) -> &[InstanceSourceItemId] {
        &self.instance_sources
    }

    pub fn instance_to_item(&self, id: InstanceId) -> Option<InstanceItemId> {
        let index = self.instances.iter().position(|item| item.id == id)?;
        Some(InstanceItemId::from_raw((index as u32).into()))
    }

    pub fn derive_to_item(&self, id: DeriveId) -> Option<DeriveItemId> {
        let index = self.derives.iter().position(|item| item.id == id)?;
        Some(DeriveItemId::from_raw((index as u32).into()))
    }

    pub fn instance_chain_metadata(&self, id: InstanceId) -> Option<(InstanceChainId, u32)> {
        let index = self.instance_chains.binary_search_by_key(&id, |(id, _, _)| *id).ok()?;
        let (_, chain_id, position) = self.instance_chains[index];
        Some((chain_id, position))
    }

    pub fn data_constructors(&self, id: TypeItemId) -> impl Iterator<Item = TermItemId> + '_ {
        let constructors = match &self[id].kind {
            TypeInterfaceKind::Data { constructors }
            | TypeInterfaceKind::Newtype { constructors } => constructors,
            _ => [].as_slice(),
        };
        constructors.iter().copied()
    }

    pub fn constructor_type(&self, id: TermItemId) -> Option<TypeItemId> {
        let term = self.terms.get(id.into_raw().into_u32() as usize)?;
        let TermInterfaceKind::Constructor { type_id, .. } = term.kind else {
            return None;
        };
        type_id
    }

    pub fn class_members(&self, id: TypeItemId) -> impl Iterator<Item = TermItemId> + '_ {
        let members = match &self[id].kind {
            TypeInterfaceKind::Class { members } => members,
            _ => [].as_slice(),
        };
        members.iter().copied()
    }
}

impl ops::Index<TermItemId> for IndexedInterface {
    type Output = TermInterface;

    fn index(&self, index: TermItemId) -> &TermInterface {
        &self.terms[index.into_raw().into_u32() as usize]
    }
}

impl ops::Index<TypeItemId> for IndexedInterface {
    type Output = TypeInterface;

    fn index(&self, index: TypeItemId) -> &TypeInterface {
        &self.types[index.into_raw().into_u32() as usize]
    }
}

impl ops::Index<InstanceItemId> for IndexedInterface {
    type Output = IndexedInstanceItem;

    fn index(&self, index: InstanceItemId) -> &IndexedInstanceItem {
        &self.instances[index.into_raw().into_u32() as usize]
    }
}

impl ops::Index<DeriveItemId> for IndexedInterface {
    type Output = IndexedDeriveItem;

    fn index(&self, index: DeriveItemId) -> &IndexedDeriveItem {
        &self.derives[index.into_raw().into_u32() as usize]
    }
}
