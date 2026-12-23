use std::rc::Rc;

use building_types::QueryResult;
use rustc_hash::FxHashMap;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::{
    CanonicalConstraint, CanonicalConstraintId, ConstraintInScope, canonical,
};
use crate::core::fold::{FoldAction, TypeFold, fold_type};
use crate::core::{Type, TypeId, normalise};
use crate::evidence::EvidenceVarId;
use crate::state::CheckState;

const TRACKED_DEPTH: u32 = 8;
const TRACKED_CONSTRAINTS: u32 = 10_000;
const MAXIMUM_CONSTRAINTS: u32 = 250_000;
pub const MAXIMUM_EQUAL_CONSTRAINTS: u32 = 500_000;
const MAXIMUM_SIZE: usize = 10_000_000;

const NESTING_CHECK_WINDOW: u32 = 4;
const SETTLED_DEPTH: u32 = 1024;
const MAXIMUM_EARLY_GROWTH: u32 = 4000;
const MAXIMUM_SETTLED_GROWTH: u32 = 200;

const ABBREVIATED_NESTING: u32 = 16;
const ABBREVIATED_FIELDS: usize = 16;

#[derive(Clone, Copy)]
pub struct DerivationPosition {
    pub root: EvidenceVarId,
    constraint: CanonicalConstraintId,
    depth: u32,
}

impl DerivationPosition {
    pub fn is_tracked(self, created: u32) -> bool {
        self.depth >= TRACKED_DEPTH || created > TRACKED_CONSTRAINTS
    }
}

#[derive(Default)]
pub struct DerivationPositions {
    derived: FxHashMap<EvidenceVarId, DerivationPosition>,
    created: FxHashMap<EvidenceVarId, u32>,
}

impl DerivationPositions {
    pub fn derive(&mut self, parent: &ConstraintInScope, wanted: EvidenceVarId) {
        let parent = self.position(parent);
        let position = DerivationPosition { depth: parent.depth + 1, ..parent };
        self.derived.insert(wanted, position);
        *self.created.entry(position.root).or_default() += 1;
    }

    pub fn created(&self, position: DerivationPosition) -> u32 {
        self.created.get(&position.root).copied().unwrap_or_default()
    }

    pub fn position(&self, constraint: &ConstraintInScope) -> DerivationPosition {
        let ConstraintInScope { key, evidence } = constraint;
        let root = evidence.wanted;

        let written = DerivationPosition { root, constraint: key.wanted, depth: 0 };
        self.derived.get(&root).copied().unwrap_or(written)
    }

    pub fn root(&self, wanted: EvidenceVarId) -> EvidenceVarId {
        self.derived.get(&wanted).map_or(wanted, |position| position.root)
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct DerivationKey {
    given: Rc<[CanonicalConstraintId]>,
    root: CanonicalConstraintId,
}

pub struct Derivation {
    pub key: DerivationKey,
    shared: u32,
    size: usize,
    initial_unsolved: u32,
    root_deepest: u32,
    root_unsolved: u32,
    measured_depth: u32,
    pub endless: bool,
}

impl Derivation {
    pub fn new<Q>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        given: &Rc<[CanonicalConstraintId]>,
        position: DerivationPosition,
    ) -> QueryResult<Derivation>
    where
        Q: ExternalQueries,
    {
        let DerivationPosition { constraint, .. } = position;

        let root = canonical::zonk_canonical(state, context, constraint)?;
        let key = DerivationKey { given: Rc::clone(given), root };

        let Nesting { deepest, deepest_unsolved, .. } = Nesting::measure(state, context, root)?;

        let endless = state.endless_derivations.contains(&key);

        Ok(Derivation {
            key,
            shared: 0,
            size: 0,
            initial_unsolved: deepest_unsolved,
            root_deepest: deepest,
            root_unsolved: deepest_unsolved,
            measured_depth: 0,
            endless,
        })
    }

    pub fn advance<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        position: DerivationPosition,
        wanted: CanonicalConstraintId,
        created: u32,
    ) -> QueryResult<u32>
    where
        Q: ExternalQueries,
    {
        self.size += arguments_size(state, context, wanted);
        self.endless |= created > MAXIMUM_CONSTRAINTS || self.size > MAXIMUM_SIZE;

        let DerivationPosition { depth, .. } = position;

        if depth >= TRACKED_DEPTH && is_nesting_checked(depth) {
            let wanted = Nesting::measure(state, context, wanted)?;

            let maximum_growth = maximum_growth(depth);

            if depth > self.measured_depth || self.growth(&wanted) > maximum_growth {
                self.measure_root(state, context)?;
                self.measured_depth = self.measured_depth.max(depth);
            }

            self.endless |= self.growth(&wanted) > maximum_growth;
            self.endless |= wanted.fields.saturating_mul(depth as usize) > MAXIMUM_SIZE;
        }

        let shared = created.saturating_sub(TRACKED_CONSTRAINTS);
        let added = shared - self.shared;
        self.shared = shared;

        Ok(added)
    }

