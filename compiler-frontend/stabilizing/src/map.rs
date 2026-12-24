use std::any;
use std::hash::BuildHasher;
use std::num::NonZeroU32;

use hashbrown::HashTable;
use rustc_hash::FxBuildHasher;
use syntax::ast::{AstNode, AstPtr};
use syntax::{SyntaxNode, SyntaxNodePtr, cst};

use crate::AstId;

pub struct StabilizedModule {
    arena: Vec<SyntaxNodePtr>,
    index: PointerIndex,
    counts: NodeCounts,
}

enum PointerIndex {
    Preorder { start: usize, blocks: Box<[NodeBlock]> },
    Arbitrary(HashTable<NonZeroU32>),
}

#[derive(Clone, Copy)]
struct NodeBlock {
    first: u32,
    offsets: [u8; NodeBlock::WIDTH],
}

impl NodeBlock {
    const WIDTH: usize = u8::MAX as usize + 1;
    const EMPTY: NodeBlock = NodeBlock { first: 0, offsets: [0; NodeBlock::WIDTH] };

    fn insert(&mut self, offset: usize, id: u32) {
        if self.first == 0 {
            self.first = id;
        }
        let distance = id - self.first;
        debug_assert!(distance < NodeBlock::WIDTH as u32);
        self.offsets[offset % NodeBlock::WIDTH] = distance as u8;
    }

    fn lookup(&self, offset: usize) -> Option<NonZeroU32> {
        let distance = self.offsets[offset % NodeBlock::WIDTH];
        NonZeroU32::new(self.first + u32::from(distance))
    }
}

#[derive(Default)]
struct NodeCounts {
    expressions: usize,
    types: usize,
}

impl NodeCounts {
    #[inline]
    fn record(&mut self, ptr: SyntaxNodePtr) {
        if cst::Expression::can_cast(ptr.kind()) {
            self.expressions += 1;
        } else if cst::Type::can_cast(ptr.kind()) {
            self.types += 1;
        }
    }
}

impl Default for StabilizedModule {
    fn default() -> StabilizedModule {
        let arena = Vec::new();
        let index = PointerIndex::Arbitrary(HashTable::default());
        let counts = NodeCounts::default();
        StabilizedModule { arena, index, counts }
    }
}

impl StabilizedModule {
    pub(crate) fn from_arena(mut arena: Vec<SyntaxNodePtr>) -> StabilizedModule {
        arena.shrink_to_fit();
        let Some((first, rest)) = arena.split_first() else { return StabilizedModule::default() };
        let start = first.element_index();
        let last = rest.last().unwrap_or(first).element_index();
        let block_count = (last - start) / NodeBlock::WIDTH + 1;
        let mut blocks = vec![NodeBlock::EMPTY; block_count];
        let mut counts = NodeCounts::default();

        for (index, &ptr) in arena.iter().enumerate() {
            counts.record(ptr);
            let offset = ptr.element_index() - start;
            blocks[offset / NodeBlock::WIDTH].insert(offset, index as u32 + 1);
        }

        let index = PointerIndex::Preorder { start, blocks: blocks.into_boxed_slice() };
        StabilizedModule { arena, index, counts }
    }

    pub fn allocate(&mut self, node: &SyntaxNode) {
        let ptr = SyntaxNodePtr::new(node);
        self.counts.record(ptr);
        self.arena.push(ptr);
        let hasher = |&id: &NonZeroU32| arena_hasher(&self.arena, id);
        match &mut self.index {
            PointerIndex::Arbitrary(table) => {
                let id = NonZeroU32::new(self.arena.len() as u32).unwrap();
                table.insert_unique(FxBuildHasher.hash_one(ptr), id, hasher);
            }
            PointerIndex::Preorder { .. } => {
                let mut table = HashTable::with_capacity(self.arena.len());
                for (index, &existing) in self.arena.iter().enumerate() {
                    let id = NonZeroU32::new(index as u32 + 1).unwrap();
                    table.insert_unique(FxBuildHasher.hash_one(existing), id, hasher);
                }
                self.index = PointerIndex::Arbitrary(table);
            }
        }
    }

