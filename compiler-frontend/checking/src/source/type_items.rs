use std::rc::Rc;
use std::sync::Arc;
use std::{iter, mem};

use building_types::QueryResult;
use files::FileId;
use indexing::{IndexedTypeItemKind, TermItemId, TypeItemId};
use itertools::{Itertools, izip};
use lowering::{
    ClassDeclaration, DataDeclaration, LoweringError, NewtypeDeclaration, RecursiveGroup, Scc,
    TermItemKind, TypeGroup, TypeItemKind, TypeKind, TypeSynonymDeclaration, TypeVariableBinding,
};
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::SmolStr;

use crate::context::CheckContext;
use crate::core::constraint::{bundles, compiler};
use crate::core::substitute::SubstituteName;
use crate::core::walk::{TypeWalker, WalkAction, walk_type};
use crate::core::{
    ApplicationArgument, CheckedClass, CheckedClassMember, CheckedDataDeclaration,
    CheckedSuperclass, CheckedSynonym, ForallBinder, Name, Role, Type, TypeFlags, TypeId, fd, fold,
    generalise, normalise, signature, toolkit, unification, zonk,
};
use crate::error::{ErrorCrumb, ErrorKind, TypeErrorKind, UnificationErrorKind};
use crate::evidence::SuperclassId;
use crate::source::{roles, types};
use crate::state::{CheckState, SourceTypeVariableKey};
use crate::{ExternalQueries, tree};

pub(super) struct PendingType {
    source_id: lowering::TypeId,
    pub(super) type_id: TypeId,
}

struct PendingDataType {
    signature: Option<signature::DecomposedSignature>,
    parameters: Vec<ForallBinder>,
    annotations: Vec<Option<lowering::TypeId>>,
    constructors: Vec<(TermItemId, Vec<PendingType>)>,
    declared_roles: Arc<[lowering::Role]>,
}

struct PendingSynonymType {
    signature: Option<signature::DecomposedSignature>,
    parameters: Vec<ForallBinder>,
    synonym: Option<PendingType>,
}

struct PendingClassType {
    signature: Option<signature::DecomposedSignature>,
    parameters: Vec<ForallBinder>,
    superclasses: Vec<CheckedSuperclass>,
    functional_dependencies: Arc<[fd::Fd]>,
    members: Vec<(TermItemId, PendingType)>,
}

#[derive(Default)]
struct TypeSccState {
    data: Vec<(TypeItemId, PendingDataType)>,
    synonym: Vec<(TypeItemId, PendingSynonymType)>,
    class: Vec<(TypeItemId, PendingClassType)>,
    foreign: Vec<(TypeItemId, Arc<[lowering::Role]>)>,
    kind_variables: FxHashSet<Name>,
    reported_kind_variables: FxHashSet<Name>,
}

#[derive(Default)]
struct ApplyKinds {
    references: FxHashMap<TypeItemId, TypeId>,
}

impl ApplyKinds {
    fn on<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let id = zonk::zonk(state, context, id)?;
        fold::fold_type(state, context, id, self)
    }
}

impl fold::TypeFold for ApplyKinds {
    fn transform<Q>(
        &mut self,
        _state: &mut CheckState,
        context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<fold::FoldAction>
    where
        Q: ExternalQueries,
    {
        let (Type::Constructor(file_id, item_id) | Type::Synonym(file_id, item_id)) = t else {
            return Ok(fold::FoldAction::Continue);
        };

        if *file_id != context.id {
            return Ok(fold::FoldAction::Continue);
        }

        let reference = self.references.get(item_id).copied();
        Ok(reference.map_or(fold::FoldAction::Continue, fold::FoldAction::Replace))
    }
}

struct ReplaceUnsolved {
    unknown: TypeId,
    unbound: Vec<Name>,
    replaced: Vec<Name>,
    has_unsolved: bool,
    has_unknown_kind: bool,
}

impl ReplaceUnsolved {
    fn on<Q>(
        state: &mut CheckState,
        context: &CheckContext<Q>,
        scc: &mut TypeSccState,
        item_id: TypeItemId,
        PendingType { source_id, type_id }: PendingType,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        let type_id = zonk::zonk(state, context, type_id)?;
        let flags = context.lookup_type_flags(type_id);
        let unbound = unbound_kind_variables(state, context, scc, item_id, type_id)?;

        if !flags.has_unification() && unbound.is_empty() {
            return Ok(type_id);
        }

        let declaration_crumb = ErrorCrumb::TypeDeclaration(item_id);
        let has_free = toolkit::contains_free(state, context, type_id)?;
        let unknown = context.unknown("unsolved");
        let mut folder = ReplaceUnsolved {
            unknown,
            unbound,
            replaced: Vec::new(),
            has_unsolved: false,
            has_unknown_kind: state.invalid_kind_annotation,
        };
        let type_id = fold::fold_type(state, context, type_id, &mut folder)?;

        if !folder.has_unsolved && folder.replaced.is_empty() {
            return Ok(type_id);
        }

        let source_crumb = ErrorCrumb::CheckingKind(source_id);
        let mut errors = state.checked.errors.iter();
        let has_other_error = errors.any(|error| {
            let is_mismatch = matches!(
                error.kind,
                ErrorKind::Type(TypeErrorKind::TypeSignatureVariableMismatch { .. })
            );

            error.crumbs.contains(&source_crumb)
                || (is_mismatch && error.crumbs.contains(&declaration_crumb))
        });

        let has_unknown = flags.has_unknown() || folder.has_unknown_kind;

        let mut replaced = folder.replaced.iter();
        let all_reported = replaced.all(|name| scc.reported_kind_variables.contains(name));
        let already_reported = all_reported && !folder.has_unsolved;

        if has_free || has_unknown || has_other_error || already_reported {
            state.with_error_crumb(declaration_crumb, |state| {
                state.with_error_crumb(source_crumb, |state| state.absorb_unknown(type_id));
            });
        } else {
            report_ambiguous(state, item_id, PendingType { source_id, type_id }, None);
            scc.reported_kind_variables.extend(folder.replaced);
        }

        Ok(type_id)
    }

    fn replace_in_kind<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        kind: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        if !fold::TypeFold::may_change(self, context.lookup_type_flags(kind)) {
            return Ok(kind);
        }

        let kind = compiler::recursively_normalise(state, context, kind)?;
        fold::fold_type(state, context, kind, self)
    }
}

struct MentionedVariables<'v> {
    variables: &'v FxHashSet<Name>,
    mentioned: Vec<Name>,
}

impl TypeWalker for MentionedVariables<'_> {
    fn visit<Q>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<WalkAction>
    where
        Q: ExternalQueries,
    {
        if let Type::Rigid(name, _, _) = t
            && self.variables.contains(name)
            && !self.mentioned.contains(name)
        {
            self.mentioned.push(*name);
        }

        Ok(WalkAction::Continue)
    }

    fn may_visit(&self, flags: TypeFlags) -> bool {
        flags.has_variables()
    }
}

fn unbound_kind_variables<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &TypeSccState,
    item_id: TypeItemId,
    type_id: TypeId,
) -> QueryResult<Vec<Name>>
where
    Q: ExternalQueries,
{
    if scc.kind_variables.is_empty() {
        return Ok(Vec::new());
    }

    let mut walker = MentionedVariables { variables: &scc.kind_variables, mentioned: Vec::new() };
    walk_type(state, context, type_id, &mut walker)?;

    let MentionedVariables { mentioned: mut unbound, .. } = walker;

    if !unbound.is_empty()
        && let Some(kind) = state.checked.lookup_type_item_kind(item_id)
    {
        let quantified = toolkit::inspect_quantified(state, context, kind)?;
        unbound.retain(|&name| quantified.binders.iter().all(|binder| binder.name != name));
    }

    Ok(unbound)
}