    fn measure_root<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
    ) -> QueryResult<()>
    where
        Q: ExternalQueries,
    {
        let nesting = Nesting::measure(state, context, self.key.root)?;
        let Nesting { deepest, deepest_unsolved, .. } = nesting;

        self.root_deepest = deepest;
        self.root_unsolved = deepest_unsolved;

        Ok(())
    }

    fn growth(&self, wanted: &Nesting) -> u32 {
        let result_growth = self.root_unsolved.saturating_sub(self.initial_unsolved);
        let argument_growth = wanted.deepest.saturating_sub(self.root_deepest);

        result_growth.max(argument_growth)
    }

    pub fn abbreviated_root<Q>(
        &self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
    ) -> QueryResult<CanonicalConstraintId>
    where
        Q: ExternalQueries,
    {
        let canonical = state.canonicals[self.key.root].clone();
        let arguments = canonical.arguments.iter().map(|argument| {
            argument.try_map(|id| fold_type(state, context, id, &mut Abbreviate { nesting: 0 }))
        });

        let arguments = arguments.collect::<QueryResult<Rc<[_]>>>()?;

        Ok(state.canonicals.intern(CanonicalConstraint { arguments, ..canonical }))
    }
}

fn is_nesting_checked(depth: u32) -> bool {
    let window = depth - depth % NESTING_CHECK_WINDOW;
    window.is_power_of_two()
}

fn maximum_growth(depth: u32) -> u32 {
    if depth >= SETTLED_DEPTH { MAXIMUM_SETTLED_GROWTH } else { MAXIMUM_EARLY_GROWTH }
}

fn arguments_size<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: CanonicalConstraintId,
) -> usize
where
    Q: ExternalQueries,
{
    let arguments = Rc::clone(&state.canonicals[id].arguments);
    let sizes = arguments.iter().map(|argument| {
        let id = normalise::normalise(state, context, argument.type_id());
        match *context.lookup_type(id) {
            Type::Row(row_id) => context.lookup_row_type(row_id).fields.len(),
            Type::String(_, value) => context.queries.lookup_string_literal(value).as_utf16().len(),
            Type::Integer(value) => context.queries.lookup_integer(value).bits() as usize / 8,
            _ => 0,
        }
    });

    sizes.sum()
}

#[derive(Default)]
struct Nesting {
    visited: FxHashMap<TypeId, u32>,
    current: u32,
    deepest: u32,
    deepest_unsolved: u32,
    fields: usize,
}

impl Nesting {
    fn measure<Q>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: CanonicalConstraintId,
    ) -> QueryResult<Nesting>
    where
        Q: ExternalQueries,
    {
        let mut nesting = Nesting::default();
        let id = state.canonicals.type_id(context, id);
        fold_type(state, context, id, &mut nesting)?;

        Ok(nesting)
    }
}

impl TypeFold for Nesting {
    fn transform<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        if !matches!(t, Type::Row(_)) {
            let expanded = normalise::expand(state, context, id)?;
            if expanded != id {
                return Ok(FoldAction::ReplaceThen(expanded));
            }
        }

        let nesting = self.current + 1;

        if self.visited.get(&id).is_some_and(|&visited| visited >= nesting) {
            return Ok(FoldAction::Replace(id));
        }

        let first_visit = self.visited.insert(id, nesting).is_none();

        if first_visit && let Type::Row(row_id) = *t {
            self.fields += context.lookup_row_type(row_id).fields.len();
        }

        self.current = nesting;
        self.deepest = self.deepest.max(nesting);

        if let Type::Unification(_) = t {
            self.deepest_unsolved = self.deepest_unsolved.max(nesting);
        }

        Ok(FoldAction::Continue)
    }

    fn complete<Q>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _id: TypeId,
        result: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        self.current -= 1;

        Ok(result)
    }
}

struct Abbreviate {
    nesting: u32,
}

impl TypeFold for Abbreviate {
    fn transform<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        let abbreviated = context.unknown("...");

        if self.nesting >= ABBREVIATED_NESTING
            && let Type::Application(_, _) | Type::Function(_, _) = t
        {
            return Ok(FoldAction::Replace(abbreviated));
        }

        if let Type::Row(row_id) = *t {
            let row = context.lookup_row_type(row_id);
            let mut fields = row.fields.to_vec();
            let mut tail = row.tail;

            while fields.len() <= ABBREVIATED_FIELDS
                && let Some(current) = tail
                && let current = normalise::normalise(state, context, current)
                && let Type::Row(row_id) = *context.lookup_type(current)
            {
                let row = context.lookup_row_type(row_id);
                fields.extend(row.fields.iter().cloned());
                tail = row.tail;
            }

            if fields.len() > ABBREVIATED_FIELDS {
                fields.truncate(ABBREVIATED_FIELDS);
                let row = context.intern_row(fields, Some(abbreviated));

                return Ok(FoldAction::ReplaceThen(row));
            }
        }

        self.nesting += 1;

        Ok(FoldAction::Continue)
    }

    fn complete<Q>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _id: TypeId,
        result: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        self.nesting -= 1;

        Ok(result)
    }
}
