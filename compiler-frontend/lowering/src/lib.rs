#[macro_use]
mod recover;

mod algorithm;

pub mod error;
pub mod literal;
pub mod references;
pub mod scope;
pub mod source;
pub mod tree;

use std::hash::Hash;
use std::slice;
use std::sync::Arc;

pub use error::*;
pub use literal::StringLiteral;
pub use references::*;
pub use scope::*;
pub use source::*;
pub use tree::*;

use files::FileId;
use indexing::{
    DeriveItemId, IndexedModule, InstanceItemId, InstanceSourceItemId, TermItemId, TypeItemId,
};
use la_arena::{Idx, RawIdx};
use petgraph::algo::TarjanScc;
use petgraph::prelude::{DiGraph, DiGraphMap, NodeIndex};
use resolving::ResolvedModule;
use rustc_hash::{FxBuildHasher, FxHashSet};
use stabilizing::StabilizedModule;
use syntax::cst;

#[derive(Debug, PartialEq, Eq)]
pub struct LoweredModule {
    pub tree: LoweredTree,
    references: ReferenceIndex,
    pub graph: LoweringGraph,
    pub nodes: LoweringGraphNodes,
    pub term_edges: FxHashSet<(TermItemId, TermItemId)>,
    pub type_edges: FxHashSet<(TypeItemId, TypeItemId)>,
    pub kind_edges: FxHashSet<(TypeItemId, TypeItemId)>,
    pub synonym_edges: FxHashSet<(TypeItemId, TypeItemId)>,
    pub errors: Vec<LoweringError>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct GroupedModule {
    pub term_scc: Vec<Scc<TermItemId>>,
    pub type_scc: Vec<Scc<TypeItemId>>,
    pub instance_items: Vec<InstanceItemId>,
    pub derive_items: Vec<DeriveItemId>,
    pub instance_sources: Vec<InstanceSourceItemId>,
    pub cycle_errors: Vec<LoweringError>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scc<T> {
    /// Non-recursive
    Base(T),
    /// Recursive
    Recursive(T),
    /// Mutually-recursive
    Mutual(Vec<T>),
}

impl<T> Scc<T> {
    pub fn as_slice(&self) -> &[T] {
        match self {
            Scc::Base(item) | Scc::Recursive(item) => slice::from_ref(item),
            Scc::Mutual(items) => items.as_slice(),
        }
    }

    pub fn is_recursive(&self) -> bool {
        matches!(self, Scc::Recursive(..) | Scc::Mutual(..))
    }
}

pub fn lower_module(
    file_id: FileId,
    source: &str,
    module: &cst::Module,
    prim: &ResolvedModule,
    stabilized: &StabilizedModule,
    indexed: &IndexedModule,
    resolved: &ResolvedModule,
) -> LoweredModule {
    let algorithm::State {
        tree,
        references,
        graph,
        nodes,
        term_edges,
        type_edges,
        kind_edges,
        synonym_edges,
        errors,
        ..
    } = algorithm::lower_module(file_id, source, module, prim, stabilized, indexed, resolved);

    LoweredModule {
        tree,
        references,
        graph,
        nodes,
        term_edges,
        type_edges,
        kind_edges,
        synonym_edges,
        errors,
    }
}

pub fn group_module(indexed: &IndexedModule, lowered: &LoweredModule) -> GroupedModule {
    let term_nodes = || indexed.items.iter_terms().map(|(id, _)| id);
    let type_nodes = || indexed.items.iter_types().map(|(id, _)| id);

    let term_scc = compute_scc(term_nodes(), &lowered.term_edges);
    let type_scc = compute_scc(type_nodes(), &lowered.type_edges);
    let instance_items = indexed.items.iter_instances().map(|(id, _)| id).collect();
    let derive_items = indexed.items.iter_derives().map(|(id, _)| id).collect();
    let instance_sources = indexed.items.instance_sources().to_vec();

    let kind_cycles = find_cycles(type_nodes(), &lowered.kind_edges);
    let synonym_cycles = find_cycles(type_nodes(), &lowered.synonym_edges);

    let kind_cycles = kind_cycles
        .into_iter()
        .map(|group| LoweringError::RecursiveKinds(RecursiveGroup { group }));

    let synonym_cycles = synonym_cycles
        .into_iter()
        .map(|group| LoweringError::RecursiveSynonym(RecursiveGroup { group }));

    let cycle_errors = kind_cycles.chain(synonym_cycles).collect();
    GroupedModule {
        term_scc,
        type_scc,
        instance_items,
        derive_items,
        instance_sources,
        cycle_errors,
    }
}

fn compute_scc<T>(
    nodes: impl Iterator<Item = Idx<T>>,
    edges: &FxHashSet<(Idx<T>, Idx<T>)>,
) -> Vec<Scc<Idx<T>>> {
    if edges.is_empty() {
        return nodes.map(Scc::Base).collect();
    }
    let count = nodes.count();
    let graph = item_graph(count, edges);
    let mut groups = Vec::with_capacity(count);
    TarjanScc::new().run(&graph, |component| {
        groups.push(match component {
            &[single] if graph.contains_edge(single, single) => {
                Scc::Recursive(item_id(single.index() as u32))
            }
            &[single] => Scc::Base(item_id(single.index() as u32)),
            group => Scc::Mutual(group.iter().map(|index| item_id(index.index() as u32)).collect()),
        });
    });
    groups
}

fn find_cycles<T>(
    nodes: impl Iterator<Item = Idx<T>>,
    edges: &FxHashSet<(Idx<T>, Idx<T>)>,
) -> Vec<Arc<[Idx<T>]>> {
    if edges.is_empty() {
        return Vec::new();
    }
    let graph = item_graph(nodes.count(), edges);
    let mut cycles = Vec::new();
    TarjanScc::new().run(&graph, |component| {
        if !matches!(component, [single] if !graph.contains_edge(*single, *single)) {
            cycles.push(component.iter().map(|index| item_id(index.index() as u32)).collect());
        }
    });
    cycles
}

fn item_id<T>(index: u32) -> Idx<T> {
    Idx::from_raw(RawIdx::from_u32(index))
}

fn item_graph<T>(count: usize, edges: &FxHashSet<(Idx<T>, Idx<T>)>) -> DiGraph<(), ()> {
    let mut graph = DiGraph::with_capacity(count, edges.len());
    for _ in 0..count {
        graph.add_node(());
    }
    let edges: Vec<_> = edges.iter().copied().collect();
    for (from, to) in edges.into_iter().rev() {
        graph.add_edge(
            NodeIndex::from(from.into_raw().into_u32()),
            NodeIndex::from(to.into_raw().into_u32()),
            (),
        );
    }
    graph
}

fn graph_components<N>(graph: &DiGraphMap<N, (), FxBuildHasher>) -> Vec<Scc<N>>
where
    N: Copy + Ord + Hash,
{
    let mut components = Vec::with_capacity(graph.node_count());
    TarjanScc::new().run(graph, |component| {
        components.push(match component {
            [single] if !graph.contains_edge(*single, *single) => Scc::Base(*single),
            [single] => Scc::Recursive(*single),
            _ => Scc::Mutual(component.to_vec()),
        });
    });
    components
}