    pub fn lookup_cst<N: AstNode>(&self, cst: &N) -> Option<AstId<N>> {
        let ptr = AstPtr::new(cst);
        self.lookup_ptr(&ptr)
    }

    pub fn lookup_ptr<N: AstNode>(&self, ptr: &AstPtr<N>) -> Option<AstId<N>> {
        let ptr = ptr.syntax_node_ptr();
        match &self.index {
            PointerIndex::Preorder { start, blocks } => {
                let offset = ptr.element_index().checked_sub(*start)?;
                let id = blocks.get(offset / NodeBlock::WIDTH)?.lookup(offset)?;
                (arena_index(&self.arena, id) == Some(ptr)).then(|| AstId::new(id))
            }
            PointerIndex::Arbitrary(table) => table
                .find(FxBuildHasher.hash_one(ptr), |&id| arena_index(&self.arena, id) == Some(ptr))
                .map(|&id| AstId::new(id)),
        }
    }

    pub fn ast_ptr<N: AstNode>(&self, id: AstId<N>) -> Option<AstPtr<N>> {
        self.syntax_ptr(id)?.cast()
    }

    pub fn syntax_ptr<N: AstNode>(&self, id: AstId<N>) -> Option<SyntaxNodePtr> {
        arena_index(&self.arena, id.id)
    }

    pub(crate) fn len(&self) -> usize {
        self.arena.len()
    }

    pub fn expression_count(&self) -> usize {
        self.counts.expressions
    }

    pub fn type_count(&self) -> usize {
        self.counts.types
    }

    pub fn shrink_to_fit(&mut self) {
        self.arena.shrink_to_fit();
        if let PointerIndex::Arbitrary(table) = &mut self.index {
            table.shrink_to_fit(|&id| arena_hasher(&self.arena, id));
        }
    }
}

impl PartialEq for StabilizedModule {
    fn eq(&self, other: &StabilizedModule) -> bool {
        self.arena == other.arena
    }
}

impl Eq for StabilizedModule {}

pub trait ExpectId<N>
where
    N: AstNode,
{
    fn expect_id(&self) -> AstId<N>;
}

impl<N: AstNode> ExpectId<N> for Option<AstId<N>> {
    #[inline]
    fn expect_id(&self) -> AstId<N> {
        self.unwrap_or_else(|| unreachable!("invariant violated: {}", any::type_name::<N>()))
    }
}

#[inline]
fn arena_index(arena: &[SyntaxNodePtr], id: NonZeroU32) -> Option<SyntaxNodePtr> {
    let index = id.get() as usize;
    arena.get(index - 1).copied()
}

#[inline]
fn arena_hasher(arena: &[SyntaxNodePtr], id: NonZeroU32) -> u64 {
    let ptr = arena_index(arena, id).unwrap_or_else(|| {
        unreachable!("invariant violated: {id} is not a valid index");
    });
    FxBuildHasher.hash_one(ptr)
}

#[cfg(test)]
mod tests {
    use syntax::ast::AstPtr;
    use syntax::{SyntaxKind, SyntaxNode, SyntaxNodePtr, TreeBuilder, cst};

    use super::StabilizedModule;

    fn annotation(text_length: usize) -> SyntaxNode {
        let mut builder = TreeBuilder::with_capacity(2);
        builder.open(SyntaxKind::Annotation);
        builder.token(SyntaxKind::TEXT, text_length.try_into().unwrap());
        builder.close();
        SyntaxNode::new_root(builder.build())
    }

