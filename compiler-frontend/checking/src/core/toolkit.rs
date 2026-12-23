//! Implements shared utilities for core type operations.

use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use indexing::{TermItemId, TypeItemId};
use lowering::{TermItemKind, TypeItemKind};

use rustc_hash::FxHashSet;
use smol_str::{SmolStr, format_smolstr};

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::substitute::{NameToType, SubstituteName};
use crate::core::walk::{self, TypeWalker};
use crate::core::{
    ApplicationArgument, CheckedClass, CheckedSynonym, ForallBinder, Name, Role, SmolStrId, Type,
    TypeFlags, TypeId, constraint, normalise, unification,
};
use crate::state::CheckState;

pub(crate) fn service_name<Q>(
    queries: &Q,
    (file_id, type_id): (FileId, TypeItemId),
) -> QueryResult<SmolStr>
where
    Q: super::pretty::PrettyQueries + ?Sized,
{
    let indexed = queries.indexed(file_id)?;
    let name = indexed.items[type_id].name.as_deref().unwrap_or("<Unknown>");
    let content = queries.content(file_id)?;
    let (parsed, _) = queries.parsed(file_id)?;
    Ok(match parsed.module_name(&content) {
        Some(module) => format_smolstr!("{module}.{name}"),
        None => SmolStr::new(name),
    })
}

pub struct InspectQuantified {
    pub binders: Vec<ForallBinder>,
    pub quantified: TypeId,
}

pub struct InspectFunction {
    pub arguments: Vec<TypeId>,
    pub result: TypeId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectMode {
    Some(usize),
    Full,
}

pub struct InstanceInfo {
    pub binders: Vec<ForallBinder>,
    pub constraints: Vec<TypeId>,
    pub arguments: Vec<ApplicationArgument>,
}

pub struct NewtypeInner {
    pub inner: TypeId,
    pub rigids: Vec<TypeId>,
}

pub(crate) fn application_head<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
    mut visit: impl FnMut(ApplicationArgument),
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    id = normalise::expand(state, context, id)?;
    while let Some((function, argument)) = context.lookup_type(id).application() {
        visit(argument);
        id = normalise::expand(state, context, function)?;
    }
    Ok(id)
}

pub fn extract_type_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<(TypeId, Vec<TypeId>)>
where
    Q: ExternalQueries,
{
    let mut arguments = Vec::new();

    let id = application_head(state, context, id, |argument| {
        if let ApplicationArgument::Type(argument) = argument {
            arguments.push(argument);
        }
    })?;

    arguments.reverse();
    Ok((id, arguments))
}

pub fn extract_all_applications<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<(TypeId, Vec<ApplicationArgument>)>
where
    Q: ExternalQueries,
{
    let mut arguments = Vec::new();

    let id = application_head(state, context, id, |argument| arguments.push(argument))?;

    arguments.reverse();
    Ok((id, arguments))
}

pub(crate) fn constructor_arguments<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    applied_type: TypeId,
) -> QueryResult<Vec<TypeId>>
where
    Q: ExternalQueries,
{
    let mut arguments = Vec::new();
    application_head(state, context, applied_type, |argument| {
        arguments.push(argument.type_id());
    })?;
    arguments.reverse();
    Ok(arguments)
}

pub(crate) fn instantiate_constructor_fields<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constructor_type: TypeId,
    arguments: &[TypeId],
) -> QueryResult<Vec<TypeId>>
where
    Q: ExternalQueries,
{
    let mut current = normalise::expand(state, context, constructor_type)?;
    let mut arguments = arguments.iter().copied();
    while let Type::Forall(binder_id, inner) = *context.lookup_type(current) {
        let binder = context.lookup_forall_binder(binder_id);
        let argument_type = arguments
            .next()
            .unwrap_or_else(|| context.intern_rigid(binder.name, state.depth, binder.kind));
        current = SubstituteName::one(state, context, binder.name, argument_type, inner)?;
        current = normalise::expand(state, context, current)?;
    }
    let InspectFunction { arguments, .. } = inspect_function(state, context, current)?;
    Ok(arguments)
}

pub fn lookup_file_type<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    type_id: TypeItemId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let kind = if file_id == context.id {
        state.checked.lookup_type_item_kind(type_id)
    } else {
        let checked = context.checked_dependency(file_id)?;
        checked.lookup_type_item_kind(type_id)
    };

    if let Some(kind) = kind { Ok(kind) } else { Ok(context.unknown("invalid type item")) }
}