fn report_ambiguous(
    state: &mut CheckState,
    item_id: TypeItemId,
    PendingType { source_id, type_id }: PendingType,
    parameter_of: Option<TypeItemId>,
) {
    state.with_error_crumb(ErrorCrumb::TypeDeclaration(item_id), |state| {
        state.with_error_crumb(ErrorCrumb::CheckingKind(source_id), |state| {
            state.insert_error(TypeErrorKind::AmbiguousTypeOrKind { type_id, parameter_of });
        });
    });
}

impl fold::TypeFold for ReplaceUnsolved {
    fn may_change(&self, flags: TypeFlags) -> bool {
        flags.has_unification() || (flags.has_rigid() && !self.unbound.is_empty())
    }

    fn transform<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        _id: TypeId,
        t: &Type,
    ) -> QueryResult<fold::FoldAction>
    where
        Q: ExternalQueries,
    {
        let replacement = match *t {
            Type::Unification(unification_id) => {
                let kind = state.unifications.get(unification_id).kind;
                let kind = zonk::zonk(state, context, kind)?;

                self.has_unsolved = true;
                self.has_unknown_kind |= context.lookup_type_flags(kind).has_unknown();
                self.unknown
            }
            Type::Rigid(name, _, kind) if self.unbound.contains(&name) => {
                if !self.replaced.contains(&name) {
                    self.replaced.push(name);
                }

                self.has_unknown_kind |= context.lookup_type_flags(kind).has_unknown();
                self.unknown
            }
            Type::Forall(binder_id, inner) => {
                let ForallBinder { visible, name, kind } = context.lookup_forall_binder(binder_id);
                let kind = self.replace_in_kind(state, context, kind)?;
                let binder_id = context.intern_forall_binder(ForallBinder { visible, name, kind });
                let inner = fold::fold_type(state, context, inner, self)?;
                context.intern_forall(binder_id, inner)
            }
            Type::Rigid(name, depth, kind) => {
                let kind = self.replace_in_kind(state, context, kind)?;
                context.intern_rigid(name, depth, kind)
            }
            _ => return Ok(fold::FoldAction::Continue),
        };

        Ok(fold::FoldAction::Replace(replacement))
    }
}

#[derive(Default)]
struct RemoveConstraints {
    removed: bool,
    constrained: Option<TypeId>,
    folded: FxHashMap<TypeId, TypeId>,
}

impl fold::TypeFold for RemoveConstraints {
    fn transform<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        _t: &Type,
    ) -> QueryResult<fold::FoldAction>
    where
        Q: ExternalQueries,
    {
        if let Some(&folded) = self.folded.get(&id) {
            return Ok(fold::FoldAction::Replace(folded));
        }

        let expanded = normalise::expand(state, context, id)?;

        if let Type::Constrained(constraint, inner) = *context.lookup_type(expanded) {
            self.removed = true;

            let constraint = normalise::expand(state, context, constraint)?;
            if !matches!(*context.lookup_type(constraint), Type::Unknown(_)) {
                self.constrained.get_or_insert(expanded);
            }

            return Ok(fold::FoldAction::ReplaceThen(inner));
        }

        if expanded == id {
            Ok(fold::FoldAction::Continue)
        } else {
            Ok(fold::FoldAction::ReplaceThen(expanded))
        }
    }

    fn complete<Q>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        id: TypeId,
        result: TypeId,
    ) -> QueryResult<TypeId>
    where
        Q: ExternalQueries,
    {
        self.folded.insert(id, result);
        Ok(result)
    }
}

/// Checks all type items in topological order.
///
/// The order is determined by [`GroupedModule::type_groups`] in [`lowering`].
/// The algorithm accounts for items that appear in [`RecursiveKinds`] by
/// filtering and populating these items with [`Type::Unknown`]. This
/// enables checking of other binding groups, which may be unaffected.
///
/// [`GroupedModule::type_groups`]: lowering::GroupedModule::type_groups
/// [`RecursiveKinds`]: LoweringError::RecursiveKinds
/// [`Type::Unknown`]: crate::core::Type::Unknown
pub fn check_type_items<Q>(state: &mut CheckState, context: &CheckContext<Q>) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    for group in &context.grouped.type_groups {
        state.invalid_kind_annotation = false;

        let scc = match group {
            TypeGroup::Signature(item) => {
                state.with_error_crumb(ErrorCrumb::TypeDeclaration(*item), |state| {
                    check_type_signature(state, context, *item)
                })?;

                let scc = Scc::Base(*item);
                let items = scc.as_slice();
                let mut scc_state = TypeSccState::default();

                finalise_type_binding_group(
                    state,
                    context,
                    &scc,
                    items,
                    &mut scc_state,
                    KindSource::Signature,
                )?;
                continue;
            }
            TypeGroup::Declarations(scc) => scc,
        };

        let (items, skipped) = partition_type_items(context, scc);
        populate_skipped_items(state, context, &skipped);

        let mut scc_state = TypeSccState::default();

        for &item in &items {
            if state.checked.type_item_kinds.contains_key(&item) {
                continue;
            }

            state.with_error_crumb(ErrorCrumb::TypeDeclaration(item), |state| {
                check_type_signature(state, context, item)
            })?;
            finalise_type_binding_group(
                state,
                context,
                scc,
                &[item],
                &mut scc_state,
                KindSource::Signature,
            )?;
        }

        if scc.is_recursive() {
            prepare_binding_group(state, context, &items)?;
        }

        for &item in &items {
            state.with_error_crumb(ErrorCrumb::TypeDeclaration(item), |state| {
                check_type_equation(state, context, &mut scc_state, item)
            })?;
        }

        let apply_kinds = finalise_type_binding_group(
            state,
            context,
            scc,
            &items,
            &mut scc_state,
            KindSource::Declaration,
        )?;
        apply_group_kinds(state, context, &items, &mut scc_state, apply_kinds)?;
        finalise_roles(state, context, &mut scc_state, scc.is_recursive())?;

        let mismatched = mismatched_kind_variables(state, context, &scc_state)?;
        scc_state.reported_kind_variables.extend(mismatched);

        if has_invalid_type(state, context, &items, &scc_state)? {
            scc_state.reported_kind_variables.extend(&scc_state.kind_variables);
        }

        finalise_data_declarations(state, context, &mut scc_state)?;
        finalise_synonym_replacements(state, context, &mut scc_state)?;
        finalise_classes(state, context, &mut scc_state)?;
    }
    Ok(())
}

fn prepare_binding_group<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    items: &[TypeItemId],
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    for &item_id in items {
        if state.checked.type_item_kinds.contains_key(&item_id) {
            continue;
        }
        let kind = state.fresh_unification(context.queries, context.prim.t);
        state.checked.type_item_kinds.insert(item_id, kind);
    }

    for &item_id in items {
        if let Some(TypeItemKind::Operator { resolution, .. }) =
            context.lowered.tree.get_type_item_kind(item_id)
        {
            check_type_operator(state, context, item_id, *resolution)?;
        }
    }

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KindSource {
    Signature,
    Declaration,
}

