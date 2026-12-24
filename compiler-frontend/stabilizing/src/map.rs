use std::any;
use std::num::NonZeroU32;

use syntax::ast::{AstNode, AstPtr};
use syntax::{SyntaxNodePtr, cst};

use crate::AstId;

pub struct StabilizedModule {
    arena: Box<[SyntaxNodePtr]>,
    start: usize,
    blocks: Box<[NodeBlock]>,
    counts: NodeCounts,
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

impl StabilizedModule {
    #[inline(never)]
    pub(crate) fn from_arena(arena: Vec<SyntaxNodePtr>) -> StabilizedModule {
        let arena = arena.into_boxed_slice();
        let mut counts = NodeCounts::default();
        let Some((first, rest)) = arena.split_first() else {
            return StabilizedModule { arena, start: 0, blocks: Box::default(), counts };
        };
        let start = first.element_index();
        let last = rest.last().unwrap_or(first).element_index();
        let block_count = (last - start) / NodeBlock::WIDTH + 1;
        let mut blocks = vec![NodeBlock::EMPTY; block_count].into_boxed_slice();

        for (index, &ptr) in arena.iter().enumerate() {
            counts.record(ptr);
            let offset = ptr.element_index() - start;
            blocks[offset / NodeBlock::WIDTH].insert(offset, index as u32 + 1);
        }

        StabilizedModule { arena, start, blocks, counts }
    }

    pub fn lookup_cst<N: AstNode>(&self, cst: &N) -> Option<AstId<N>> {
        let ptr = AstPtr::new(cst);
        self.lookup_ptr(&ptr)
    }

    pub fn lookup_ptr<N: AstNode>(&self, ptr: &AstPtr<N>) -> Option<AstId<N>> {
        let ptr = ptr.syntax_node_ptr();
        let offset = ptr.element_index().checked_sub(self.start)?;
        let id = self.blocks.get(offset / NodeBlock::WIDTH)?.lookup(offset)?;
        (arena_index(&self.arena, id) == Some(ptr)).then(|| AstId::new(id))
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

#[cfg(test)]
mod tests {
    use syntax::{SyntaxKind, SyntaxNode, SyntaxNodePtr, TreeBuilder, cst};

    use crate::stabilize_module;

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
        let stable = stabilize_module(&root);
        let modules = root.preorder_pointers().filter_map(|ptr| ptr.cast::<cst::Module>());
        let skipped =
            root.preorder_pointers().find_map(|ptr| ptr.cast::<cst::Annotation>()).unwrap();
        assert!(stable.lookup_ptr(&skipped).is_none());
        for (index, ptr) in modules.enumerate() {
            let id = stable.lookup_ptr(&ptr).unwrap();
            assert_eq!(id.into_raw().get(), index as u32 + 1);
            assert_eq!(stable.ast_ptr(id), Some(ptr));
        }
    }

    #[test]
    fn subtree_excludes_pointers_before_and_beyond_its_blocks() {
        let mut builder = TreeBuilder::with_capacity(259);
        builder.open(SyntaxKind::Module);
        builder.open(SyntaxKind::Module);
        builder.close();
        for _ in 0..255 {
            builder.token(SyntaxKind::TEXT, 1);
        }
        builder.open(SyntaxKind::Module);
        builder.close();
        builder.close();
        let root = SyntaxNode::new_root(builder.build());
        let stable = stabilize_module(&root.first_child().unwrap());
        let mut modules = root.preorder_pointers().filter_map(|ptr| ptr.cast::<cst::Module>());
        let parent = modules.next().unwrap();
        let child = modules.next().unwrap();
        let sibling = modules.next().unwrap();
        assert!(stable.lookup_ptr(&parent).is_none());
        let id = stable.lookup_ptr(&child).unwrap();
        assert_eq!(id.into_raw().get(), 1);
        assert_eq!(stable.ast_ptr(id), Some(child));
        assert!(stable.lookup_ptr(&sibling).is_none());
    }

    #[test]
    fn excluded_root_produces_an_empty_map() {
        let mut builder = TreeBuilder::with_capacity(1);
        builder.open(SyntaxKind::Annotation);
        builder.close();
        let root = SyntaxNode::new_root(builder.build());
        let stable = stabilize_module(&root);
        let ptr = SyntaxNodePtr::new(&root).cast::<cst::Annotation>().unwrap();
        assert!(stable.lookup_ptr(&ptr).is_none());
        assert_eq!(stable.len(), 0);
    }

    #[test]
    fn changed_range_rejects_a_stale_pointer_but_preserves_the_id() {
        let module = |length| {
            let mut builder = TreeBuilder::with_capacity(2);
            builder.open(SyntaxKind::Module);
            builder.token(SyntaxKind::TEXT, length);
            builder.close();
            SyntaxNode::new_root(builder.build())
        };
        let original = module(3);
        let edited = module(4);
        let before = stabilize_module(&original);
        let after = stabilize_module(&edited);
        let old = SyntaxNodePtr::new(&original).cast::<cst::Module>().unwrap();
        let new = SyntaxNodePtr::new(&edited).cast::<cst::Module>().unwrap();
        assert!(before == stabilize_module(&module(3)));
        assert!(before != after);
        assert!(after.lookup_ptr(&old).is_none());
        let id = before.lookup_ptr(&old).unwrap();
        assert_eq!(after.lookup_ptr(&new), Some(id));
        assert_eq!(after.ast_ptr(id), Some(new));
    }
}