pub fn lookup_file_term<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    term_id: TermItemId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let term = if file_id == context.id {
        state.checked.lookup_term_item_type(term_id)
    } else {
        let checked = context.checked_dependency(file_id)?;
        checked.lookup_term_item_type(term_id)
    };

    if let Some(term) = term { Ok(term) } else { Ok(context.unknown("invalid term item")) }
}

pub fn lookup_term_variable<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    resolution: lowering::TermVariableResolution,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    match resolution {
        lowering::TermVariableResolution::Binder(binder_id) => Ok(state
            .checked
            .node_types
            .lookup_binder(binder_id)
            .unwrap_or_else(|| context.unknown("unresolved binder"))),
        lowering::TermVariableResolution::Let(let_binding_id) => Ok(state
            .checked
            .node_types
            .lookup_let(let_binding_id)
            .unwrap_or_else(|| context.unknown("unresolved let"))),
        lowering::TermVariableResolution::RecordPun(pun_id) => Ok(state
            .checked
            .node_types
            .lookup_pun(pun_id)
            .unwrap_or_else(|| context.unknown("unresolved pun"))),
        lowering::TermVariableResolution::Reference(file_id, term_id) => {
            lookup_file_term(state, context, file_id, term_id)
        }
    }
}

pub fn lookup_file_class<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    item_id: TypeItemId,
) -> QueryResult<Option<CheckedClass>>
where
    Q: ExternalQueries,
{
    if file_id == context.id {
        Ok(state.checked.lookup_class(item_id))
    } else {
        let checked = context.checked_dependency(file_id)?;
        Ok(checked.lookup_class(item_id))
    }
}

pub fn lookup_name<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    name: Name,
) -> QueryResult<Option<SmolStrId>>
where
    Q: ExternalQueries,
{
    if name.file == context.id {
        Ok(state.checked.lookup_name(name))
    } else {
        context.checked_name_dependency(name)
    }
}

pub fn lookup_file_synonym<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    type_id: TypeItemId,
) -> QueryResult<Option<CheckedSynonym>>
where
    Q: ExternalQueries,
{
    if file_id == context.id {
        Ok(state.checked.lookup_synonym(type_id))
    } else {
        context.checked_synonym_dependency(file_id, type_id)
    }
}

pub fn lookup_file_type_operator<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    type_id: TypeItemId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let operator_kind = if file_id == context.id {
        state.checked.lookup_type_item_kind(type_id)
    } else {
        let checked = context.checked_dependency(file_id)?;
        checked.lookup_type_item_kind(type_id)
    };

    if let Some(operator_kind) = operator_kind {
        Ok(operator_kind)
    } else {
        Ok(context.unknown("invalid operator item"))
    }
}

pub fn resolve_type_operator_target<Q>(
    context: &CheckContext<Q>,
    file_id: FileId,
    type_id: TypeItemId,
) -> QueryResult<Option<(FileId, TypeItemId)>>
where
    Q: ExternalQueries,
{
    let resolve = |lowered: &lowering::LoweredModule| {
        lowered.tree.get_type_item_kind(type_id).and_then(|item| match item {
            TypeItemKind::Operator { resolution, .. } => *resolution,
            _ => None,
        })
    };

    if file_id == context.id {
        Ok(resolve(&context.lowered))
    } else {
        let lowered = context.queries.lowered(file_id)?;
        Ok(resolve(&lowered))
    }
}

pub fn resolve_term_operator_target<Q>(
    context: &CheckContext<Q>,
    file_id: FileId,
    term_id: TermItemId,
) -> QueryResult<Option<(FileId, TermItemId)>>
where
    Q: ExternalQueries,
{
    let resolve = |lowered: &lowering::LoweredModule| {
        lowered.tree.get_term_item_kind(term_id).and_then(|item| match item {
            TermItemKind::Operator { resolution, .. } => *resolution,
            _ => None,
        })
    };

    if file_id == context.id {
        Ok(resolve(&context.lowered))
    } else {
        let lowered = context.queries.lowered(file_id)?;
        Ok(resolve(&lowered))
    }
}