fn finalise_type_binding_group<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &Scc<TypeItemId>,
    items: &[TypeItemId],
    scc_state: &mut TypeSccState,
    source: KindSource,
) -> QueryResult<ApplyKinds>
where
    Q: ExternalQueries,
{
    let mut pending = Vec::with_capacity(items.len());

    for &item_id in items {
        let Some(kind) = state.checked.type_item_kinds.get(&item_id).copied() else {
            continue;
        };

        let kind = zonk::zonk(state, context, kind)?;
        let unsolved = generalise::unsolved_unifications(state, context, kind)?;

        let (kind, unsolved) = if unsolved.is_empty() {
            (kind, unsolved)
        } else {
            let normalised = compiler::recursively_normalise(state, context, kind)?;
            let remaining = generalise::unsolved_unifications(state, context, normalised)?;

            if remaining.len() < unsolved.len() {
                (normalised, remaining)
            } else {
                (kind, unsolved)
            }
        };

        pending.push((item_id, kind, unsolved));
    }

    let mut apply_kinds = ApplyKinds::default();

    for (item_id, kind, unsolved) in pending {
        let generalise::GeneralisedType { type_id: kind, parameters } = match source {
            KindSource::Signature => {
                let type_id = generalise::generalise_signature(state, context, kind, &unsolved)?;

                generalise::GeneralisedType { type_id, parameters: Vec::new() }
            }
            KindSource::Declaration => {
                generalise::generalise_unsolved_with_parameters(state, context, kind, &unsolved)?
            }
        };

        state.checked.type_item_kinds.insert(item_id, kind);

        if scc.is_recursive() && !parameters.is_empty() {
            let reference = toolkit::intern_type_reference(context, context.id, item_id)?;
            let reference = parameters.iter().fold(reference, |reference, parameter| {
                context.intern_kind_application(reference, parameter.rigid)
            });

            let reference = zonk::zonk(state, context, reference)?;
            apply_kinds.references.insert(item_id, reference);

            let variables = parameters.iter().map(|parameter| {
                let ForallBinder { name, .. } = context.lookup_forall_binder(parameter.binder);
                name
            });

            scc_state.kind_variables.extend(variables);
        }
    }

    Ok(apply_kinds)
}

fn apply_group_kinds<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    items: &[TypeItemId],
    scc: &mut TypeSccState,
    mut apply_kinds: ApplyKinds,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    if apply_kinds.references.is_empty() {
        return Ok(());
    }

    for item_id in items {
        let Some(kind) = state.checked.type_item_kinds.get(item_id).copied() else {
            continue;
        };

        let kind = apply_kinds.on(state, context, kind)?;
        state.checked.type_item_kinds.insert(*item_id, kind);
    }

    for (_, PendingDataType { constructors, .. }) in &mut scc.data {
        for (_, arguments) in constructors {
            for PendingType { type_id, .. } in arguments {
                *type_id = apply_kinds.on(state, context, *type_id)?;
            }
        }
    }

    for (_, PendingSynonymType { synonym, .. }) in &mut scc.synonym {
        if let Some(PendingType { type_id, .. }) = synonym {
            *type_id = apply_kinds.on(state, context, *type_id)?;
        }
    }

    for (_, PendingClassType { superclasses, members, .. }) in &mut scc.class {
        for CheckedSuperclass { constraint, .. } in superclasses {
            *constraint = apply_kinds.on(state, context, *constraint)?;
        }

        for (_, PendingType { type_id, .. }) in members {
            *type_id = apply_kinds.on(state, context, *type_id)?;
        }
    }

    Ok(())
}

fn mismatched_kind_variables<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &TypeSccState,
) -> QueryResult<Vec<Name>>
where
    Q: ExternalQueries,
{
    if scc.kind_variables.is_empty() {
        return Ok(Vec::new());
    }

    let mismatched = state.checked.errors.iter().filter_map(|error| match error.kind {
        ErrorKind::Unification(UnificationErrorKind::CannotUnify { outer: (t1, t2), .. }) => {
            Some([t1, t2])
        }
        ErrorKind::Type(TypeErrorKind::InvalidTypeApplication {
            function_type,
            argument_type,
            ..
        }) => Some([function_type, argument_type]),
        _ => None,
    });

    let mismatched = mismatched.flatten().collect_vec();
    let mut walker = MentionedVariables { variables: &scc.kind_variables, mentioned: Vec::new() };

    for type_id in mismatched {
        walk_type(state, context, type_id, &mut walker)?;
    }

    Ok(walker.mentioned)
}

fn has_invalid_type<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    items: &[TypeItemId],
    scc: &TypeSccState,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    if scc.kind_variables.is_empty() {
        return Ok(false);
    }

    let kinds = items.iter().filter_map(|item_id| state.checked.lookup_type_item_kind(*item_id));
    let kinds = kinds.collect_vec();

    let data = scc.data.iter().map(|(_, PendingDataType { parameters, .. })| parameters);
    let synonym = scc.synonym.iter().map(|(_, PendingSynonymType { parameters, .. })| parameters);
    let class = scc.class.iter().map(|(_, PendingClassType { parameters, .. })| parameters);

    let parameters = data.chain(synonym).chain(class).flatten();
    let parameters = parameters.map(|ForallBinder { kind, .. }| *kind);

    let constructors = scc.data.iter().flat_map(|(_, PendingDataType { constructors, .. })| {
        constructors.iter().flat_map(|(_, arguments)| arguments)
    });

    let synonyms = scc.synonym.iter().filter_map(|(_, pending)| pending.synonym.as_ref());

    let members = scc.class.iter().flat_map(|(_, PendingClassType { members, .. })| {
        members.iter().map(|(_, PendingType { type_id, .. })| *type_id)
    });

    let superclasses = scc.class.iter().flat_map(|(_, PendingClassType { superclasses, .. })| {
        superclasses.iter().map(|CheckedSuperclass { constraint, .. }| *constraint)
    });

    let types = constructors.chain(synonyms).map(|PendingType { type_id, .. }| *type_id);
    let types = types.chain(members).chain(superclasses).chain(parameters).chain(kinds);

    for type_id in types {
        if toolkit::contains_unknown(state, context, type_id)?
            || toolkit::contains_free(state, context, type_id)?
        {
            return Ok(true);
        }
    }

    Ok(false)
}

fn partition_type_items<Q>(
    context: &CheckContext<Q>,
    scc: &Scc<TypeItemId>,
) -> (Vec<TypeItemId>, Vec<TypeItemId>)
where
    Q: ExternalQueries,
{
    let mut checked = Vec::new();
    let mut skipped = Vec::new();

    for &item_id in scc.as_slice() {
        if is_recursive_kind(context, item_id) {
            skipped.push(item_id);
        } else {
            checked.push(item_id);
        }
    }

    (checked, skipped)
}

fn is_recursive_kind<Q>(context: &CheckContext<Q>, item_id: TypeItemId) -> bool
where
    Q: ExternalQueries,
{
    context.grouped.cycle_errors.iter().any(|error| {
        let LoweringError::RecursiveKinds(RecursiveGroup { group }) = error else {
            return false;
        };
        group.contains(&item_id)
    })
}

fn populate_skipped_items<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    items: &[TypeItemId],
) where
    Q: ExternalQueries,
{
    let unknown = context.unknown("invalid recursive type");
    let skipped = items.iter().map(|item| (*item, unknown));
    state.checked.type_item_kinds.extend(skipped);
}

