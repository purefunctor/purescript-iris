//! Implements name-based type substitution for the core representation.

use std::ops::Index;

use rustc_hash::FxHashMap;
use smallvec::SmallVec;

use building_types::QueryResult;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::fold::{FoldAction, TypeFold, fold_type};
use crate::core::{Depth, ForallBinder, Name, Type, TypeFlags, TypeId};
use crate::state::{CheckState, UnificationState};

#[derive(Debug, Clone, Default)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RigidReplacement {
    name: Name,
    depth: Depth,
    type_id: TypeId,
}

/// A name-based replacement of rigid variables with fresh rigid variables.
///
/// Unlike [`NameToType`], this representation cannot contain non-rigid
/// replacement types.
#[derive(Debug, Clone, Default)]
pub struct RigidRenaming {
    replacements: FxHashMap<Name, RigidReplacement>,
}

impl RigidRenaming {
    pub fn insert<Q>(&mut self, context: &CheckContext<Q>, original: Name, replacement: TypeId)
    where
        Q: ExternalQueries,
    {
        let Type::Rigid(name, depth, _) = *context.lookup_type(replacement) else {
            unreachable!("invariant violated: expected a rigid variable");
        };
        let replacement = RigidReplacement { name, depth, type_id: replacement };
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
        fold_type(state, context, in_type, &mut SubstituteRigidName { renaming: self })
    }

    pub(crate) fn replacement(&self, original: Name) -> Option<(Name, Depth)> {
        self.replacements.get(&original).map(|replacement| (replacement.name, replacement.depth))
    }
}

/// Implements [`Name`]-based substitution for [`Type::Rigid`] variables.
///
/// Names are globally unique to the binder that introduced them. This property
/// is extremely useful for for instantiation, but it does not remove the need
/// for scope tracking. Instantiation can nest a type inside another copy of
/// itself, so that two enclosing foralls bind the same name. Substitution
/// leaves a name alone where a nested forall binds it again.
///
/// Substitution renames a nested binder when a replacement mentions its name,
/// so that the binder does not capture it. This does not cover a replacement
/// that is an unsolved unification variable which is later solved to a type
/// that mentions the name.
pub struct SubstituteName<'a> {
    bindings: NameBindings<'a>,
    may_capture: Option<bool>,
}

enum NameBindings<'a> {
    One(Name, TypeId),
    Many(&'a NameToType),
}

impl NameBindings<'_> {
    fn any<F>(&self, mut predicate: F) -> bool
    where
        F: FnMut(Name, TypeId) -> bool,
    {
        match *self {
            NameBindings::One(name, replacement) => predicate(name, replacement),
            NameBindings::Many(NameToType { bindings }) => {
                bindings.iter().any(|&(name, replacement)| predicate(name, replacement))
            }
        }
    }
}

impl SubstituteName<'_> {
    pub(crate) fn transitive<Q>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        substitution: &NameToType,
        mut id: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        if substitution.is_empty() {
            return Ok(id);
        }
        for _ in 0..=substitution.bindings.len() {
            let next = SubstituteName::many(state, context, substitution, id)?;
            if next == id {
                return Ok(id);
            }
            id = next;
        }
        let normalised = SubstituteName::many(state, context, substitution, id)?;
        assert_eq!(normalised, id, "invariant violated: cyclic substitution");
        Ok(id)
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
        let bindings = NameBindings::One(name, replacement);
        fold_type(state, context, in_type, &mut SubstituteName { bindings, may_capture: None })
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
        let bindings = NameBindings::Many(bindings);
        fold_type(state, context, in_type, &mut SubstituteName { bindings, may_capture: None })
    }
}

impl TypeFold for SubstituteName<'_> {
    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.may_substitute()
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
        if let Type::Rigid(name, _, _) = t {
            let replacement = match self.bindings {
                NameBindings::One(original, replacement) if original == *name => Some(replacement),
                NameBindings::One(_, _) => None,
                NameBindings::Many(bindings) => bindings.get(name).copied(),
            };
            if let Some(replacement) = replacement {
                return Ok(FoldAction::Replace(replacement));
            }
        }

        Ok(FoldAction::Continue)
    }

    #[inline(never)]
    fn fold_forall<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        binder: &mut ForallBinder,
        mut body: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let SubstituteName { bindings, may_capture } = self;
        let may_capture = *may_capture.get_or_insert_with(|| {
            bindings.any(|_, replacement| may_have_free(state, context, replacement))
        });

        if may_capture {
            body = rename_captured_binder(state, context, bindings, binder, body)?;
        }

        match self.bindings {
            NameBindings::One(original, _) if original == binder.name => Ok(body),
            NameBindings::Many(bindings) if bindings.contains_key(&binder.name) => {
                let mut bindings = NameToType::clone(bindings);
                bindings.remove(&binder.name);
                SubstituteName::many(state, context, &bindings, body)
            }
            NameBindings::One(_, _) | NameBindings::Many(_) => {
                fold_type(state, context, body, self)
            }
        }
    }
}