pub fn lookup_file_term_operator<Q>(
    state: &CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    term_id: TermItemId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let operator_type = if file_id == context.id {
        state.checked.lookup_term_item_type(term_id)
    } else {
        let checked = context.checked_dependency(file_id)?;
        checked.lookup_term_item_type(term_id)
    };

    if let Some(operator_type) = operator_type {
        Ok(operator_type)
    } else {
        Ok(context.unknown("invalid operator item"))
    }
}

pub fn inspect_quantified<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<InspectQuantified>
where
    Q: ExternalQueries,
{
    let mut binders = Vec::new();
    let mut current = normalise::expand(state, context, id)?;
    while let Type::Forall(binder_id, inner) = *context.lookup_type(current) {
        binders.push(context.lookup_forall_binder(binder_id));
        current = normalise::expand(state, context, inner)?;
    }

    Ok(InspectQuantified { binders, quantified: current })
}

pub fn inspect_function<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<InspectFunction>
where
    Q: ExternalQueries,
{
    inspect_function_with(state, context, id, InspectMode::Full)
}

pub fn inspect_function_with<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    mode: InspectMode,
) -> QueryResult<InspectFunction>
where
    Q: ExternalQueries,
{
    let mut arguments = Vec::new();
    let mut current = normalise::expand(state, context, id)?;
    while !matches!(mode, InspectMode::Some(required) if arguments.len() >= required)
        && let Some((argument, result)) = function_parts(state, context, current)?
    {
        arguments.push(argument);
        current = normalise::expand(state, context, result)?;
    }
    Ok(InspectFunction { arguments, result: current })
}

pub(crate) fn function_parts<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    current: TypeId,
) -> QueryResult<Option<(TypeId, TypeId)>>
where
    Q: ExternalQueries,
{
    match *context.lookup_type(current) {
        Type::Function(argument, result) => Ok(Some((argument, result))),
        Type::Application(function_argument, result) => {
            let function_argument = normalise::expand(state, context, function_argument)?;
            let Type::Application(function, argument) = *context.lookup_type(function_argument)
            else {
                return Ok(None);
            };
            let function = normalise::expand(state, context, function)?;
            Ok((function == context.prim.function).then_some((argument, result)))
        }
        _ => Ok(None),
    }
}

pub fn freshen_instance_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    canonical: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let InspectQuantified { binders, quantified } = inspect_quantified(state, context, canonical)?;

    if binders.is_empty() {
        return Ok(canonical);
    }

    let depth = state.depth;

    let mut substitution = NameToType::default();
    let mut freshened = Vec::new();

    for binder in &binders {
        let kind = SubstituteName::many(state, context, &substitution, binder.kind)?;

        let name = state.names.fresh();
        let rigid = context.intern_rigid(name, depth, kind);

        if let Some(text) = lookup_name(state, context, binder.name)? {
            state.checked.names.insert(name, text);
        }

        substitution.insert(binder.name, rigid);
        freshened.push(ForallBinder { visible: binder.visible, name, kind });
    }

    let quantified = SubstituteName::many(state, context, &substitution, quantified)?;
    Ok(context.intern_forall_iter(freshened, quantified))
}

pub fn instance_info<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    canonical: TypeId,
    resolution: (FileId, TypeItemId),
) -> QueryResult<Option<InstanceInfo>>
where
    Q: ExternalQueries,
{
    let InspectQuantified { binders, quantified } = inspect_quantified(state, context, canonical)?;

    let mut constraints = Vec::new();
    let current =
        peel_constraints(state, context, quantified, |_, constraint| constraints.push(constraint))?;

    let Some(current) = constraint::canonical::canonicalise(state, context, current)? else {
        return Ok(None);
    };

    let current = state.canonicals[current].clone();
    let file_id = current.file_id;
    let item_id = current.type_id;
    let arguments = current.arguments.to_vec();

    if (file_id, item_id) != resolution {
        return Ok(None);
    }

    Ok(Some(InstanceInfo { binders, constraints, arguments }))
}