fn check_type_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let Some(item) = context.lowered.tree.get_type_item_kind(item_id) else {
        return Ok(());
    };

    match item {
        TypeItemKind::Data { signature, .. } => {
            let Some(signature) = signature else { return Ok(()) };
            check_signature_kind(state, context, item_id, *signature)?;
        }
        TypeItemKind::Newtype { signature, .. } => {
            let Some(signature) = signature else { return Ok(()) };
            check_signature_kind(state, context, item_id, *signature)?;
        }
        TypeItemKind::Synonym { signature, .. } => {
            let Some(signature) = signature else { return Ok(()) };
            check_signature_kind(state, context, item_id, *signature)?;
        }
        TypeItemKind::Class { signature, .. } => {
            let Some(signature) = signature else { return Ok(()) };
            check_signature_kind(state, context, item_id, *signature)?;
        }
        TypeItemKind::Foreign { signature, .. } => {
            let Some(signature) = signature else { return Ok(()) };
            check_signature_kind(state, context, item_id, *signature)?;
        }
        TypeItemKind::Operator { .. } => {}
    }

    Ok(())
}

fn check_signature_kind<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
    signature: lowering::TypeId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let (checked_kind, _) = types::check_kind(state, context, signature, context.prim.t)?;
    let checked_kind = reject_constraints(state, context, signature, checked_kind)?;
    state.checked.type_item_kinds.insert(item_id, checked_kind);
    Ok(())
}

fn reject_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature: lowering::TypeId,
    kind: TypeId,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    let mut folder = RemoveConstraints::default();
    let unconstrained = fold::fold_type(state, context, kind, &mut folder)?;

    if !folder.removed {
        return Ok(kind);
    }

    if let Some(constrained) = folder.constrained {
        state.with_error_crumb(ErrorCrumb::CheckingKind(signature), |state| {
            state.insert_error(TypeErrorKind::ConstraintInKind { constrained });
        });
    }

    remove_binder_constraints(state, context, signature, &mut folder)?;
    Ok(unconstrained)
}

fn remove_binder_constraints<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature: lowering::TypeId,
    folder: &mut RemoveConstraints,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let mut current = Some(signature);

    while let Some(id) = current
        && let Some(TypeKind::Forall { bindings, inner }) = context.lowered.tree.get_type_kind(id)
    {
        for binding in bindings.iter() {
            let variable = state
                .bindings
                .lookup(SourceTypeVariableKey::Forall(binding.id))
                .expect("invariant violated: signature binder is not bound");

            let kind = fold::fold_type(state, context, variable.kind, folder)?;
            state.checked.node_types.forall_bindings.insert(binding.id, kind);
            state.bindings.bind_forall(binding.id, variable.name, variable.depth, kind);
        }

        current = *inner;
    }

    Ok(())
}

fn check_type_equation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &mut TypeSccState,
    item_id: TypeItemId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let Some(item) = context.lowered.tree.get_type_item_kind(item_id) else {
        return Ok(());
    };

    match item {
        TypeItemKind::Data { signature, declaration, roles } => {
            let Some(DataDeclaration { variables }) = declaration else { return Ok(()) };
            check_data_equation(state, context, scc, item_id, *signature, variables, roles)?;
        }
        TypeItemKind::Newtype { signature, declaration, roles } => {
            let Some(NewtypeDeclaration { variables }) = declaration else { return Ok(()) };
            check_data_equation(state, context, scc, item_id, *signature, variables, roles)?;
        }
        TypeItemKind::Synonym { signature, declaration, .. } => {
            let Some(TypeSynonymDeclaration { variables, type_ }) = declaration else {
                return Ok(());
            };
            check_synonym_equation(state, context, scc, item_id, *signature, variables, *type_)?;
        }
        TypeItemKind::Class { signature, declaration } => {
            let Some(declaration) = declaration else { return Ok(()) };
            check_class_equation(state, context, scc, item_id, *signature, declaration)?;
        }
        TypeItemKind::Foreign { roles, .. } => {
            scc.foreign.push((item_id, Arc::clone(roles)));
        }
        TypeItemKind::Operator { resolution, .. } => {
            check_type_operator(state, context, item_id, *resolution)?;
        }
    }

    Ok(())
}

fn check_data_equation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &mut TypeSccState,
    item_id: TypeItemId,
    signature: Option<lowering::TypeId>,
    variables: &[TypeVariableBinding],
    declared_roles: &Arc<[lowering::Role]>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let (renaming, signature, parameters, annotations) = if let Some(signature_id) = signature
        && let Some(signature_kind) = state.checked.lookup_type_item_kind(item_id)
    {
        let signature = (signature_id, signature_kind);
        let (opened, parameters) = check_data_equation_check(state, context, signature, variables)?;
        let signature::OpenedSignature { renaming, signature } = opened;

        (renaming, Some(signature), parameters, Vec::new())
    } else {
        let annotations = variables.iter().map(|variable| variable.kind).collect_vec();
        let parameters = check_data_equation_infer(state, context, item_id, variables)?;

        (Rc::default(), None, parameters, annotations)
    };

    let constructors = state.with_source_type_renaming(&renaming, |state| {
        check_data_constructors(state, context, item_id)
    })?;
    let declared_roles = Arc::clone(declared_roles);

    let pending =
        PendingDataType { signature, parameters, annotations, constructors, declared_roles };
    scc.data.push((item_id, pending));

    Ok(())
}

fn check_data_equation_check<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    (signature_id, signature_kind): (lowering::TypeId, TypeId),
    bindings: &[TypeVariableBinding],
) -> QueryResult<(signature::OpenedSignature, Vec<ForallBinder>)>
where
    Q: ExternalQueries,
{
    let opened = signature::open_type_signature(state, context, signature_kind)?;
    let signature = signature::expect_type_signature(
        state,
        context,
        (signature_id, signature_kind),
        &opened.signature,
        bindings,
        signature::SignatureDeclaration::Data,
    )?;

    let arguments = signature.arguments().collect_vec();
    let parameters = state.with_source_type_renaming(&opened.renaming, |state| {
        check_type_variable_bindings(state, context, bindings, &arguments)
    })?;

    Ok((opened, parameters))
}

fn check_type_variable_bindings<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    bindings: &[TypeVariableBinding],
    signature: &[TypeId],
) -> QueryResult<Vec<ForallBinder>>
where
    Q: ExternalQueries,
{
    let mut binders = Vec::new();

    for (index, equation_binding) in bindings.iter().enumerate() {
        let signature_kind = signature.get(index).copied();

        let kind = resolve_type_variable_binding(state, context, signature_kind, equation_binding)?;

        let name = state.names.fresh();
        state.checked.node_types.forall_bindings.insert(equation_binding.id, kind);
        state.bindings.bind_forall(equation_binding.id, name, state.depth, kind);

        let text = if let Some(name) = &equation_binding.name {
            SmolStr::clone(name)
        } else {
            name.as_text()
        };

        let text = context.queries.intern_smol_str(text);
        state.checked.names.insert(name, text);
        let visible = equation_binding.visible;

        binders.push(ForallBinder { visible, name, kind });
    }

    Ok(binders)
}

fn resolve_type_variable_binding<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature: Option<TypeId>,
    binding: &TypeVariableBinding,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
{
    match (signature, binding.kind) {
        (Some(signature_kind), Some(binding_kind)) => {
            let (binding_kind, _) = types::infer_kind(state, context, binding_kind)?;
            let valid = unification::subkind(state, context, signature_kind, binding_kind)?;
            if valid { Ok(binding_kind) } else { Ok(context.unknown("invalid variable kind")) }
        }
        (Some(signature_kind), None) => {
            // Pure checking
            Ok(signature_kind)
        }
        (None, Some(binding_kind)) => {
            let (binding_kind, _) =
                types::check_kind(state, context, binding_kind, context.prim.t)?;
            Ok(binding_kind)
        }
        (None, None) => {
            // Pure inference
            Ok(state.fresh_unification(context.queries, context.prim.t))
        }
    }
}

