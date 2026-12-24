//! Implements type folding for the core representation.

use building_types::QueryResult;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::{
    ForallBinder, Name, RowField, RowTypeId, ServiceSetId, Type, TypeFlags, TypeId, normalise,
};
use crate::state::CheckState;

pub enum FoldAction {
    Replace(TypeId),
    ReplaceThen(TypeId),
    Continue,
}

pub trait TypeFold {
    fn transform<Q: ExternalQueries>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        id: TypeId,
        t: &Type,
    ) -> QueryResult<FoldAction>;

    #[inline]
    fn fold_forall<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        binder: &mut ForallBinder,
        body: TypeId,
    ) -> QueryResult<TypeId>
    where
        Self: Sized,
        Q: ExternalQueries,
    {
        self.fold_forall_body(state, context, binder.name, body)
    }

    fn fold_forall_body<Q>(
        &mut self,
        state: &mut CheckState,
        context: &CheckContext<Q>,
        _name: Name,
        body: TypeId,
    ) -> QueryResult<TypeId>
    where
        Self: Sized,
        Q: ExternalQueries,
    {
        fold_type(state, context, body, self)
    }

    /// Whether the folder may change a type with the given flags.
    fn may_change(&self, _flags: TypeFlags) -> bool {
        true
    }

    fn complete<Q: ExternalQueries>(
        &mut self,
        _state: &mut CheckState,
        _context: &CheckContext<Q>,
        _id: TypeId,
        result: TypeId,
    ) -> QueryResult<TypeId> {
        Ok(result)
    }
}

#[inline(always)]
pub fn fold_type<Q, F>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    folder: &mut F,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
    F: TypeFold,
{
    let flags = context.lookup_type_flags(id);
    if !folder.may_change(flags) {
        return Ok(id);
    }

    let id = if flags.may_normalise() { normalise::normalise_head(state, context, id) } else { id };
    fold_type_core(state, context, id, folder)
}

#[inline(never)]
fn fold_type_core<Q, F>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    mut id: TypeId,
    folder: &mut F,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
    F: TypeFold,
{
    let mut path = normalise::ReductionPath::new(id);
    let mut t = context.lookup_type(id);
    let mut action = folder.transform(state, context, id, t)?;
    while let FoldAction::ReplaceThen(next) = action {
        let next = normalise::normalise(state, context, next);
        if next == id {
            break;
        }
        path.advance(next);
        id = next;
        t = context.lookup_type(id);
        action = folder.transform(state, context, id, t)?;
    }
    if let FoldAction::Replace(replacement) = action {
        return Ok(replacement);
    }

    macro_rules! fold_pair {
        ($first:ident, $second:ident, $intern:ident) => {{
            let folded_first = fold_type(state, context, $first, folder)?;
            let folded_second = fold_type(state, context, $second, folder)?;
            if folded_first == $first && folded_second == $second {
                id
            } else {
                context.$intern(folded_first, folded_second)
            }
        }};
    }

    let result = match *t {
        Type::Application(function, argument) => {
            fold_pair!(function, argument, intern_application)
        }
        Type::KindApplication(function, argument) => {
            fold_pair!(function, argument, intern_kind_application)
        }
        Type::Forall(binder_id, inner) => {
            let original_binder = context.lookup_forall_binder(binder_id);
            let mut binder = original_binder;
            binder.kind = fold_type(state, context, binder.kind, folder)?;
            let folded_inner = folder.fold_forall(state, context, &mut binder, inner)?;
            if binder == original_binder && folded_inner == inner {
                id
            } else {
                let binder_id = context.intern_forall_binder(binder);
                context.intern_forall(binder_id, folded_inner)
            }
        }
        Type::Constrained(constraint, inner) => {
            fold_pair!(constraint, inner, intern_constrained)
        }
        Type::ConstraintOrigin(constraint, origin) => {
            fold_pair!(constraint, origin, intern_constraint_origin)
        }
        Type::Function(argument, result) => fold_pair!(argument, result, intern_function),
        Type::Kinded(inner, kind) => fold_pair!(inner, kind, intern_kinded),
        Type::Constructor(_, _) | Type::Synonym(_, _) => id,
        Type::Integer(_) | Type::String(_, _) => id,
        Type::Row(row_id) => fold_row(state, context, id, row_id, folder)?,
        Type::Services(set_id) => fold_services(state, context, id, set_id, folder)?,
        Type::Rigid(name, depth, kind) => {
            let folded_kind = fold_type(state, context, kind, folder)?;
            if folded_kind == kind { id } else { context.intern_rigid(name, depth, folded_kind) }
        }
        Type::Unification(_) | Type::Free(_) | Type::Unknown(_) => id,
    };

    folder.complete(state, context, id, result)
}

