//! Implements name-based type substitution for the core representation.

use std::hash::BuildHasher;
use std::ops::Index;

use rustc_hash::FxBuildHasher;
use smallvec::SmallVec;

use building_types::QueryResult;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::fold::{FoldAction, TypeFold, fold_type, fold_type_core};
use crate::core::{Depth, Name, Type, TypeFlags, TypeId};
use crate::state::CheckState;

#[derive(Debug, Default)]
pub struct NameToType {
    bindings: SmallVec<[(Name, TypeId); 4]>,
}

impl NameToType {
    pub fn get(&self, name: &Name) -> Option<&TypeId> {
        self.bindings.iter().find(|(bound, _)| bound == name).map(|(_, type_id)| type_id)
    }

    pub fn insert(&mut self, name: Name, type_id: TypeId) {
        if let Some((_, bound_type_id)) = self.bindings.iter_mut().find(|(bound, _)| *bound == name)
        {
            *bound_type_id = type_id;
        } else {
            self.bindings.push((name, type_id));
        }
    }

    pub fn remove(&mut self, name: &Name) {
        self.bindings.retain(|(bound, _)| bound != name);
    }

    pub fn contains_key(&self, name: &Name) -> bool {
        self.get(name).is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }
}

impl Index<&Name> for NameToType {
    type Output = TypeId;

    fn index(&self, name: &Name) -> &TypeId {
        self.get(name).expect("invariant violated: expected a bound name")
    }
}

/// A name-based replacement of rigid variables with fresh rigid variables.
///
/// Unlike [`NameToType`], this representation cannot contain non-rigid
/// replacement types.
#[derive(Debug, Default)]
pub struct RigidRenaming {
    replacements: NameToType,
}

impl RigidRenaming {
    pub fn insert<Q>(&mut self, context: &CheckContext<Q>, original: Name, replacement: TypeId)
    where
        Q: ExternalQueries,
    {
        assert!(matches!(context.lookup_type(replacement), Type::Rigid(..)));
        self.replacements.insert(original, replacement);
    }

    pub fn substitute<Q>(
        &self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        in_type: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        SubstituteName::many(state, context, &self.replacements, in_type)
    }

    pub(crate) fn replacement<Q: ExternalQueries>(
        &self,
        context: &CheckContext<Q>,
        original: Name,
    ) -> Option<(Name, Depth)> {
        let &replacement = self.replacements.get(&original)?;
        let Type::Rigid(name, depth, _) = *context.lookup_type(replacement) else {
            unreachable!("invariant violated: expected a rigid variable");
        };
        Some((name, depth))
    }
}

/// Implements [`Name`]-based substitution for [`Type::Rigid`] variables.
///
/// Names are globally unique, removing the need for scope tracking and
/// removing the need for capture-avoiding substitutions. This property
/// is extremely useful for for instantiation.
pub struct SubstituteName<'a> {
    bindings: &'a [(Name, TypeId)],
    recent: [Option<(TypeId, TypeId)>; 16],
}

impl<'a> SubstituteName<'a> {
    pub(crate) fn new(bindings: &'a NameToType) -> SubstituteName<'a> {
        SubstituteName { bindings: &bindings.bindings, recent: [None; 16] }
    }

    pub(super) fn none<Q: ExternalQueries>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
    ) -> QueryResult<TypeId> {
        fold_type(state, context, id, &mut SubstituteName { bindings: &[], recent: [None; 16] })
    }

    pub fn one<Q>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        name: Name,
        replacement: TypeId,
        in_type: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let bindings = &[(name, replacement)];
        fold_type(state, context, in_type, &mut SubstituteName { bindings, recent: [None; 16] })
    }

    pub fn many<Q>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        bindings: &NameToType,
        in_type: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let [result] = SubstituteName::in_types(state, context, bindings, [in_type])?;
        Ok(result)
    }

    pub(crate) fn in_types<Q: ExternalQueries, const N: usize>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        bindings: &NameToType,
        mut types: [TypeId; N],
    ) -> QueryResult<[TypeId; N]> {
        let mut folder = SubstituteName::new(bindings);
        for id in &mut types {
            *id = fold_type(state, context, *id, &mut folder)?;
        }
        Ok(types)
    }
}

impl TypeFold for SubstituteName<'_> {
    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.may_zonk() || (!self.bindings.is_empty() && flags.has_rigid())
    }

    fn transform<Q>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<FoldAction>
    where
        Q: ExternalQueries,
    {
        if let Type::Rigid(name, _, _) = t
            && let Some(&(_, replacement)) =
                self.bindings.iter().find(|(original, _)| original == name)
        {
            return Ok(FoldAction::Replace(replacement));
        }

        Ok(FoldAction::Continue)
    }

    fn fold<Q: ExternalQueries>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        flags: TypeFlags,
    ) -> QueryResult<TypeId> {
        let slot = FxBuildHasher.hash_one(id) as usize % self.recent.len();
        if let Some((key, result)) = self.recent[slot]
            && key == id
        {
            #[cfg(debug_assertions)]
            {
                let mut fresh = SubstituteName { bindings: self.bindings, recent: [None; 16] };
                debug_assert_eq!(result, fresh.fold(state, context, id, flags)?);
            }
            return Ok(result);
        }
        let result = fold_type_core(state, context, id, flags, self)?;
        self.recent[slot] = Some((id, result));
        Ok(result)
    }
}