fn check_data_equation_infer<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
    bindings: &[TypeVariableBinding],
) -> QueryResult<Vec<ForallBinder>>
where
    Q: ExternalQueries,
{
    let bindings = check_type_variable_bindings(state, context, bindings, &[])?;
    let kinds = bindings.iter().map(|binder| binder.kind);
    let inferred = context.intern_function_iter(kinds, context.prim.t);

    if let Some(expected) = state.checked.lookup_type_item_kind(item_id) {
        unification::subkind(state, context, inferred, expected)?;
    } else {
        state.checked.type_item_kinds.insert(item_id, inferred);
    }

    Ok(bindings)
}

fn check_data_constructors<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
) -> QueryResult<Vec<(TermItemId, Vec<PendingType>)>>
where
    Q: ExternalQueries,
{
    let mut constructors = Vec::new();

    for constructor_id in context.indexed.data_constructors(item_id) {
        let Some(TermItemKind::Constructor { arguments }) =
            context.lowered.tree.get_term_item_kind(constructor_id)
        else {
            continue;
        };

        let mut checked_arguments = Vec::new();
        for &source_id in arguments.iter() {
            state.with_error_crumb(ErrorCrumb::ConstructorArgument(source_id), |state| {
                let (type_id, _) = types::check_kind(state, context, source_id, context.prim.t)?;
                checked_arguments.push(PendingType { source_id, type_id });
                Ok(())
            })?;
        }
        constructors.push((constructor_id, checked_arguments));
    }

    Ok(constructors)
}

fn check_parameter_kinds<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
    kind_binders: &[ForallBinder],
    parameters: &[ForallBinder],
    parameter_kinds: &[TypeId],
    annotations: &[Option<lowering::TypeId>],
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let mut determining = Vec::new();
    for &kind in parameter_kinds {
        collect_determining_kinds(state, context, kind, &mut determining)?;
    }

    let unknown = context.unknown("unsolved");

    for (parameter, &kind, annotation) in izip!(parameters, parameter_kinds, annotations) {
        let Some(source_id) = *annotation else {
            continue;
        };

        if toolkit::contains_unknown(state, context, kind)?
            || toolkit::contains_free(state, context, kind)?
        {
            continue;
        }

        let quantified = toolkit::inspect_quantified(state, context, kind)?;

        let mut applied = context.intern_rigid(parameter.name, state.depth, kind);
        let mut undetermined = false;

        for ForallBinder { name, kind, .. } in quantified.binders {
            let argument = if contains_name(state, context, &determining, name)? {
                context.intern_rigid(name, state.depth, kind)
            } else {
                undetermined = true;
                unknown
            };
            applied = context.intern_kind_application(applied, argument);
        }

        if undetermined {
            let parameter = PendingType { source_id, type_id: applied };
            report_ambiguous(state, item_id, parameter, Some(item_id));
            continue;
        }

        let mut replaced = kind;
        for &ForallBinder { name, .. } in kind_binders {
            if !contains_name(state, context, &determining, name)? {
                replaced = SubstituteName::one(state, context, name, unknown, replaced)?;
            }
        }

        if replaced != kind {
            let parameter = PendingType { source_id, type_id: replaced };
            report_ambiguous(state, item_id, parameter, Some(item_id));
        }
    }

    Ok(())
}

fn collect_determining_kinds<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    kind: TypeId,
    determining: &mut Vec<TypeId>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let inspected = toolkit::inspect_quantified(state, context, kind)?;
    let parts = toolkit::function_parts(state, context, inspected.quantified)?;

    if let Some((argument, result)) = parts {
        collect_determining_kinds(state, context, argument, determining)?;
        collect_determining_kinds(state, context, result, determining)?;
    } else {
        determining.push(compiler::recursively_normalise(state, context, inspected.quantified)?);
    }

    Ok(())
}

fn contains_name<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    kinds: &[TypeId],
    name: Name,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    for &kind in kinds {
        if toolkit::contains_rigid(state, context, kind, name)? {
            return Ok(true);
        }
    }

    Ok(false)
}

fn finalised_signature<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    signature: Option<signature::DecomposedSignature>,
    kind: TypeId,
) -> QueryResult<signature::DecomposedSignature>
where
    Q: ExternalQueries,
{
    if let Some(signature) = signature {
        Ok(signature)
    } else {
        signature::decompose_signature(
            state,
            context,
            kind,
            signature::DecomposeSignatureMode::Full,
        )
    }
}

fn finalise_data_declarations<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &mut TypeSccState,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    for (item_id, PendingDataType { signature, parameters, annotations, constructors, .. }) in
        mem::take(&mut scc.data)
    {
        // constructor_kind should have already been generalised by the
        // finalise_binding_group function. The kind signature is used
        // as the source of truth for constructing kind applications.
        let Some(constructor_kind) = state.checked.type_item_kinds.get(&item_id).copied() else {
            continue;
        };

        let signature = finalised_signature(state, context, signature, constructor_kind)?;

        if !constructors.is_empty() && annotations.iter().any(Option::is_some) {
            let parameter_kinds = signature.arguments().collect_vec();
            let kind_binders = signature.abstractions.iter().filter_map(|abstraction| {
                let signature::DecomposedAbstraction::Type { binder } = *abstraction else {
                    return None;
                };
                Some(context.lookup_forall_binder(binder))
            });
            let kind_binders = kind_binders.collect_vec();

            check_parameter_kinds(
                state,
                context,
                item_id,
                &kind_binders,
                &parameters,
                &parameter_kinds,
                &annotations,
            )?;
        }

        let parameter_kinds = signature.arguments();
        let excess_parameters = parameters.len().saturating_sub(parameter_kinds.count());

        let excess_abstractions = iter::repeat_with(|| {
            let argument = context.unknown("invalid kind");
            signature::DecomposedAbstraction::Argument { argument }
        });
        let excess_abstractions = excess_abstractions.take(excess_parameters);
        let abstractions = signature.abstractions.into_iter().chain(excess_abstractions);

        // For the following code, let's trace through the declaration:
        //
        //   newtype Tagged :: forall k. k -> Type -> Type
        //
        let mut applied_type = context.queries.intern_type(Type::Constructor(context.id, item_id));

        let mut parameters = parameters.into_iter();
        let mut type_parameters = Vec::with_capacity(parameters.len());
        let mut constructor_binders = Vec::with_capacity(parameters.len());

        for abstraction in abstractions {
            match abstraction {
                // Tagged @k
                signature::DecomposedAbstraction::Type { binder } => {
                    let binder = context.lookup_forall_binder(binder);
                    let binder = ForallBinder { visible: false, ..binder };
                    let rigid = context.intern_rigid(binder.name, state.depth, binder.kind);
                    applied_type = context.intern_kind_application(applied_type, rigid);
                    constructor_binders.push(context.intern_forall_binder(binder));
                }

                // Tagged @k t a
                signature::DecomposedAbstraction::Argument { argument } => {
                    let Some(parameter) = parameters.next() else {
                        continue;
                    };

                    // parameter_kinds is the post-generalisation kind for each parameter;
                    // we want to replace pre-generalisation kinds carried by parameters
                    // before constructing the signature for the constructor.
                    let binder = ForallBinder { kind: argument, ..parameter };
                    let rigid = context.intern_rigid(binder.name, state.depth, binder.kind);
                    applied_type = context.intern_application(applied_type, rigid);

                    let binder = context.intern_forall_binder(binder);
                    type_parameters.push(binder);
                    constructor_binders.push(binder);
                }

                signature::DecomposedAbstraction::Constraint { .. } => {}
            }
        }

        let type_parameters = Arc::<[_]>::from(type_parameters);
        let mut semantic_constructors = Vec::new();

        for (constructor_id, checked_arguments) in constructors {
            let mut arguments = Vec::with_capacity(checked_arguments.len());
            for argument in checked_arguments {
                let argument = ReplaceUnsolved::on(state, context, scc, item_id, argument)?;
                arguments.push(argument);
            }

            // a -> Tagged @k t a
            let mut result = applied_type;
            for &argument in arguments.iter().rev() {
                result = context.intern_function(argument, result);
            }

            // forall (k :: Type) (t :: k) (a :: Type). a -> Tagged @k t a
            for &binder in constructor_binders.iter().rev() {
                result = context.intern_forall(binder, result);
            }

            state.checked.term_item_types.insert(constructor_id, result);

            let constructor = tree::DataConstructor { arguments: Arc::from(arguments) };
            let declaration = tree::TermDeclaration {
                type_id: result,
                kind: tree::TermDeclarationKind::Constructor(constructor),
            };

            let declaration = state.checked.tree.insert_term(constructor_id, declaration);
            semantic_constructors.push(declaration);
        }

        let checked_declaration =
            CheckedDataDeclaration { type_parameters: Arc::clone(&type_parameters) };
        state.checked.data_declarations.insert(item_id, checked_declaration);

        let data = tree::DataDeclaration {
            parameters: type_parameters,
            constructors: Arc::from(semantic_constructors),
        };

        let declaration = match &context.indexed.items[item_id].kind {
            IndexedTypeItemKind::Data { .. } => tree::TypeDeclarationKind::Data(data),
            IndexedTypeItemKind::Newtype { .. } => tree::TypeDeclarationKind::Newtype(data),
            _ => unreachable!("invariant violated: pending data type is not data or newtype"),
        };

        let roles = state.checked.lookup_roles(item_id).unwrap_or_default();
        let declaration = tree::TypeDeclaration { kind: constructor_kind, roles, declaration };
        state.checked.tree.insert_type_declaration(item_id, declaration);
    }

    Ok(())
}