pub fn instantiate_unifications<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let mut bindings = NameToType::default();
    id = normalise::expand(state, context, id)?;
    while let Type::Forall(binder_id, inner) = *context.lookup_type(id) {
        let binder = context.lookup_forall_binder(binder_id);
        let binder_kind = if bindings.is_empty() {
            binder.kind
        } else {
            SubstituteName::many(state, context, &bindings, binder.kind)?
        };
        let binder_kind = normalise::normalise(state, context, binder_kind);

        let replacement =
            state.fresh_unification_from_binder(context.queries, binder_kind, binder_id);
        bindings.insert(binder.name, replacement);
        id = normalise::expand(state, context, inner)?;
    }

    if bindings.is_empty() {
        return Ok(id);
    }
    let id = SubstituteName::many(state, context, &bindings, id)?;
    normalise::expand(state, context, id)
}

/// Replaces forall binders with rigid (skolem) variables.
pub fn skolemise_forall<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let mut bindings = NameToType::default();
    id = normalise::expand(state, context, id)?;
    while let Type::Forall(binder_id, inner) = *context.lookup_type(id) {
        let binder = context.lookup_forall_binder(binder_id);
        let binder_kind = if bindings.is_empty() {
            binder.kind
        } else {
            SubstituteName::many(state, context, &bindings, binder.kind)?
        };
        let binder_kind = normalise::normalise(state, context, binder_kind);

        let text = lookup_name(state, context, binder.name)?;
        let rigid = state.fresh_rigid_named(context.queries, binder_kind, text);
        bindings.insert(binder.name, rigid);
        id = normalise::expand(state, context, inner)?;
    }

    if bindings.is_empty() {
        return Ok(id);
    }
    let id = SubstituteName::many(state, context, &bindings, id)?;
    normalise::expand(state, context, id)
}

fn peel_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
    mut visit: impl FnMut(&mut CheckState, TypeId),
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    while let Type::Constrained(constraint, inner) =
        *context.lookup_type(normalise::expand(state, context, id)?)
    {
        visit(state, constraint);
        id = inner;
    }

    Ok(id)
}

/// Peels constraint layers, pushing each as a wanted.
pub fn collect_wanteds<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    peel_constraints(state, context, id, |state, constraint| {
        state.push_wanted(constraint);
    })
}

/// Peels constraint layers, pushing each as a given.
pub fn collect_givens<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    peel_constraints(state, context, id, |state, constraint| {
        state.push_given(constraint);
    })
}

/// Peels constraint layers without introducing givens or wanteds.
pub fn without_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    peel_constraints(state, context, id, |_, _| {})
}

pub fn contains_unification<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    unification: u32,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    struct ContainsUnification {
        unification: u32,
        contains: bool,
    }

    impl TypeWalker for ContainsUnification {
        fn visit<Q: ExternalQueries>(
            &mut self,
            _state: &mut CheckState,
            _context: &CheckContext<Q>,
            _id: TypeId,
            t: &Type,
        ) -> QueryResult<walk::WalkAction> {
            if let Type::Unification(unification) = t
                && *unification == self.unification
            {
                self.contains = true;
                Ok(walk::WalkAction::Break)
            } else {
                Ok(walk::WalkAction::Continue)
            }
        }

        fn may_visit(&self, flags: TypeFlags) -> bool {
            flags.has_unification()
        }
    }

    let mut walker = ContainsUnification { unification, contains: false };
    walk::walk_type(state, context, id, &mut walker)?;
    Ok(walker.contains)
}

pub fn contains_rigid<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    name: Name,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    struct ContainsRigid {
        name: Name,
        contains: bool,
    }

    impl TypeWalker for ContainsRigid {
        fn visit<Q: ExternalQueries>(
            &mut self,
            _state: &mut CheckState,
            _context: &CheckContext<Q>,
            _id: TypeId,
            t: &Type,
        ) -> QueryResult<walk::WalkAction> {
            if let Type::Rigid(name, _, _) = t
                && *name == self.name
            {
                self.contains = true;
                Ok(walk::WalkAction::Break)
            } else {
                Ok(walk::WalkAction::Continue)
            }
        }

        // Solved unification variables are walked through, and their
        // solutions may contain the rigid variable.
        fn may_visit(&self, flags: TypeFlags) -> bool {
            flags.has_variables()
        }
    }

    let mut walker = ContainsRigid { name, contains: false };
    walk::walk_type(state, context, id, &mut walker)?;
    Ok(walker.contains)
}