#[inline(never)]
fn fold_services<Q, F>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    set_id: ServiceSetId,
    folder: &mut F,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
    F: TypeFold,
{
    let set = context.lookup_service_set(set_id);
    let mut members = set.members.to_vec();
    let mut tail = set.tail;
    let mut path = normalise::ReductionPath::new(id);
    while let Some(current) = tail {
        let current = normalise::normalise(state, context, current);
        let Type::Services(inner) = *context.lookup_type(current) else { break };
        path.advance(current);
        let inner = context.lookup_service_set(inner);
        members.extend_from_slice(&inner.members);
        tail = inner.tail;
    }
    for member in &mut members {
        member.service = fold_type(state, context, member.service, folder)?;
    }
    let tail = tail.map(|tail| fold_type(state, context, tail, folder)).transpose()?;
    if members.as_slice() == set.members.as_ref() && tail == set.tail {
        Ok(id)
    } else {
        Ok(context.intern_services(members, tail))
    }
}

#[inline(never)]
fn fold_row<Q, F>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    row_id: RowTypeId,
    folder: &mut F,
) -> QueryResult<TypeId>
where
    Q: ExternalQueries,
    F: TypeFold,
{
    let original_row = context.lookup_row_type(row_id);
    let (mut fields, tail) = flatten_row(state, context, id, row_id)?;
    for field in fields.iter_mut() {
        field.id = fold_type(state, context, field.id, folder)?;
    }
    let tail = tail.map(|tail| fold_type(state, context, tail, folder)).transpose()?;
    if fields.as_slice() == original_row.fields.as_ref() && tail == original_row.tail {
        Ok(id)
    } else {
        Ok(context.intern_row(fields, tail))
    }
}

/// Flatten a row type into a single row.
///
/// In most cases, row fields are stored contiguously in the [`RowType`] struct.
/// However, the constraint solver or other parts of the compiler may produce
/// the following transient structure:
///
/// ```purescript
/// ?t9 = ( t9 :: Type | ?t8 )
/// ?t8 = ( t8 :: Type | ?t8 )
/// ?t7 = ( t7 :: Type | ?t6 )
/// ```
///
/// This is effectively a linked list of row fields, and in exceptional cases,
/// recursive traversal of this structure is ineffective and leads to stack overflow.
///
/// This function flattens a given [`RowType`] by traversing the [`RowType::tail`]
/// and collecting fields, building the ideal canonical representation for a row type.
fn flatten_row<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    id: TypeId,
    row_id: RowTypeId,
) -> QueryResult<(Vec<RowField>, Option<TypeId>)>
where
    Q: ExternalQueries,
{
    let mut row = context.lookup_row_type(row_id);
    let mut fields = row.fields.to_vec();
    let mut path = normalise::ReductionPath::new(id);

    while let Some(tail) = row.tail {
        let tail = normalise::normalise(state, context, tail);
        let Type::Row(row_id) = *context.lookup_type(tail) else {
            break;
        };

        path.advance(tail);
        row = context.lookup_row_type(row_id);
        fields.extend(row.fields.iter().cloned());
    }

    Ok((fields, row.tail))
}