    #[test]
    fn stable_positions_skip_tokens_and_wrappers_across_blocks() {
        let mut builder = TreeBuilder::with_capacity(770);
        builder.open(SyntaxKind::Module);
        for _ in 0..256 {
            builder.open(SyntaxKind::Module);
            builder.close();
        }
        builder.open(SyntaxKind::Annotation);
        builder.close();
        for _ in 0..510 {
            builder.token(SyntaxKind::TEXT, 1);
        }
        builder.open(SyntaxKind::Module);
        builder.close();
        builder.close();
        let root = SyntaxNode::new_root(builder.build());
        let mut stable = crate::stabilize_module(&root);
        let modules = root.preorder_pointers().filter_map(|ptr| ptr.cast::<cst::Module>());
        let skipped =
            root.preorder_pointers().find_map(|ptr| ptr.cast::<cst::Annotation>()).unwrap();
        assert!(stable.lookup_ptr(&skipped).is_none());
        let foreign = annotation(1);
        let foreign_ptr = SyntaxNodePtr::new(&foreign).cast::<cst::Annotation>().unwrap();
        assert!(stable.lookup_ptr(&foreign_ptr).is_none());
        for (index, ptr) in modules.enumerate() {
            let id = stable.lookup_ptr(&ptr).unwrap();
            assert_eq!(id.into_raw().get(), index as u32 + 1);
            assert_eq!(stable.ast_ptr(id), Some(ptr));
        }
        let root_ptr = SyntaxNodePtr::new(&root).cast::<cst::Module>().unwrap();
        stable.allocate(&foreign);
        assert_eq!(stable.lookup_ptr(&foreign_ptr).unwrap().into_raw().get(), 259);
        assert_eq!(stable.lookup_ptr(&root_ptr).unwrap().into_raw().get(), 1);
    }

    #[test]
    fn test_api() {
        let zero = annotation("ZERO".len());
        let one = annotation("ONE".len());

        // In revision 1, we only allocate zero
        let mut map_1 = StabilizedModule::default();
        map_1.allocate(&zero);

        let zero_ptr: AstPtr<cst::Annotation> = SyntaxNodePtr::new(&zero).cast().unwrap();
        assert!(
            map_1
                .lookup_ptr(&zero_ptr)
                .is_some_and(|id| map_1.ast_ptr(id).as_ref() == Some(&zero_ptr))
        );

        // In revision 2, we allocate zero and one
        let mut map_2 = StabilizedModule::default();
        map_2.allocate(&zero);
        map_2.allocate(&one);

        let one_ptr: AstPtr<cst::Annotation> = SyntaxNodePtr::new(&one).cast().unwrap();

        // Zero is valid in revision 2
        assert!(
            map_2
                .lookup_ptr(&zero_ptr)
                .is_some_and(|id| map_2.ast_ptr(id).as_ref() == Some(&zero_ptr))
        );

        // One is valid in revision 2
        assert!(
            map_2
                .lookup_ptr(&one_ptr)
                .is_some_and(|id| map_2.ast_ptr(id).as_ref() == Some(&one_ptr))
        );

        // One is invalid in revision 1.
        assert!(map_1.lookup_ptr(&one_ptr).is_none());
    }

    #[test]
    fn test_equality() {
        let zero = annotation("ZERO".len());
        let one = annotation("ONE".len());
        let two = annotation("TWO TWO".len());

        {
            let mut map_a = StabilizedModule::default();
            let mut map_b = StabilizedModule::default();
            let mut map_c = StabilizedModule::default();

            map_a.allocate(&zero);
            map_b.allocate(&zero);
            map_c.allocate(&zero);

            // Symmetric
            assert!(map_a == map_b);
            assert!(map_b == map_a);

            // Transitive
            assert!(map_b == map_c);
            assert!(map_a == map_c);
        }

        {
            let mut map_a = StabilizedModule::default();
            let mut map_b = StabilizedModule::default();

            map_a.allocate(&zero);
            map_a.allocate(&two);

            map_b.allocate(&one);
            map_b.allocate(&two);

            // Symmetric
            assert!(map_a != map_b);
            assert!(!(map_a == map_b));
        }

        {
            let mut map_a = StabilizedModule::default();
            let mut map_b = StabilizedModule::default();

            map_a.allocate(&zero);
            map_b.allocate(&one);
            map_b.allocate(&two);

            // Length check
            assert!(map_a != map_b);
        }

        {
            let mut map_a = StabilizedModule::default();
            let mut map_b = StabilizedModule::default();

            map_a.allocate(&zero);
            map_a.allocate(&one);

            map_b.allocate(&one);
            map_b.allocate(&zero);

            // Index check
            assert!(map_a != map_b);
        }
    }
}