fn finalise_roles<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &mut TypeSccState,
    is_recursive: bool,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    for (item_id, declared_roles) in mem::take(&mut scc.foreign) {
        let Some(kind) = state.checked.lookup_type_item_kind(item_id) else {
            continue;
        };

        let mode = signature::DecomposeSignatureMode::Full;
        let signature = signature::decompose_signature(state, context, kind, mode)?;

        let parameter_count = signature.arguments().count();
        let foreign_roles = roles::declared_roles(parameter_count, &declared_roles, Role::Nominal);

        let kind_roles = roles::declared_kind_roles(state, context, &signature, &foreign_roles)?;
        insert_kind_roles(state, item_id, kind_roles);

        state.checked.roles.insert(item_id, foreign_roles);
    }

    let mut kind_variables = Vec::with_capacity(scc.data.len());

    for (item_id, pending) in &scc.data {
        let PendingDataType { signature, parameters, declared_roles, .. } = pending;
        let initial_roles = roles::declared_roles(parameters.len(), declared_roles, Role::Phantom);
        let mut variables = Vec::new();

        if let Some(kind) = state.checked.lookup_type_item_kind(*item_id) {
            let signature = finalised_signature(state, context, signature.clone(), kind)?;

            variables = roles::kind_variables(context, &signature);

            let kind_roles =
                roles::declared_kind_roles(state, context, &signature, &initial_roles)?;

            insert_kind_roles(state, *item_id, kind_roles);
        }

        state.checked.roles.insert(*item_id, initial_roles);
        kind_variables.push(variables);
    }

    if is_recursive {
        for (item_id, pending) in &scc.synonym {
            insert_provisional_synonym(state, context, *item_id, pending)?;
        }

        while infer_group_roles(state, context, &scc.data, &kind_variables)? {}

        for (item_id, _) in &scc.synonym {
            state.checked.synonyms.remove(item_id);
        }
    } else {
        infer_group_roles(state, context, &scc.data, &kind_variables)?;
    }

    for (item_id, PendingDataType { declared_roles, .. }) in &scc.data {
        let inferred_roles = state.checked.lookup_roles(*item_id).unwrap_or_default();
        roles::check_declared_roles(state, *item_id, &inferred_roles, declared_roles);
    }

    Ok(())
}

fn insert_kind_roles(state: &mut CheckState, item_id: TypeItemId, kind_roles: Vec<Role>) {
    if !kind_roles.is_empty() {
        state.checked.kind_roles.insert(item_id, Arc::from(kind_roles));
    }
}

fn infer_group_roles<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    data: &[(TypeItemId, PendingDataType)],
    kind_variables: &[Vec<Name>],
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    let mut changed = false;

    for ((item_id, pending), kind_variables) in iter::zip(data, kind_variables) {
        let PendingDataType { parameters, constructors, .. } = pending;

        let current_kind_roles = state.checked.lookup_kind_roles(*item_id).unwrap_or_default();
        let current_roles = state.checked.lookup_roles(*item_id).unwrap_or_default();

        let current = roles::DataRoles {
            kind_roles: current_kind_roles.to_vec(),
            roles: current_roles.to_vec(),
        };

        let roles::DataRoles { kind_roles, roles } = roles::infer_data_roles(
            state,
            context,
            kind_variables,
            parameters,
            constructors,
            current,
        )?;

        if *kind_roles != *current_kind_roles {
            insert_kind_roles(state, *item_id, kind_roles);
            changed = true;
        }

        if *roles != *current_roles {
            state.checked.roles.insert(*item_id, Arc::from(roles));
            changed = true;
        }
    }

    Ok(changed)
}

fn leading_kind_binders<Q>(
    context: &CheckContext<Q>,
    signature: &signature::DecomposedSignature,
) -> Arc<[ForallBinder]>
where
    Q: ExternalQueries,
{
    let binders = signature.abstractions.iter().map_while(|abstraction| {
        let signature::DecomposedAbstraction::Type { binder } = abstraction else {
            return None;
        };

        Some(context.lookup_forall_binder(*binder))
    });

    binders.collect()
}

fn insert_provisional_synonym<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
    PendingSynonymType { signature, parameters, synonym }: &PendingSynonymType,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let Some(kind) = state.checked.lookup_type_item_kind(item_id) else {
        return Ok(());
    };

    let Some(PendingType { type_id, .. }) = synonym else {
        return Ok(());
    };

    let signature = finalised_signature(state, context, signature.clone(), kind)?;
    let kind_binders = leading_kind_binders(context, &signature);

    let parameters = Vec::clone(parameters);
    let expansion = zonk::zonk(state, context, *type_id)?;

    let behaviour = crate::source::synonym::classify(
        state,
        context,
        item_id,
        &kind_binders,
        &parameters,
        expansion,
    )?;

    let synonym = CheckedSynonym { kind, kind_binders, parameters, expansion, behaviour };
    state.checked.synonyms.insert(item_id, synonym);

    Ok(())
}

