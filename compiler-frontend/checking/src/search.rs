use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use indexing::IndexedInterface;
use itertools::Itertools;
use parsing::ParsedModule;

use crate::context::CheckContext;
use crate::core::constraint::matching;
use crate::core::{toolkit, unification, zonk};
use crate::state::{CheckState, Names};
use crate::{CheckedNodeTypes, ExternalQueries, Type, TypeId, source};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    Exact,
    Compatible,
    Near,
}

impl Rank {
    pub fn as_str(self) -> &'static str {
        match self {
            Rank::Exact => "exact",
            Rank::Compatible => "compatible",
            Rank::Near => "near",
        }
    }
}

pub struct Search<'q, Q: ExternalQueries> {
    context: CheckContext<'q, Q>,
    names: Names,
}

impl<'q, Q> Search<'q, Q>
where
    Q: ExternalQueries + resolving::ExternalQueries + sugar::ExternalQueries,
{
    pub fn new(queries: &'q Q, source: &str, parsed: &ParsedModule) -> QueryResult<Search<'q, Q>> {
        let id = FileId::new(u32::MAX);
        let prim = queries.resolved(queries.prim_id())?;
        let stabilized = stabilizing::stabilize_module(&parsed.syntax_node());
        let module = parsed.cst();
        let indexed = indexing::index_module(source, &module, &stabilized);
        let resolved = resolving::resolve_indexed(queries, id, &indexed)?;
        let lowered =
            lowering::lower_module(id, source, &module, &prim, &stabilized, &indexed, &resolved);
        let context = CheckContext {
            queries,
            core: queries.checked_core()?,
            id,
            grouped: Arc::new(lowering::group_module(&indexed, &lowered)),
            bracketed: Arc::new(sugar::bracketed(queries, &lowered)?),
            sectioned: Arc::new(sugar::sectioned(&lowered)),
            stabilized: Arc::new(stabilized),
            interface: Arc::new(IndexedInterface::new(&indexed)),
            indexed: Arc::new(indexed),
            resolved: Arc::new(resolved),
            lowered: Arc::new(lowered),
            instance_positions: Default::default(),
            dependency_instance_candidates: Default::default(),
            indexed_dependencies: Default::default(),
            checked_dependencies: Default::default(),
            checked_synonyms: Default::default(),
        };
        Ok(Search { context, names: Names::new(id) })
    }

    pub fn signature(&mut self) -> QueryResult<Option<TypeId>> {
        let context = &self.context;
        if !context.indexed.errors.is_empty()
            || !context.resolved.errors.is_empty()
            || !context.lowered.errors.is_empty()
            || context.bracketed.errors().next().is_some()
        {
            return Ok(None);
        }
        let mut state = CheckState::new(context.id);
        state.checked.node_types =
            CheckedNodeTypes::new(&context.stabilized, &context.lowered.tree);
        source::check_term_items(&mut state, context)?;
        let Ok(&signature) = state.checked.term_item_types.values().exactly_one() else {
            return Ok(None);
        };
        let signature = zonk::zonk(&mut state, context, signature)?;
        if state.checked.errors.iter().any(|error| error.severity().is_error())
            || context.lookup_type_flags(signature).has_unification()
            || toolkit::contains_unknown(&mut state, context, signature)?
        {
            return Ok(None);
        }
        self.names = state.names;
        Ok(Some(signature))
    }

    pub fn rank(
        &self,
        expected: TypeId,
        candidate: TypeId,
        include_near: bool,
    ) -> QueryResult<Option<Rank>> {
        let context = &self.context;
        let mut state = self.state();
        for signature in [expected, candidate] {
            if context.lookup_type_flags(signature).has_unification()
                || toolkit::contains_unknown(&mut state, context, signature)?
            {
                return Ok(None);
            }
        }
        if unification::unify(&mut state, context, candidate, expected)?
            && state.checked.errors.is_empty()
        {
            return Ok(Some(Rank::Exact));
        }
        let mut state = self.state();
        let rigid = toolkit::skolemise_forall(&mut state, context, expected)?;
        let wanted = toolkit::collect_givens(&mut state, context, rigid)?;
        if unification::subtype_quiet(&mut state, context, candidate, wanted)? {
            return Ok((state.solve_constraints(context)?.is_empty()
                && state.checked.errors.is_empty())
            .then_some(Rank::Compatible));
        }
        if include_near && self.near(expected, candidate)? {
            return Ok(Some(Rank::Near));
        }
        Ok(None)
    }

    fn near(&self, expected: TypeId, candidate: TypeId) -> QueryResult<bool> {
        let context = &self.context;
        let mut state = self.state();
        let expected = toolkit::skolemise_forall(&mut state, context, expected)?;
        let expected = toolkit::collect_givens(&mut state, context, expected)?;
        let candidate = toolkit::instantiate_unifications(&mut state, context, candidate)?;
        let candidate = toolkit::collect_wanteds(&mut state, context, candidate)?;
        let candidate = toolkit::inspect_function(&mut state, context, candidate)?;
        let expected = toolkit::inspect_function(&mut state, context, expected)?;
        if candidate.arguments.len() != expected.arguments.len() + 1 {
            return Ok(false);
        }
        for (&actual, &wanted) in candidate.arguments[1..].iter().zip(&expected.arguments) {
            if !unification::unify(&mut state, context, actual, wanted)? {
                return Ok(false);
            }
        }
        let unwrapped = if let Type::Application(_, inner) = *context.lookup_type(expected.result) {
            matching::types_equal(&mut state, context, candidate.result, inner)?.is_match()
        } else {
            false
        };
        if !unwrapped
            && !unification::unify(&mut state, context, candidate.result, expected.result)?
        {
            return Ok(false);
        }
        Ok(state.solve_constraints(context)?.is_empty() && state.checked.errors.is_empty())
    }

    fn state(&self) -> CheckState {
        let mut state = CheckState::new(self.context.id);
        state.names = self.names.clone();
        state
    }
}