pub fn contains_free<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    struct ContainsFree {
        contains: bool,
    }

    impl TypeWalker for ContainsFree {
        fn visit<Q: ExternalQueries>(
            &mut self,
            _state: &mut CheckState,
            _context: &CheckContext<Q>,
            _id: TypeId,
            t: &Type,
        ) -> QueryResult<walk::WalkAction> {
            if let Type::Free(_) = t {
                self.contains = true;
                Ok(walk::WalkAction::Break)
            } else {
                Ok(walk::WalkAction::Continue)
            }
        }
    }

    let mut walker = ContainsFree { contains: false };
    walk::walk_type(state, context, id, &mut walker)?;
    Ok(walker.contains)
}

/// Whether a type contains an unknown type, including in the expansions of the
/// synonyms that it uses.
///
/// A type refers to a synonym by name, and the expansion of an invalid synonym
/// is an unknown type. The walk visits the expansion of each synonym once, so
/// the walk ends even when a synonym is recursive.
pub fn contains_unknown<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    struct ContainsUnknown {
        contains: bool,
        synonyms: FxHashSet<(FileId, TypeItemId)>,
    }

    impl TypeWalker for ContainsUnknown {
        fn visit<Q: ExternalQueries>(
            &mut self,
            state: &mut CheckState,
            context: &CheckContext<Q>,
            _id: TypeId,
            t: &Type,
        ) -> QueryResult<walk::WalkAction> {
            match *t {
                Type::Unknown(_) => self.contains = true,
                Type::Synonym(file_id, type_id) if self.synonyms.insert((file_id, type_id)) => {
                    let synonym = lookup_file_synonym(state, context, file_id, type_id)?;
                    if let Some(synonym) = synonym {
                        walk::walk_type(state, context, synonym.expansion, self)?;
                    }
                }
                _ => (),
            }

            if self.contains { Ok(walk::WalkAction::Break) } else { Ok(walk::WalkAction::Continue) }
        }

        fn may_visit(&self, flags: TypeFlags) -> bool {
            flags.may_contain_unknown()
        }
    }

    let mut walker = ContainsUnknown { contains: false, synonyms: FxHashSet::default() };
    walk::walk_type(state, context, id, &mut walker)?;
    Ok(walker.contains)
}

pub fn decompose_function<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    t: TypeId,
) -> QueryResult<Option<(TypeId, TypeId)>>
where
    Q: ExternalQueries,
{
    let t = normalise::expand(state, context, t)?;

    match *context.lookup_type(t) {
        Type::Function(argument, result) => Ok(Some((argument, result))),

        Type::Unification(unification_id) => {
            let argument = state.fresh_unification(context.queries, context.prim.t);
            let result = state.fresh_unification(context.queries, context.prim.t);

            let function = context.intern_function(argument, result);
            unification::solve(state, context, t, unification_id, function)?;

            Ok(Some((argument, result)))
        }

        Type::Application(partial, result) => {
            let partial = normalise::expand(state, context, partial)?;
            if let Type::Application(constructor, argument) = *context.lookup_type(partial) {
                let constructor = normalise::expand(state, context, constructor)?;
                if constructor == context.prim.function {
                    return Ok(Some((argument, result)));
                }
                if let Type::Unification(unification_id) = *context.lookup_type(constructor) {
                    unification::solve(
                        state,
                        context,
                        constructor,
                        unification_id,
                        context.prim.function,
                    )?;
                    return Ok(Some((argument, result)));
                }
            }
            Ok(None)
        }

        _ => Ok(None),
    }
}

pub fn decompose_type_application<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    type_id: TypeId,
) -> QueryResult<Option<(TypeId, TypeId)>>
where
    Q: ExternalQueries,
{
    let type_id = normalise::expand(state, context, type_id)?;
    let Type::Application(function, argument) = *context.lookup_type(type_id) else {
        return Ok(None);
    };
    Ok(Some((function, argument)))
}

pub fn lookup_file_roles<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    item_id: TypeItemId,
) -> QueryResult<Option<Arc<[Role]>>>
where
    Q: ExternalQueries,
{
    if file_id == context.id {
        Ok(state.checked.lookup_roles(item_id))
    } else {
        let checked = context.checked_dependency(file_id)?;
        Ok(checked.lookup_roles(item_id))
    }
}