fn check_synonym_equation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &mut TypeSccState,
    item_id: TypeItemId,
    signature: Option<lowering::TypeId>,
    bindings: &[TypeVariableBinding],
    synonym: Option<lowering::TypeId>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let (renaming, signature, parameters, result) = if let Some(signature_id) = signature
        && let Some(signature_kind) = state.checked.lookup_type_item_kind(item_id)
    {
        let signature = (signature_id, signature_kind);
        let (opened, parameters, result) =
            check_synonym_equation_check(state, context, bindings, signature)?;
        let signature::OpenedSignature { renaming, signature } = opened;

        (renaming, Some(signature), parameters, result)
    } else {
        let (parameters, result) = check_synonym_equation_infer(state, context, item_id, bindings)?;

        (Rc::default(), None, parameters, result)
    };

    let synonym = if let Some(source_id) = synonym {
        let allow_bundle = mem::replace(&mut state.allow_bundle_synonym, true);
        let checked = state.with_source_type_renaming(&renaming, |state| {
            types::check_kind(state, context, source_id, result)
        });
        state.allow_bundle_synonym = allow_bundle;
        let (type_id, _) = checked?;
        Some(PendingType { source_id, type_id })
    } else {
        None
    };

    scc.synonym.push((item_id, PendingSynonymType { signature, parameters, synonym }));

    Ok(())
}

fn check_synonym_equation_check<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    bindings: &[TypeVariableBinding],
    (signature_id, signature_kind): (lowering::TypeId, TypeId),
) -> QueryResult<(signature::OpenedSignature, Vec<ForallBinder>, TypeId)>
where
    Q: ExternalQueries,
{
    let opened = signature::open_type_signature(state, context, signature_kind)?;
    let signature = signature::expect_type_signature(
        state,
        context,
        (signature_id, signature_kind),
        &opened.signature,
        bindings,
        signature::SignatureDeclaration::Synonym,
    )?;

    let arguments = signature.arguments().collect_vec();
    let parameters = state.with_source_type_renaming(&opened.renaming, |state| {
        check_type_variable_bindings(state, context, bindings, &arguments)
    })?;

    Ok((opened, parameters, signature.result))
}

fn check_synonym_equation_infer<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
    bindings: &[TypeVariableBinding],
) -> QueryResult<(Vec<ForallBinder>, TypeId)>
where
    Q: ExternalQueries,
{
    let bindings = check_type_variable_bindings(state, context, bindings, &[])?;
    let kinds = bindings.iter().map(|binder| binder.kind);
    let result = state.fresh_unification(context.queries, context.prim.t);
    let inferred = context.intern_function_iter(kinds, result);

    if let Some(expected) = state.checked.lookup_type_item_kind(item_id) {
        unification::subkind(state, context, inferred, expected)?;
    } else {
        state.checked.type_item_kinds.insert(item_id, inferred);
    }

    Ok((bindings, result))
}

fn finalise_synonym_replacements<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &mut TypeSccState,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    for (item_id, PendingSynonymType { signature, parameters, synonym }) in
        mem::take(&mut scc.synonym)
    {
        let Some(kind) = state.checked.lookup_type_item_kind(item_id) else {
            continue;
        };

        let signature = finalised_signature(state, context, signature, kind)?;
        let kind_binders = leading_kind_binders(context, &signature);
        let parameter_kinds = signature.arguments().collect_vec();

        let parameters = parameters.into_iter().enumerate().map(|(index, parameter)| {
            let kind = parameter_kinds.get(index).copied();
            let kind = kind.unwrap_or_else(|| context.unknown("invalid kind"));
            ForallBinder { kind, ..parameter }
        });
        let parameters = parameters.collect_vec();

        let expansion = if let Some(synonym) = synonym {
            ReplaceUnsolved::on(state, context, scc, item_id, synonym)?
        } else {
            context.unknown("invalid synonym type")
        };

        let behaviour = crate::source::synonym::classify(
            state,
            context,
            item_id,
            &kind_binders,
            &parameters,
            expansion,
        )?;

        let synonym = CheckedSynonym { kind, kind_binders, parameters, expansion, behaviour };
        state.checked.synonyms.insert(item_id, synonym);
    }
    Ok(())
}

fn check_class_equation<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &mut TypeSccState,
    item_id: TypeItemId,
    signature: Option<lowering::TypeId>,
    declaration: &ClassDeclaration,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let ClassDeclaration { constraints, variables, functional_dependencies } = declaration;

    let (renaming, signature, parameters) = if let Some(signature_id) = signature
        && let Some(signature_kind) = state.checked.lookup_type_item_kind(item_id)
    {
        let signature = (signature_id, signature_kind);
        let (opened, parameters) =
            check_class_equation_check(state, context, variables, signature)?;
        let signature::OpenedSignature { renaming, signature } = opened;

        (renaming, Some(signature), parameters)
    } else {
        let parameters = check_class_equation_infer(state, context, item_id, variables)?;

        (Rc::default(), None, parameters)
    };

    let (superclasses, members) = state.with_source_type_renaming(&renaming, |state| {
        let superclasses = check_superclasses(state, context, item_id, constraints)?;
        let members = check_class_members(state, context, item_id)?;

        Ok((superclasses, members))
    })?;

    let functional_dependencies =
        functional_dependencies.iter().map(fd::Fd::from_lowering).collect();

    scc.class.push((
        item_id,
        PendingClassType { signature, parameters, superclasses, functional_dependencies, members },
    ));

    Ok(())
}

fn check_superclasses<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
    constraints: &[lowering::TypeId],
) -> QueryResult<Vec<CheckedSuperclass>>
where
    Q: ExternalQueries,
{
    let mut superclasses = Vec::new();
    for &source_id in constraints.iter() {
        let (constraint, _) =
            types::check_kind(state, context, source_id, context.prim.constraint)?;
        let constraint = bundles::deduplicate(state, context, constraint)?;

        if is_recursive_superclass(state, context, item_id, constraint)? {
            continue;
        }

        superclasses.push(CheckedSuperclass { source_id, constraint });
    }

    Ok(superclasses)
}

fn is_recursive_superclass<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    class_id: TypeItemId,
    superclass: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
    struct MentionsClass<'g> {
        group: &'g [TypeItemId],
        mentioned: bool,
    }

    impl TypeWalker for MentionsClass<'_> {
        fn visit<Q>(
            &mut self,
            _state: &mut CheckState,
            context: &CheckContext<Q>,
            _id: TypeId,
            t: &Type,
        ) -> QueryResult<WalkAction>
        where
            Q: ExternalQueries,
        {
            if let Type::Constructor(file_id, type_id) = t
                && *file_id == context.id
                && self.group.contains(type_id)
            {
                self.mentioned = true;
                Ok(WalkAction::Break)
            } else {
                Ok(WalkAction::Continue)
            }
        }
    }

    let group = context.grouped.cycle_errors.iter().find_map(|error| match error {
        LoweringError::RecursiveSuperclasses(RecursiveGroup { group })
            if group.contains(&class_id) =>
        {
            Some(group)
        }
        _ => None,
    });

    let Some(group) = group else {
        return Ok(false);
    };

    let mut walker = MentionsClass { group, mentioned: false };
    walk_type(state, context, superclass, &mut walker)?;

    Ok(walker.mentioned)
}

