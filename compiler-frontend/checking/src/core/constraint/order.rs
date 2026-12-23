use std::cmp::Ordering;
use std::sync::Arc;

use indexmap::IndexMap;
use rustc_hash::{FxBuildHasher, FxHashMap};

use crate::core::constraint::ConstraintEvidence;
use crate::error::ErrorCrumb;
use crate::evidence::EvidenceVarId;

#[derive(Debug, Clone, Copy)]
struct ConstraintOrder {
    parent: Option<EvidenceVarId>,
    wanted: EvidenceVarId,
    depth: u32,
}

type ConstraintUses = IndexMap<EvidenceVarId, Arc<[ErrorCrumb]>, FxBuildHasher>;

#[derive(Debug, Default)]
pub struct Derivations {
    orders: FxHashMap<EvidenceVarId, ConstraintOrder>,
    uses: FxHashMap<EvidenceVarId, ConstraintUses>,
}

impl Derivations {
    pub fn derive(&mut self, parent: EvidenceVarId, wanted: EvidenceVarId) {
        let depth = self.order(parent).depth + 1;
        let order = ConstraintOrder { parent: Some(parent), wanted, depth };
        self.orders.insert(wanted, order);
    }

    pub fn merge_duplicate(&mut self, duplicate: EvidenceVarId, representative: EvidenceVarId) {
        if self.compare(duplicate, representative).is_lt() {
            let order = self.order(duplicate);
            self.orders.insert(representative, order);
        }
    }

    pub fn merge_uses(
        &mut self,
        duplicate: &ConstraintEvidence,
        representative: &ConstraintEvidence,
    ) {
        let duplicate_uses = self.uses(duplicate);
        if let Some(uses) = self.uses.get_mut(&representative.wanted) {
            uses.extend(duplicate_uses);
            return;
        }

        let mut uses = self.uses(representative);
        uses.extend(duplicate_uses);
        self.uses.insert(representative.wanted, uses);
    }

    pub fn uses(&self, evidence: &ConstraintEvidence) -> ConstraintUses {
        let mut source = evidence.wanted;
        while !self.uses.contains_key(&source)
            && let Some(parent) = self.order(source).parent
        {
            source = parent;
        }

        if let Some(uses) = self.uses.get(&source) {
            return ConstraintUses::clone(uses);
        }

        ConstraintUses::from_iter([(source, Arc::clone(&evidence.crumbs))])
    }

    pub fn compare(&self, left: EvidenceVarId, right: EvidenceVarId) -> Ordering {
        let left = self.order(left);
        let right = self.order(right);

        let left_depth = left.depth;
        let right_depth = right.depth;

        let depth = left_depth.min(right_depth);
        let mut left = self.ancestor(left, depth);
        let mut right = self.ancestor(right, depth);

        if left.wanted == right.wanted {
            return left_depth.cmp(&right_depth);
        }

        while let (Some(left_parent), Some(right_parent)) = (self.parent(left), self.parent(right))
            && left_parent.wanted != right_parent.wanted
        {
            left = left_parent;
            right = right_parent;
        }

        left.wanted.cmp(&right.wanted)
    }

    fn order(&self, wanted: EvidenceVarId) -> ConstraintOrder {
        let written = ConstraintOrder { parent: None, wanted, depth: 0 };
        self.orders.get(&wanted).copied().unwrap_or(written)
    }

    fn parent(&self, order: ConstraintOrder) -> Option<ConstraintOrder> {
        order.parent.map(|parent| self.order(parent))
    }

    fn ancestor(&self, mut order: ConstraintOrder, depth: u32) -> ConstraintOrder {
        while order.depth > depth {
            order = self
                .parent(order)
                .expect("invariant violated: derived constraint without a parent");
        }

        order
    }
}

#[cfg(test)]
mod tests {
    use super::Derivations;
    use crate::evidence::EvidenceVarId;

    fn assert_order(derivations: &Derivations, expected: &[EvidenceVarId]) {
        for (left_index, &left) in expected.iter().enumerate() {
            for (right_index, &right) in expected.iter().enumerate() {
                assert_eq!(derivations.compare(left, right), left_index.cmp(&right_index));
            }
        }
    }

    #[test]
    fn derived_constraints_stay_with_their_parent() {
        let mut derivations = Derivations::default();
        let mut derive = |parent, wanted| {
            let wanted = EvidenceVarId(wanted);
            derivations.derive(parent, wanted);
            wanted
        };

        let first = EvidenceVarId(0);
        let second = EvidenceVarId(1);

        let second_child = derive(second, 2);
        let first_left = derive(first, 3);
        let first_right = derive(first, 4);
        let first_right_child = derive(first_right, 5);
        let first_left_child = derive(first_left, 6);
        let second_grandchild = derive(second_child, 7);

        let expected = [
            first,
            first_left,
            first_left_child,
            first_right,
            first_right_child,
            second,
            second_child,
            second_grandchild,
        ];

        assert_order(&derivations, &expected);
    }

    #[test]
    fn merged_constraints_take_the_earliest_place() {
        let mut derivations = Derivations::default();

        let first = EvidenceVarId(0);
        let second = EvidenceVarId(1);
        let third = EvidenceVarId(2);
        let duplicate = EvidenceVarId(3);
        let child = EvidenceVarId(4);

        derivations.derive(first, duplicate);
        derivations.merge_duplicate(third, second);
        derivations.merge_duplicate(duplicate, third);
        derivations.derive(third, child);

        assert_order(&derivations, &[first, third, child, second]);
    }
}