fn rename_captured_binder<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    bindings: &NameBindings,
    binder: &mut ForallBinder,
    body: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let original = binder.name;
    let is_captured = bindings.any(|name, replacement| {
        name != original
            && find_free(state, context, original, replacement).is_some()
            && find_free(state, context, name, body).is_some()
    });

    if !is_captured {
        return Ok(body);
    }

    let mut index = 0;
    let alternate = loop {
        let alternate = state.alternate_name(context, original, index)?;
        let is_mentioned = find_free(state, context, alternate, body).is_some()
            || bindings
                .any(|_, replacement| find_free(state, context, alternate, replacement).is_some());

        if !is_mentioned {
            break alternate;
        }
        index += 1;
    };

    binder.name = alternate;

    if let Some(FreeVariable { depth, kind }) = find_free(state, context, original, body) {
        let replacement = context.intern_rigid(alternate, depth, kind);
        SubstituteName::one(state, context, original, replacement, body)
    } else {
        Ok(body)
    }
}

fn may_have_free<Q>(state: &CheckState, context: &CheckContext<Q>, id: TypeId) -> bool
where
    Q: ExternalQueries,
{
    if let Type::Unification(id) = *context.lookup_type(id) {
        matches!(state.unifications.get(id).state(), UnificationState::Solved(_))
    } else {
        context.lookup_type_flags(id).has_variables()
    }
}

struct FreeVariable {
    depth: Depth,
    kind: TypeId,
}

fn find_free<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    name: Name,
    mut id: TypeId,
) -> Option<FreeVariable>
where
    Q: ExternalQueries,
{
    while context.lookup_type_flags(id).has_variables() {
        let find_child = |id: TypeId| find_free(state, context, name, id);

        let (found, next) = match *context.lookup_type(id) {
            Type::Rigid(rigid, depth, kind) if rigid == name => {
                return Some(FreeVariable { depth, kind });
            }
            Type::Rigid(_, _, kind) => (None, Some(kind)),
            Type::Unification(id) => match state.unifications.get(id).state() {
                UnificationState::Unsolved => (None, None),
                UnificationState::Solved(solution) => (None, Some(solution)),
            },
            Type::Forall(binder_id, inner) => {
                let binder = context.lookup_forall_binder(binder_id);
                (find_child(binder.kind), (binder.name != name).then_some(inner))
            }
            Type::Application(first, second)
            | Type::KindApplication(first, second)
            | Type::Constrained(first, second)
            | Type::ConstraintOrigin(first, second)
            | Type::Function(first, second)
            | Type::Kinded(first, second) => (find_child(first), Some(second)),
            Type::Row(row_id) => {
                let row = context.lookup_row_type(row_id);
                (row.fields.iter().find_map(|field| find_child(field.id)), row.tail)
            }
            Type::Services(set_id) => {
                let set = context.lookup_service_set(set_id);
                (set.members.iter().find_map(|member| find_child(member.service)), set.tail)
            }
            Type::Constructor(_, _)
            | Type::Synonym(_, _)
            | Type::Integer(_)
            | Type::String(_, _)
            | Type::Free(_)
            | Type::Unknown(_) => (None, None),
        };

        if found.is_some() {
            return found;
        }
        id = next?;
    }

    None
}

struct SubstituteRigidName<'a> {
    renaming: &'a RigidRenaming,
}

impl TypeFold for SubstituteRigidName<'_> {
    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.may_substitute()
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
            && let Some(replacement) = self.renaming.replacements.get(name)
        {
            Ok(FoldAction::Replace(replacement.type_id))
        } else {
            Ok(FoldAction::Continue)
        }
    }

    fn fold_forall_body<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        name: Name,
        body: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        if self.renaming.replacements.contains_key(&name) {
            let mut renaming = RigidRenaming::clone(self.renaming);
            renaming.replacements.remove(&name);

            renaming.substitute(state, context, body)
        } else {
            fold_type(state, context, body, self)
        }
    }
}