fn check_class_equation_check<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    bindings: &[TypeVariableBinding],
    (signature_id, signature_kind): (lowering::TypeId, TypeId),
) -> QueryResult<(signature::OpenedSignature, Vec<ForallBinder>)>
where
    Q: ExternalQueries,
{
    let opened = signature::open_type_signature(state, context, signature_kind)?;
    let signature = signature::expect_type_signature(
        state,
        context,
        (signature_id, signature_kind),
        &opened.signature,
        bindings,
        signature::SignatureDeclaration::Class,
    )?;

    let arguments = signature.arguments().collect_vec();
    let parameters = state.with_source_type_renaming(&opened.renaming, |state| {
        check_type_variable_bindings(state, context, bindings, &arguments)
    })?;

    Ok((opened, parameters))
}

fn check_class_equation_infer<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
    bindings: &[TypeVariableBinding],
) -> QueryResult<Vec<ForallBinder>>
where
    Q: ExternalQueries,
{
    let bindings = check_type_variable_bindings(state, context, bindings, &[])?;
    let kinds = bindings.iter().map(|binder| binder.kind);
    let inferred = context.intern_function_iter(kinds, context.prim.constraint);

    if let Some(expected) = state.checked.lookup_type_item_kind(item_id) {
        unification::subkind(state, context, inferred, expected)?;
    } else {
        state.checked.type_item_kinds.insert(item_id, inferred);
    }

    Ok(bindings)
}

fn check_class_members<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
) -> QueryResult<Vec<(TermItemId, PendingType)>>
where
    Q: ExternalQueries,
{
    let mut members = Vec::new();

    for member_id in context.indexed.class_members(item_id) {
        let Some(TermItemKind::ClassMember { signature }) =
            context.lowered.tree.get_term_item_kind(member_id)
        else {
            continue;
        };

        let Some(source_id) = *signature else { continue };

        let (type_id, _) = types::check_kind(state, context, source_id, context.prim.t)?;
        members.push((member_id, PendingType { source_id, type_id }));
    }

    Ok(members)
}

fn default_unused_kinds<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    constraint: TypeId,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let (_, arguments) = toolkit::extract_all_applications(state, context, constraint)?;
    let mut in_kinds = Vec::new();
    let mut in_types = Vec::new();

    for argument in arguments {
        match argument {
            ApplicationArgument::Kind(kind) => {
                in_kinds.extend(generalise::unsolved_unifications(state, context, kind)?);
            }
            ApplicationArgument::Type(type_id) => {
                in_types.extend(generalise::unsolved_unifications(state, context, type_id)?);
            }
        }
    }

    for unification_id in in_kinds {
        if !in_types.contains(&unification_id) {
            state.unifications.solve(unification_id, context.prim.t);
        }
    }

    Ok(())
}

fn finalise_classes<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    scc: &mut TypeSccState,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    for (item_id, pending) in mem::take(&mut scc.class) {
        let PendingClassType {
            signature,
            parameters,
            superclasses,
            functional_dependencies,
            members,
        } = pending;

        let Some(class_kind) = state.checked.type_item_kinds.get(&item_id).copied() else {
            continue;
        };

        let signature = finalised_signature(state, context, signature, class_kind)?;
        let class_parameters = signature.arguments().collect_vec();
        let abstractions = signature.abstractions;
        let class_binders = abstractions.into_iter().filter_map(|abstraction| {
            let signature::DecomposedAbstraction::Type { binder } = abstraction else {
                return None;
            };
            Some(context.lookup_forall_binder(binder))
        });
        let class_binders = class_binders.collect::<Vec<_>>();

        let get_parameter_kind = |index: usize| {
            if let Some(kind) = class_parameters.get(index) {
                *kind
            } else {
                context.unknown("invalid kind")
            }
        };

        let kind_binders = class_binders
            .iter()
            .copied()
            .map(|binder| context.intern_forall_binder(binder))
            .collect::<Arc<[_]>>();

        let type_parameters = parameters
            .iter()
            .copied()
            .enumerate()
            .map(|(index, parameter)| {
                let kind = get_parameter_kind(index);
                let binder = ForallBinder { kind, ..parameter };
                context.intern_forall_binder(binder)
            })
            .collect::<Arc<[_]>>();

        let mut class_head = context.queries.intern_type(Type::Constructor(context.id, item_id));

        for binder in &class_binders {
            let rigid = context.intern_rigid(binder.name, state.depth, binder.kind);
            class_head = context.intern_kind_application(class_head, rigid);
        }

        for (index, parameter) in parameters.iter().enumerate() {
            let kind = get_parameter_kind(index);
            let rigid = context.intern_rigid(parameter.name, state.depth, kind);
            class_head = context.intern_application(class_head, rigid);
        }

        let mut canonical = class_head;
        for type_parameter in type_parameters.iter().rev() {
            canonical = context.intern_forall(*type_parameter, canonical);
        }
        for kind_binder in kind_binders.iter().rev() {
            canonical = context.intern_forall(*kind_binder, canonical);
        }

        let superclasses = superclasses
            .into_iter()
            .map(|CheckedSuperclass { source_id, constraint }| {
                default_unused_kinds(state, context, constraint)?;
                let superclass = PendingType { source_id, type_id: constraint };
                let constraint = ReplaceUnsolved::on(state, context, scc, item_id, superclass)?;
                Ok(CheckedSuperclass { source_id, constraint })
            })
            .collect::<QueryResult<Vec<_>>>()?;

        let semantic_superclasses = superclasses.iter().map(|superclass| tree::ClassSuperclass {
            id: SuperclassId {
                file_id: context.id,
                type_id: item_id,
                source_id: superclass.source_id,
            },
            constraint: superclass.constraint,
        });
        let semantic_superclasses = semantic_superclasses.collect::<Arc<[_]>>();

        let mut checked_members = Vec::with_capacity(members.len());
        let mut semantic_members = Vec::with_capacity(members.len());
        for (member_id, member_type) in members {
            let field_type = ReplaceUnsolved::on(state, context, scc, item_id, member_type)?;
            let mut selector_type = context.intern_constrained(class_head, field_type);

            for type_parameter in type_parameters.iter().rev() {
                selector_type = context.intern_forall(*type_parameter, selector_type);
            }

            for kind_binder in kind_binders.iter().rev() {
                selector_type = context.intern_forall(*kind_binder, selector_type);
            }

            state.checked.term_item_types.insert(member_id, selector_type);
            checked_members.push(CheckedClassMember { item_id: member_id, field_type });
            semantic_members.push(tree::ClassMember { source: member_id, field_type });
        }

        state.checked.classes.insert(
            item_id,
            CheckedClass {
                kind_binders: Arc::clone(&kind_binders),
                type_parameters: Arc::clone(&type_parameters),
                canonical,
                superclasses,
                functional_dependencies,
                members: checked_members,
            },
        );

        let class = tree::ClassDeclaration {
            kind_binders,
            type_parameters,
            superclasses: semantic_superclasses,
            members: Arc::from(semantic_members),
        };
        let declaration = tree::TypeDeclaration {
            kind: class_kind,
            roles: Arc::default(),
            declaration: tree::TypeDeclarationKind::Class(class),
        };
        state.checked.tree.insert_type_declaration(item_id, declaration);
    }

    Ok(())
}

fn check_type_operator<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    item_id: TypeItemId,
    resolution: Option<(FileId, TypeItemId)>,
) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let Some((file_id, type_id)) = resolution else { return Ok(()) };
    let operator_kind = toolkit::lookup_file_type_operator(state, context, file_id, type_id)?;
    state.checked.type_item_kinds.insert(item_id, operator_kind);

    Ok(())
}
