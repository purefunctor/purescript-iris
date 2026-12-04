use std::any;
use std::num::NonZeroU32;

use syntax::ast::{AstNode, AstPtr};
use syntax::{SelectedNodes, SyntaxKind, SyntaxNode, SyntaxNodePtr, TextRange, TextSize, cst};

use crate::{AstId, SyntaxId};

#[derive(Default)]
pub struct StabilizedModule {
    selected: Option<SelectedNodes>,
    additional: Vec<SyntaxNodePtr>,
    counts: NodeCounts,
}

#[derive(Default)]
struct NodeCounts {
    expressions: u32,
    types: u32,
    term_declarations: u32,
    estimated_terms: u32,
}

impl NodeCounts {
    #[inline]
    fn record(&mut self, kind: SyntaxKind) {
        if cst::Expression::can_cast(kind) {
            self.expressions += 1;
        } else if cst::Type::can_cast(kind) {
            self.types += 1;
        } else if matches!(
            kind,
            SyntaxKind::ValueSignature
                | SyntaxKind::ValueEquation
                | SyntaxKind::ForeignImportValueDeclaration
        ) {
            self.term_declarations += 1;
        }
    }
}

impl StabilizedModule {
    pub(crate) fn from_tree(node: &SyntaxNode) -> StabilizedModule {
        let mut histogram = [0u32; SyntaxKind::TypeOperator as usize + 1];
        let included = |kind| {
            !matches!(
                kind,
                SyntaxKind::Annotation | SyntaxKind::QualifiedName | SyntaxKind::LabelName
            )
        };
        let selected = node.select_nodes(|kind, is_node| {
            histogram[kind as usize] += u32::from(is_node);
            included(kind)
        });
        let count = |kinds: &[SyntaxKind]| kinds.iter().map(|&kind| histogram[kind as usize]).sum();
        let counts = NodeCounts {
            expressions: count(cst::Expression::KINDS),
            types: count(cst::Type::KINDS),
            term_declarations: count(&[
                SyntaxKind::ValueSignature,
                SyntaxKind::ValueEquation,
                SyntaxKind::ForeignImportValueDeclaration,
            ]),
            estimated_terms: histogram[SyntaxKind::ValueEquation as usize]
                + count(&[
                    SyntaxKind::ForeignImportValueDeclaration,
                    SyntaxKind::DataConstructor,
                    SyntaxKind::ClassMemberStatement,
                    SyntaxKind::InfixDeclaration,
                ]),
        };
        #[cfg(debug_assertions)]
        {
            let mut count = 0;
            for ptr in node.preorder_pointers().filter(|ptr| included(ptr.kind())) {
                debug_assert_eq!(selected.get(count), Some(ptr));
                debug_assert_eq!(selected.index(ptr), Some(count));
                count += 1;
            }
            debug_assert_eq!(selected.len(), count);
        }
        StabilizedModule { selected: Some(selected), additional: Vec::new(), counts }
    }

    pub fn allocate(&mut self, node: &SyntaxNode) {
        let ptr = SyntaxNodePtr::new(node);
        self.counts.record(ptr.kind());
        self.additional.push(ptr);
    }

    pub fn lookup_cst<N: AstNode>(&self, cst: &N) -> Option<AstId<N>> {
        if let Some(nodes) = &self.selected
            && let Some(index) = nodes.index_of_node(cst.syntax())
        {
            return NonZeroU32::new(index as u32 + 1).map(AstId::new);
        }
        let ptr = AstPtr::new(cst);
        self.lookup_ptr(&ptr)
    }

    pub fn lookup_ptr<N: AstNode>(&self, ptr: &AstPtr<N>) -> Option<AstId<N>> {
        let ptr = ptr.syntax_node_ptr();
        let index = self.selected.as_ref().and_then(|nodes| nodes.index(ptr)).or_else(|| {
            let extra = self.additional.iter().position(|candidate| *candidate == ptr)?;
            Some(self.selected_len() + extra)
        })?;
        NonZeroU32::new(index as u32 + 1).map(AstId::new)
    }

    pub fn ast_ptr<N: AstNode>(&self, id: AstId<N>) -> Option<AstPtr<N>> {
        self.syntax_ptr(id)?.cast()
    }

