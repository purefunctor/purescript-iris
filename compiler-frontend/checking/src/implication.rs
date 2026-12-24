//! Implements the implication tree for constraint collection.

use std::collections::VecDeque;
use std::ops::{Index, IndexMut};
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
pub struct ImplicationPosition {
    implication: ImplicationId,
    wanted: usize,
    patterns: usize,
    children: usize,
}

#[derive(Clone, Copy)]
pub struct ImplicationEntries {
    start: ImplicationPosition,
    end: ImplicationPosition,
}

impl ImplicationEntries {
    pub fn after_adopting(self, preceding: ImplicationEntries) -> ImplicationEntries {
        let ImplicationEntries { start, end } = self;
        let ImplicationEntries { start: removed_start, end: removed_end } = preceding;

        let shift = |position: ImplicationPosition| ImplicationPosition {
            implication: position.implication,
            wanted: position.wanted - (removed_end.wanted - removed_start.wanted),
            patterns: position.patterns - (removed_end.patterns - removed_start.patterns),
            children: position.children - (removed_end.children - removed_start.children),
        };

        ImplicationEntries { start: shift(start), end: shift(end) }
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

    pub fn position(&self) -> ImplicationPosition {
        let implication = &self[self.current];
        ImplicationPosition {
            implication: self.current,
            wanted: implication.wanted.len(),
            patterns: implication.patterns.len(),
            children: implication.children.len(),
        }
    }

    pub fn entries_since(&self, start: ImplicationPosition) -> ImplicationEntries {
        let end = self.position();
        debug_assert_eq!(start.implication, end.implication);
        ImplicationEntries { start, end }
    }

    pub fn adopt(&mut self, entries: ImplicationEntries) -> Option<ImplicationId> {
        let ImplicationEntries { start, end } = entries;
        let current = self.current;

        if start.implication == current {
            return None;
        }

        let source = &mut self[start.implication];
        let wanted = source.wanted.drain(start.wanted..end.wanted).collect::<Vec<_>>();
        let patterns = source.patterns.drain(start.patterns..end.patterns).collect::<Vec<_>>();
        let children = source.children.drain(start.children..end.children).collect::<Vec<_>>();

        for &child in &children {
            self[child].parent = Some(current);
        }

        let target = &mut self[current];
        target.wanted.extend(wanted);
        target.patterns.extend(patterns);
        target.children.extend(children);

        Some(current)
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