pub fn lookup_file_kind_roles<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    file_id: FileId,
    item_id: TypeItemId,
) -> QueryResult<Option<Arc<[Role]>>>
where
    Q: ExternalQueries,
{
    if file_id == context.id {
        Ok(state.checked.lookup_kind_roles(item_id))
    } else {
        let checked = context.checked_dependency(file_id)?;
        Ok(checked.lookup_kind_roles(item_id))
    }
}

pub fn intern_type_reference<Q>(
    context: &CheckContext<Q>,
    file_id: FileId,
    item_id: TypeItemId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let is_synonym = |lowered: &lowering::LoweredModule| {
        matches!(lowered.tree.get_type_item_kind(item_id), Some(TypeItemKind::Synonym { .. }))
    };

    let is_synonym = if file_id == context.id {
        is_synonym(&context.lowered)
    } else {
        is_synonym(&*context.queries.lowered(file_id)?)
    };

    let t = if is_synonym {
        Type::Synonym(file_id, item_id)
    } else {
        Type::Constructor(file_id, item_id)
    };

    Ok(context.queries.intern_type(t))
}

pub fn is_newtype<Q>(
    context: &CheckContext<Q>,
    file_id: FileId,
    item_id: TypeItemId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let type_item = if file_id == context.id {
        context.lowered.tree.get_type_item_kind(item_id)
    } else {
        let lowered = context.queries.lowered(file_id)?;
        return Ok(matches!(
            lowered.tree.get_type_item_kind(item_id),
            Some(lowering::TypeItemKind::Newtype { .. })
        ));
    };
    Ok(matches!(type_item, Some(lowering::TypeItemKind::Newtype { .. })))
}

pub fn extract_type_constructor<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
) -> QueryResult<Option<(FileId, TypeItemId)>>
where
    Q: ExternalQueries,
{
    let head = application_head(state, context, id, |_| {})?;
    match *context.lookup_type(head) {
        Type::Constructor(file_id, item_id) | Type::Synonym(file_id, item_id) => {
            Ok(Some((file_id, item_id)))
        }
        _ => Ok(None),
    }
}

pub fn is_constructor_in_scope<Q>(
    context: &CheckContext<Q>,
    file_id: FileId,
    item_id: TypeItemId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let constructor_term_id = if file_id == context.id {
        context.indexed.data_constructors(item_id).next()
    } else {
        let indexed = context.queries.indexed(file_id)?;
        indexed.data_constructors(item_id).next()
    };

    let Some(constructor_term_id) = constructor_term_id else {
        return Ok(false);
    };

    Ok(context.resolved.is_term_in_scope(&context.prim_resolved, file_id, constructor_term_id))
}

pub fn get_newtype_inner<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    newtype_file: FileId,
    newtype_id: TypeItemId,
    newtype_type: TypeId,
) -> QueryResult<Option<NewtypeInner>>
where
    Q: ExternalQueries,
{
    if !is_newtype(context, newtype_file, newtype_id)? {
        return Ok(None);
    }

    let constructor_term_id = if newtype_file == context.id {
        context.indexed.data_constructors(newtype_id).next()
    } else {
        let indexed = context.queries.indexed(newtype_file)?;
        indexed.data_constructors(newtype_id).next()
    };

    let Some(constructor_term_id) = constructor_term_id else {
        return Ok(None);
    };

    let constructor_type = lookup_file_term(state, context, newtype_file, constructor_term_id)?;

    let (_, arguments) = extract_all_applications(state, context, newtype_type)?;

    let mut current = normalise::expand(state, context, constructor_type)?;
    let mut arguments = arguments.iter().copied();
    let mut rigids = Vec::new();

    while let Type::Forall(binder_id, inner) = *context.lookup_type(current) {
        let binder = context.lookup_forall_binder(binder_id);
        let replacement = if let Some(argument) = arguments.next() {
            argument.type_id()
        } else {
            let text = lookup_name(state, context, binder.name)?;
            let rigid = state.fresh_rigid_named(context.queries, binder.kind, text);
            rigids.push(rigid);
            rigid
        };

        current = SubstituteName::one(state, context, binder.name, replacement, inner)?;
        current = normalise::expand(state, context, current)?;
    }

    current = normalise::normalise(state, context, current);

    let InspectFunction { arguments, .. } = inspect_function(state, context, current)?;
    let [inner] = arguments[..] else { return Ok(None) };

    Ok(Some(NewtypeInner { inner, rigids }))
}
