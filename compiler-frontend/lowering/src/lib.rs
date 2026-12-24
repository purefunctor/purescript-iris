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
use std::sync::Arc;
use std::{iter, slice};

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
use petgraph::algo::TarjanScc;
use petgraph::prelude::DiGraphMap;
use resolving::ResolvedModule;
use rustc_hash::{FxBuildHasher, FxHashSet};
use stabilizing::StabilizedModule;
use syntax::cst;

#[derive(Debug, PartialEq, Eq)]
pub struct LoweredModule {
    pub tree: LoweredTree,
    pub references: ReferenceIndex,
    pub graph: LoweringGraph,
    pub nodes: LoweringGraphNodes,
    pub term_edges: FxHashSet<(TermItemId, TermItemId)>,
    pub type_edges: FxHashSet<(TypeItemId, TypeItemId)>,
    pub kind_edges: FxHashSet<(TypeItemId, TypeItemId)>,
    pub synonym_edges: FxHashSet<(TypeItemId, TypeItemId)>,
    pub superclass_edges: FxHashSet<(TypeItemId, TypeItemId)>,
    pub errors: Vec<LoweringError>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct GroupedModule {
    pub term_scc: Vec<Scc<TermItemId>>,
    pub type_groups: Vec<TypeGroup>,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeGroup {
    Signature(TypeItemId),
    Declarations(Scc<TypeItemId>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum TypeVertex {
    Signature(TypeItemId),
    Definition(TypeItemId),
}

type VertexGraph = DiGraphMap<TypeVertex, (), FxBuildHasher>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KindCycles {
    Relax,
    Report,
}

struct TypeOrder {
    type_groups: Vec<TypeGroup>,
    kind_cycles: Vec<Arc<[TypeItemId]>>,
}

impl TypeOrder {
    fn extend(&mut self, lowered: &LoweredModule, graph: &VertexGraph, on_cycle: KindCycles) {
        for scc in graph_components(graph) {
            let vertices = match scc {
                Scc::Base(TypeVertex::Signature(item)) => {
                    self.type_groups.push(TypeGroup::Signature(item));
                    continue;
                }
                Scc::Base(TypeVertex::Definition(item)) => {
                    self.type_groups.push(TypeGroup::Declarations(Scc::Base(item)));
                    continue;
                }
                Scc::Recursive(vertex) => vec![vertex],
                Scc::Mutual(vertices) => vertices,
            };

            let is_kind_cycle = vertices.iter().any(|vertex| match *vertex {
                TypeVertex::Signature(_) => true,
                TypeVertex::Definition(item) => is_foreign(lowered, item),
            });

            if is_kind_cycle && on_cycle == KindCycles::Relax {
                let relaxed = relax_kind_cycle(lowered, graph, &vertices);
                self.extend(lowered, &relaxed, KindCycles::Report);
                continue;
            }

            let items = vertices.into_iter().map(|vertex| match vertex {
                TypeVertex::Signature(item) | TypeVertex::Definition(item) => item,
            });

            let mut items = items.collect::<Vec<_>>();

            if is_kind_cycle {
                items.sort_unstable();
                items.dedup();
                self.kind_cycles.push(Arc::from(items.as_slice()));
            }

            let scc = match items[..] {
                [item] => Scc::Recursive(item),
                _ => Scc::Mutual(items),
            };

            self.type_groups.push(TypeGroup::Declarations(scc));
        }
    }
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
        graph,
        nodes,
        term_edges,
        type_edges,
        kind_edges,
        synonym_edges,
        superclass_edges,
        errors,
        ..
    } = algorithm::lower_module(file_id, source, module, prim, stabilized, indexed, resolved);

    let references = references::index_references(indexed, &tree);

    LoweredModule {
        tree,
        references,
        graph,
        nodes,
        term_edges,
        type_edges,
        kind_edges,
        synonym_edges,
        superclass_edges,
        errors,
    }
}

pub fn group_module(indexed: &IndexedModule, lowered: &LoweredModule) -> GroupedModule {
    let term_nodes = || indexed.items.iter_terms().map(|(id, _)| id);
    let type_nodes = || indexed.items.iter_types().map(|(id, _)| id);

    let term_scc = compute_scc(term_nodes(), &lowered.term_edges);

    let type_edges = iter::chain(&lowered.type_edges, &lowered.kind_edges);
    let type_scc = compute_scc(type_nodes(), type_edges);
    let has_recursive_types = type_scc.iter().any(Scc::is_recursive);

    let instance_items = indexed.items.iter_instances().map(|(id, _)| id).collect();
    let derive_items = indexed.items.iter_derives().map(|(id, _)| id).collect();
    let instance_sources = indexed.items.instance_sources().to_vec();

    let TypeOrder { type_groups, kind_cycles } = group_types(lowered, type_scc);

    let mut synonym_cycles = find_cycles(type_nodes(), &lowered.synonym_edges);
    synonym_cycles.retain(|synonyms| {
        let in_kind_cycle =
            |cycle: &Arc<[TypeItemId]>| synonyms.iter().all(|synonym| cycle.contains(synonym));
        !kind_cycles.iter().any(in_kind_cycle)
    });

    let kind_cycles = kind_cycles
        .into_iter()
        .map(|group| LoweringError::RecursiveKinds(RecursiveGroup { group }));

    let synonym_cycles = synonym_cycles
        .into_iter()
        .map(|group| LoweringError::RecursiveSynonym(RecursiveGroup { group }));

    let mut cycle_errors: Vec<_> = kind_cycles.chain(synonym_cycles).collect();

    if !lowered.superclass_edges.is_empty() && has_recursive_types {
        let superclass_cycles = find_cycles(type_nodes(), &lowered.superclass_edges);
        let superclass_cycles = superclass_cycles
            .into_iter()
            .map(|group| LoweringError::RecursiveSuperclasses(RecursiveGroup { group }));

        cycle_errors.extend(superclass_cycles);
    }

    GroupedModule {
        term_scc,
        type_groups,
        instance_items,
        derive_items,
        instance_sources,
        cycle_errors,
    }
}

fn group_types(lowered: &LoweredModule, type_scc: Vec<Scc<TypeItemId>>) -> TypeOrder {
    let kind_cycles = type_scc.iter().filter_map(|scc| match *scc {
        Scc::Recursive(item) if lowered.kind_edges.contains(&(item, item)) => {
            Some(Arc::from([item]))
        }
        _ => None,
    });

    let kind_cycles = kind_cycles.collect();

    if !type_scc.iter().any(|scc| has_mutual_signature(lowered, scc)) {
        let type_groups = type_scc.into_iter().map(TypeGroup::Declarations).collect();
        return TypeOrder { type_groups, kind_cycles };
    }

    let mut order = TypeOrder { type_groups: Vec::new(), kind_cycles };

    for scc in type_scc {
        if has_mutual_signature(lowered, &scc) {
            let graph = signature_graph(lowered, scc.as_slice());
            order.extend(lowered, &graph, KindCycles::Relax);
        } else {
            order.type_groups.push(TypeGroup::Declarations(scc));
        }
    }

    order
}

fn has_mutual_signature(lowered: &LoweredModule, scc: &Scc<TypeItemId>) -> bool {
    let Scc::Mutual(items) = scc else {
        return false;
    };

    items.iter().any(|&item| has_signature(lowered, item))
}

fn signature_graph(lowered: &LoweredModule, items: &[TypeItemId]) -> VertexGraph {
    let members = items.iter().copied().collect::<FxHashSet<_>>();
    let is_internal = |&&(item, dependency): &&(TypeItemId, TypeItemId)| {
        members.contains(&item) && members.contains(&dependency)
    };

    let mut graph = VertexGraph::default();

    for &item in items {
        let definition = TypeVertex::Definition(item);
        graph.add_node(definition);

        if has_separate_signature(lowered, item) {
            graph.add_edge(definition, TypeVertex::Signature(item), ());
        }
    }

    let (foreign_edges, signature_edges) = lowered
        .kind_edges
        .iter()
        .filter(is_internal)
        .partition::<Vec<_>, _>(|&&(item, _)| is_foreign(lowered, item));

    let definition_edges = lowered.type_edges.iter().filter(is_internal).chain(foreign_edges);

    for &(item, dependency) in definition_edges {
        let definition = TypeVertex::Definition(item);
        graph.add_edge(definition, TypeVertex::Definition(dependency), ());

        if let Some(target) = operator_target(lowered, dependency) {
            graph.add_edge(definition, TypeVertex::Definition(target), ());
        }
    }

    for &(item, dependency) in signature_edges {
        let vertex = if has_separate_signature(lowered, item) {
            TypeVertex::Signature(item)
        } else {
            TypeVertex::Definition(item)
        };

        graph.add_edge(vertex, kind_vertex(lowered, dependency), ());
    }

    graph
}

fn relax_kind_cycle(
    lowered: &LoweredModule,
    graph: &VertexGraph,
    vertices: &[TypeVertex],
) -> VertexGraph {
    let members = vertices.iter().copied().collect::<FxHashSet<_>>();
    let kind_only = kind_only_vertices(lowered, graph, vertices, &members);
    let mut relaxed = VertexGraph::default();

    for &vertex in vertices {
        relaxed.add_node(vertex);

        let needs_only_kinds = kind_only.contains(&vertex);
        let mut dependencies = graph.neighbors(vertex).collect::<Vec<_>>();

        while let Some(dependency) = dependencies.pop() {
            let dependency = match dependency {
                TypeVertex::Definition(item) if needs_only_kinds => kind_vertex(lowered, item),
                TypeVertex::Definition(_) | TypeVertex::Signature(_) => dependency,
            };

            if !members.contains(&dependency) || relaxed.contains_edge(vertex, dependency) {
                continue;
            }

            relaxed.add_edge(vertex, dependency, ());

            if kind_only.contains(&dependency) && !needs_only_kinds {
                dependencies.extend(graph.neighbors(dependency));
            }
        }
    }

    relaxed
}

fn kind_only_vertices(
    lowered: &LoweredModule,
    graph: &VertexGraph,
    vertices: &[TypeVertex],
    members: &FxHashSet<TypeVertex>,
) -> FxHashSet<TypeVertex> {
    let sources = vertices.iter().copied().filter(|&vertex| match vertex {
        TypeVertex::Signature(_) => true,
        TypeVertex::Definition(item) => {
            is_foreign(lowered, item) || operator_target(lowered, item).is_some()
        }
    });

    let mut pending = sources.collect::<Vec<_>>();
    let mut kind_only = pending.iter().copied().collect::<FxHashSet<_>>();

    while let Some(vertex) = pending.pop() {
        for dependency in graph.neighbors(vertex) {
            if let TypeVertex::Definition(item) = dependency
                && is_synonym(lowered, item)
                && members.contains(&dependency)
                && kind_only.insert(dependency)
            {
                pending.push(dependency);
            }
        }
    }

    kind_only
}

fn has_signature(lowered: &LoweredModule, item: TypeItemId) -> bool {
    lowered.tree.get_type_item_kind(item).is_some_and(|kind| kind.signature().is_some())
}

fn is_foreign(lowered: &LoweredModule, item: TypeItemId) -> bool {
    matches!(lowered.tree.get_type_item_kind(item), Some(TypeItemKind::Foreign { .. }))
}

fn is_synonym(lowered: &LoweredModule, item: TypeItemId) -> bool {
    matches!(lowered.tree.get_type_item_kind(item), Some(TypeItemKind::Synonym { .. }))
}

fn operator_target(lowered: &LoweredModule, item: TypeItemId) -> Option<TypeItemId> {
    match lowered.tree.get_type_item_kind(item) {
        Some(&TypeItemKind::Operator { resolution: Some((_, target)), .. }) => Some(target),
        _ => None,
    }
}

fn has_separate_signature(lowered: &LoweredModule, item: TypeItemId) -> bool {
    has_signature(lowered, item) && !is_foreign(lowered, item)
}

fn kind_vertex(lowered: &LoweredModule, item: TypeItemId) -> TypeVertex {
    if has_separate_signature(lowered, item) && !is_synonym(lowered, item) {
        TypeVertex::Signature(item)
    } else {
        TypeVertex::Definition(item)
    }
}

fn compute_scc<'e, N>(
    nodes: impl Iterator<Item = N>,
    edges: impl IntoIterator<Item = &'e (N, N)>,
) -> Vec<Scc<N>>
where
    N: Copy + Ord + Hash + 'e,
{
    let edges = edges.into_iter();
    if edges.size_hint().1 == Some(0) {
        return nodes.map(Scc::Base).collect();
    }

    graph_components(&build_graph(nodes, edges))
}

fn find_cycles<N>(nodes: impl Iterator<Item = N>, edges: &FxHashSet<(N, N)>) -> Vec<Arc<[N]>>
where
    N: Copy + Ord + Hash,
{
    if edges.is_empty() {
        return Vec::new();
    }

    let graph = build_graph(nodes, edges);

    let mut cycles = Vec::new();
    TarjanScc::new().run(&graph, |component| {
        if let [single] = component
            && !graph.contains_edge(*single, *single)
        {
            return;
        }
        cycles.push(Arc::from(component));
    });
    cycles
}

fn build_graph<'e, N>(
    nodes: impl Iterator<Item = N>,
    edges: impl IntoIterator<Item = &'e (N, N)>,
) -> DiGraphMap<N, (), FxBuildHasher>
where
    N: Copy + Ord + Hash + 'e,
{
    let edges = edges.into_iter();
    let mut graph = DiGraphMap::with_capacity(nodes.size_hint().0, edges.size_hint().0);
    for node in nodes {
        graph.add_node(node);
    }
    for &(from, to) in edges {
        graph.add_edge(from, to, ());
    }
    graph
}

fn graph_components<N>(graph: &DiGraphMap<N, (), FxBuildHasher>) -> Vec<Scc<N>>
where
    N: Copy + Ord + Hash,
{
    let mut components = Vec::with_capacity(graph.node_count());
    TarjanScc::new().run(graph, |component| {
        components.push(match *component {
            [single] if !graph.contains_edge(single, single) => Scc::Base(single),
            [single] => Scc::Recursive(single),
            _ => Scc::Mutual(component.to_vec()),
        });
    });
    components
}
