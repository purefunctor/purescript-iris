use files::FileId;
use indexing::{TermItemId, TypeItemId};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
    Associativity, GroupedModule, LoweredModule, LoweringError, TermItemKind, TypeItemKind,
};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct LoweredInterface {
    pub term_operators: FxHashMap<TermItemId, OperatorInterface<TermItemId>>,
    pub type_operators: FxHashMap<TypeItemId, OperatorInterface<TypeItemId>>,
    pub constructor_arities: FxHashMap<TermItemId, usize>,
    pub recursive_synonyms: FxHashSet<TypeItemId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorInterface<ItemId> {
    pub associativity: Option<Associativity>,
    pub precedence: Option<u8>,
    pub resolution: Option<(FileId, ItemId)>,
}

impl LoweredInterface {
    pub fn new(lowered: &LoweredModule, grouped: &GroupedModule) -> LoweredInterface {
        let mut interface = LoweredInterface::default();
        for (term_id, kind) in lowered.tree.term_items.iter() {
            match *kind {
                TermItemKind::Operator { associativity, precedence, resolution } => {
                    let operator = OperatorInterface { associativity, precedence, resolution };
                    interface.term_operators.insert(term_id, operator);
                }
                TermItemKind::Constructor { ref arguments } => {
                    interface.constructor_arities.insert(term_id, arguments.len());
                }
                TermItemKind::ClassMember { .. }
                | TermItemKind::Foreign { .. }
                | TermItemKind::Value { .. } => {}
            }
        }
        for (type_id, kind) in lowered.tree.type_items.iter() {
            if let TypeItemKind::Operator { associativity, precedence, resolution } = *kind {
                let operator = OperatorInterface { associativity, precedence, resolution };
                interface.type_operators.insert(type_id, operator);
            }
        }
        for error in &grouped.cycle_errors {
            if let LoweringError::RecursiveSynonym(recursive) = error {
                interface.recursive_synonyms.extend(recursive.group.iter().copied());
            }
        }
        interface
    }
}
