//! Implements the implication tree for constraint collection.

use std::collections::VecDeque;
use std::ops::{Index, IndexMut, Range};
use std::sync::Arc;

use smol_str::SmolStr;

use crate::core::TypeId;
use crate::error::ErrorCrumb;
use crate::evidence::{Evidence, EvidenceVarId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patterns {
    pub patterns: Arc<[SmolStr]>,
    pub crumbs: Arc<[ErrorCrumb]>,
}

/// A unique identifier for an implication scope.
pub type ImplicationId = u32;

#[derive(Clone)]
pub struct GivenConstraint {
    pub constraint: TypeId,
    pub evidence: Evidence,
}

#[derive(Clone)]
pub struct WantedConstraint {
    pub constraint: TypeId,
    pub evidence: EvidenceVarId,
    pub crumbs: Arc<[ErrorCrumb]>,
}

/// A node in the implication tree.
#[derive(Default)]
pub struct Implication {
    pub given: Vec<GivenConstraint>,
    pub wanted: VecDeque<WantedConstraint>,
    pub patterns: Vec<Patterns>,
    pub children: Vec<ImplicationId>,
    pub parent: Option<ImplicationId>,
}

impl Implication {
    pub fn new(parent: Option<ImplicationId>) -> Implication {
        Implication { parent, ..Implication::default() }
    }
}

#[derive(Clone, Copy)]
pub struct ImplicationMark {
    wanted: usize,
    patterns: usize,
    children: usize,
}

impl ImplicationMark {
    pub fn after_enclosing(self, Range { start, end }: Range<ImplicationMark>) -> ImplicationMark {
        ImplicationMark {
            wanted: self.wanted - (end.wanted - start.wanted),
            patterns: self.patterns - (end.patterns - start.patterns),
            children: self.children - (end.children - start.children) + 1,
        }
    }
}

/// Keeps track of implications for the type checker.
pub struct Implications {
    nodes: Vec<Implication>,
    current: ImplicationId,
}

impl Implications {
    pub fn new() -> Self {
        Implications { nodes: vec![Implication::new(None)], current: 0 }
    }

    pub fn current(&self) -> ImplicationId {
        self.current
    }

    pub fn current_mut(&mut self) -> &mut Implication {
        &mut self.nodes[self.current as usize]
    }

    pub fn push(&mut self) -> ImplicationId {
        let parent = self.current;
        let id = self.nodes.len() as ImplicationId;
        self.nodes.push(Implication::new(Some(parent)));
        self.nodes[parent as usize].children.push(id);
        self.current = id;
        id
    }

    pub fn pop(&mut self, implication: ImplicationId) {
        debug_assert_eq!(implication, self.current);
        let parent =
            self[implication].parent.expect("invariant violated: missing implication parent");
        self.current = parent;
    }

    pub fn enter(&mut self, implication: ImplicationId) {
        self.current = implication;
    }

    pub fn mark(&self) -> ImplicationMark {
        let Implication { wanted, patterns, children, .. } = &self[self.current];
        ImplicationMark { wanted: wanted.len(), patterns: patterns.len(), children: children.len() }
    }

    pub fn enclose(&mut self, Range { start, end }: Range<ImplicationMark>) -> ImplicationId {
        let id = self.nodes.len() as ImplicationId;
        let mut enclosed = Implication::new(Some(self.current));

        let current = self.current_mut();
        enclosed.wanted.extend(current.wanted.drain(start.wanted..end.wanted));
        enclosed.patterns.extend(current.patterns.drain(start.patterns..end.patterns));
        enclosed.children.extend(current.children.splice(start.children..end.children, [id]));

        for &child in &enclosed.children {
            self[child].parent = Some(id);
        }

        self.nodes.push(enclosed);
        id
    }
}

impl Default for Implications {
    fn default() -> Implications {
        Implications::new()
    }
}

impl Index<ImplicationId> for Implications {
    type Output = Implication;

    fn index(&self, index: ImplicationId) -> &Self::Output {
        &self.nodes[index as usize]
    }
}

impl IndexMut<ImplicationId> for Implications {
    fn index_mut(&mut self, index: ImplicationId) -> &mut Self::Output {
        &mut self.nodes[index as usize]
    }
}