    pub fn syntax_ptr<N: AstNode>(&self, id: AstId<N>) -> Option<SyntaxNodePtr> {
        self.pointer(id.id.get() as usize - 1)
    }

    pub fn syntax_node(&self, id: impl Into<SyntaxId>, root: &SyntaxNode) -> Option<SyntaxNode> {
        let index = id.into().0.get() as usize - 1;
        if let Some(selected) = &self.selected
            && index < selected.len()
        {
            return selected.node(index, root);
        }
        self.additional.get(index - self.selected_len())?.try_to_node(root)
    }

    #[inline]
    pub fn leading_annotation(&self, id: SyntaxId, root: &SyntaxNode) -> Option<TextRange> {
        let index = id.0.get() as usize - 1;
        if let Some(selected) = &self.selected
            && index < selected.len()
        {
            selected.leading_annotation(index, root)
        } else {
            self.syntax_node(id, root)?.split_leading_annotation().0
        }
    }

    #[inline]
    pub fn first_unannotated_token_start(
        &self,
        id: SyntaxId,
        root: &SyntaxNode,
    ) -> Option<TextSize> {
        let index = id.0.get() as usize - 1;
        if let Some(selected) = &self.selected
            && index < selected.len()
        {
            selected.first_unannotated_token_start(index, root)
        } else {
            self.syntax_node(id, root)?.first_unannotated_token_start()
        }
    }

    fn pointer(&self, index: usize) -> Option<SyntaxNodePtr> {
        if let Some(selected) = &self.selected
            && index < selected.len()
        {
            return selected.get(index);
        }
        self.additional.get(index - self.selected_len()).copied()
    }

    fn selected_len(&self) -> usize {
        self.selected.as_ref().map_or(0, SelectedNodes::len)
    }

    pub(crate) fn len(&self) -> usize {
        self.selected_len() + self.additional.len()
    }

    pub fn expression_count(&self) -> usize {
        self.counts.expressions as usize
    }

    pub fn type_count(&self) -> usize {
        self.counts.types as usize
    }

    pub fn term_declaration_count(&self) -> usize {
        self.counts.term_declarations as usize
    }

    pub fn estimated_terms(&self) -> usize {
        self.counts.estimated_terms as usize
    }

    pub fn headers<'a, N: AstNode>(
        &'a self,
        parent: &'a SyntaxNode,
        source: &'a str,
        name_kind: impl Fn(SyntaxKind) -> Option<SyntaxKind> + 'a,
    ) -> impl Iterator<Item = (AstId<N>, SyntaxNodePtr, Option<&'a str>)> + 'a {
        parent.child_headers(name_kind).filter_map(move |(ptr, range)| {
            let id = self.lookup_ptr(&ptr.cast::<N>()?).expect_id();
            let name =
                range.map(|range| &source[usize::from(range.start())..usize::from(range.end())]);
            Some((id, ptr, name))
        })
    }

    pub fn shrink_to_fit(&mut self) {
        self.additional.shrink_to_fit();
    }
}

impl PartialEq for StabilizedModule {
    fn eq(&self, other: &StabilizedModule) -> bool {
        self.len() == other.len() && (0..self.len()).all(|i| self.pointer(i) == other.pointer(i))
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

#[cfg(test)]
mod tests {
    use syntax::ast::{AstNode, AstPtr};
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
    fn resolve_stable_id_in_replacement_tree() {
        let module = |kind, length: u32| {
            let mut builder = TreeBuilder::with_capacity(2);
            builder.open(SyntaxKind::Module);
            builder.token(kind, length);
            builder.close();
            cst::Module::cast(SyntaxNode::new_root(builder.build())).unwrap()
        };
        let original = module(SyntaxKind::LOWER, 1);
        let replacement = module(SyntaxKind::UPPER, 1);
        let longer = module(SyntaxKind::UPPER, 2);
        let stable = crate::stabilize_module(original.syntax());
        let id = stable.lookup_cst(&original).unwrap();
        let resolved = stable.syntax_node(id, replacement.syntax()).unwrap();
        assert_eq!(resolved.first_token().unwrap().kind(), SyntaxKind::UPPER);
        assert!(stable.syntax_node(id, longer.syntax()).is_none());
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
