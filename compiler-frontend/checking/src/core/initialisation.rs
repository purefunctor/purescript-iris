use std::mem;
use std::ops::ControlFlow;
use std::rc::Rc;

use files::FileId;
use indexing::{DeriveItemId, InstanceItemId, InstanceSourceItemId, TermItemId};
use itertools::Itertools;
use lowering::{LetBindingNameGroupId, LoweredTree, Scc, TermItemKind, TermVariableResolution};
use petgraph::algo::tarjan_scc;
use petgraph::prelude::DiGraphMap;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::core::constraint::instances::InstanceCandidateOrigin;
use crate::error::{ErrorCrumb, ErrorKind, TermErrorKind};
use crate::evidence::{Evidence, EvidenceState, EvidenceVarId, Evidences};
use crate::state::CheckState;
use crate::tree::{
    CheckedTree, DeclarationAbstraction, Equation, ExpressionId, ExpressionKind, ExpressionSource,
    GuardedExpression, InstanceDeclaration, InstanceImplementation, LetBindingChunk, LetBindings,
    PatternGuard, RecordExpressionField, RecordExpressionUpdate, TermDeclarationId,
    TermDeclarationKind, VariableResolution, WhereExpression,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Binding {
    Term(TermItemId),
    Local(LetBindingNameGroupId),
    Instance(InstanceItemId),
    Derive(DeriveItemId),
}

impl From<InstanceSourceItemId> for Binding {
    fn from(source: InstanceSourceItemId) -> Binding {
        match source {
            InstanceSourceItemId::Instance(id) => Binding::Instance(id),
            InstanceSourceItemId::Derive(id) => Binding::Derive(id),
        }
    }
}

impl Binding {
    fn crumb(self) -> ErrorCrumb {
        match self {
            Binding::Term(id) => ErrorCrumb::TermDeclaration(id),
            Binding::Local(id) => ErrorCrumb::CheckingLetName(id),
            Binding::Instance(id) => ErrorCrumb::InstanceDeclaration(id),
            Binding::Derive(id) => ErrorCrumb::DeriveDeclaration(id),
        }
    }
}

#[derive(Clone, Copy)]
struct Site {
    crumb: ErrorCrumb,
    group_visible: bool,
}

struct ImmediateReference {
    source: Binding,
    target: Binding,
    site: Site,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    TypeChecking,
    Elaborated,
    Dependencies,
}

struct ImmediateReferences<'c> {
    file_id: FileId,
    tree: &'c CheckedTree,
    lowered: &'c LoweredTree,
    evidence: &'c Evidences,
    instance_positions: &'c FxHashMap<InstanceCandidateOrigin, usize>,
    instance_sources: &'c [InstanceSourceItemId],
    pass: Pass,
    pending: Vec<(ExpressionId, Site)>,
    pending_evidence: Vec<EvidenceVarId>,
    visited_evidence: FxHashSet<EvidenceVarId>,
    references: Vec<ImmediateReference>,
    undefined: FxHashSet<Binding>,
    visible_groups: FxHashMap<Binding, Rc<[bool]>>,
    checks_visible_groups: bool,
}

pub fn check_terms<Q>(state: &mut CheckState, context: &CheckContext<Q>)
where
    Q: ExternalQueries,
{
    for group in context.grouped.term_scc.iter().filter(|group| group.is_recursive()) {
        let group = group.as_slice().iter().copied().map(Binding::Term);
        let group = group.sorted().collect_vec();
        check_group(state, context, &group);
    }
}

pub fn check_local<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    group: &[LetBindingNameGroupId],
) where
    Q: ExternalQueries,
{
    let group = group.iter().copied().map(Binding::Local);
    let group = group.sorted().collect_vec();
    check_group(state, context, &group);
}

pub fn check_instances<Q>(state: &mut CheckState, context: &CheckContext<Q>)
where
    Q: ExternalQueries,
{
    let instances = context.indexed.items.instance_sources();
    if instances.is_empty() {
        return;
    }

    let mut pending = instances.iter().rev().copied().map(Binding::from).collect_vec();
    let mut visited = FxHashSet::with_capacity_and_hasher(pending.len(), FxBuildHasher);
    let mut collector = ImmediateReferences::new(state, context, Pass::Elaborated);

    while let Some(source) = pending.pop() {
        if !visited.insert(source) {
            continue;
        }

        let start = collector.references.len();
        collector.collect(source);

        let targets = collector.references[start..].iter().rev();
        pending.extend(targets.map(|reference| reference.target));
    }

    let mut references = collector.references;
    let sources = references.iter().map(|reference| reference.source);
    let sources = sources.collect::<FxHashSet<_>>();
    references.retain(|reference| sources.contains(&reference.target));
    report_references(state, context, references, Pass::Elaborated);
}

fn check_group<Q>(state: &mut CheckState, context: &CheckContext<Q>, group: &[Binding])
where
    Q: ExternalQueries,
{
    let mut collector = ImmediateReferences::new(state, context, Pass::TypeChecking);
    collector.undefined.extend(group);

    for &source in group {
        collector.collect(source);
    }

    let mut references = collector.references;
    references.retain(|reference| group.contains(&reference.target));
    report_references(state, context, references, Pass::TypeChecking);
}

fn report_references<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    references: Vec<ImmediateReference>,
    pass: Pass,
) where
    Q: ExternalQueries,
{
    if references.is_empty() {
        return;
    }

    let components = immediate_components(&references);
    for ImmediateReference { source, target, site } in references {
        let is_cyclic = components[&source] == components[&target];
        let is_undefined = pass == Pass::TypeChecking && !site.group_visible;
        if !is_cyclic && !is_undefined {
            continue;
        }

        let kind = ErrorKind::Term(cycle_error(state, context, target));
        let crumbs = state.crumbs.iter().copied().chain([source.crumb(), site.crumb]);
        let crumbs = crumbs.collect();
        state.insert_unique_error(kind, crumbs);
    }
}

fn immediate_components(references: &[ImmediateReference]) -> FxHashMap<Binding, usize> {
    let edges = references.iter().map(|reference| (reference.source, reference.target));
    let graph = DiGraphMap::<Binding, (), FxBuildHasher>::from_edges(edges);
    let components = tarjan_scc(&graph).into_iter().enumerate();
    let components = components
        .flat_map(|(index, bindings)| bindings.into_iter().map(move |binding| (binding, index)));
    components.collect()
}

fn cycle_error<Q>(state: &CheckState, context: &CheckContext<Q>, target: Binding) -> TermErrorKind
where
    Q: ExternalQueries,
{
    let tree = &state.checked.tree;
    let name = match target {
        Binding::Term(id) => &context.indexed.items[id].name,
        Binding::Local(id) => &context.lowered.tree.get_let_binding_group(id).name,
        Binding::Instance(id) => {
            return instance_cycle_error(tree, tree.lookup_instance(id));
        }
        Binding::Derive(id) => {
            return instance_cycle_error(tree, tree.lookup_derive(id));
        }
    };

    let name = name.clone().expect("invariant violated: referenced binding has no name");
    TermErrorKind::CycleInDeclaration { name }
}

fn instance_cycle_error(
    tree: &CheckedTree,
    declaration: Option<TermDeclarationId>,
) -> TermErrorKind {
    let declaration = declaration.expect("invariant violated: cyclic instance was not checked");
    let instance = tree[declaration].type_id;
    TermErrorKind::CycleInInstance { instance }
}

fn has_evidence(abstractions: &[DeclarationAbstraction]) -> bool {
    let mut abstractions = abstractions.iter();
    abstractions.any(|abstraction| matches!(abstraction, DeclarationAbstraction::Evidence { .. }))
}

fn follows_recursion(
    groups: &[Scc<LetBindingNameGroupId>],
    dependencies: &[Vec<usize>],
) -> Vec<bool> {
    let mut follows = Vec::with_capacity(groups.len());
    for dependencies in dependencies {
        let mut dependencies = dependencies.iter();
        let follows_recursion = dependencies
            .any(|&dependency| groups[dependency].is_recursive() || follows[dependency]);
        follows.push(follows_recursion);
    }
    follows
}

fn group_binding(group: &Scc<LetBindingNameGroupId>) -> Binding {
    let id = group.as_slice().first();
    let id = id.copied().expect("invariant violated: binding group has no members");
    Binding::Local(id)
}

impl<'c> ImmediateReferences<'c> {
    fn new<Q>(
        state: &'c CheckState,
        context: &'c CheckContext<Q>,
        pass: Pass,
    ) -> ImmediateReferences<'c>
    where
        Q: ExternalQueries,
    {
        ImmediateReferences {
            file_id: context.id,
            tree: &state.checked.tree,
            lowered: &context.lowered.tree,
            evidence: &state.checked.evidence,
            instance_positions: &context.instance_positions,
            instance_sources: context.indexed.items.instance_sources(),
            pass,
            pending: Vec::new(),
            pending_evidence: Vec::new(),
            visited_evidence: FxHashSet::default(),
            references: Vec::new(),
            undefined: FxHashSet::default(),
            visible_groups: FxHashMap::default(),
            checks_visible_groups: cfg!(debug_assertions),
        }
    }

    fn with_pass(&self, pass: Pass) -> ImmediateReferences<'c> {
        ImmediateReferences {
            pass,
            pending: Vec::new(),
            pending_evidence: Vec::new(),
            visited_evidence: FxHashSet::default(),
            references: Vec::new(),
            undefined: FxHashSet::default(),
            visible_groups: FxHashMap::default(),
            checks_visible_groups: cfg!(debug_assertions),
            ..*self
        }
    }

    fn collect(&mut self, source: Binding) {
        let site = Site { crumb: source.crumb(), group_visible: false };
        self.push_binding(source, site);
        self.pending.reverse();

        while let Some((expression, site)) = self.pending.pop() {
            let site = self.expression_site(expression, site);
            if let Some(target) = self.referenced_binding(expression)
                && (self.pass != Pass::Elaborated || !matches!(target, Binding::Local(_)))
            {
                self.references.push(ImmediateReference { source, target, site });
            }

            if self.pass == Pass::Elaborated
                && let ExpressionKind::EvidenceApplication { evidence, .. } =
                    self.tree[expression].kind
            {
                self.collect_evidence(source, evidence, site);
            }

            let start = self.pending.len();
            self.push_children(expression, site);
            self.pending[start..].reverse();
        }
    }

    fn collect_evidence(&mut self, source: Binding, evidence: EvidenceVarId, site: Site) {
        self.visited_evidence.clear();
        self.pending_evidence.push(evidence);

        while let Some(variable) = self.pending_evidence.pop() {
            if !self.visited_evidence.insert(variable) {
                continue;
            }

            let EvidenceState::Solved(mut proof) = self.evidence[variable].state else {
                continue;
            };

            while let Evidence::Superclass { parent, .. } | Evidence::ServiceMember { parent, .. } =
                &self.evidence[proof]
            {
                proof = *parent;
            }

            match &self.evidence[proof] {
                Evidence::Variable(variable) => self.pending_evidence.push(*variable),
                Evidence::Instance { origin, subgoals } => {
                    if let Some(&position) = self.instance_positions.get(origin) {
                        let target = Binding::from(self.instance_sources[position]);
                        self.references.push(ImmediateReference { source, target, site });
                    }
                    self.pending_evidence.extend(subgoals.iter().rev());
                }
                Evidence::ServiceBundle { members } => {
                    self.pending_evidence.extend(members.iter().rev());
                }
                Evidence::Given(_)
                | Evidence::Trivial
                | Evidence::Synthesized(_)
                | Evidence::Superclass { .. }
                | Evidence::ServiceMember { .. } => {}
            }
        }
    }

    fn referenced_binding(&self, expression: ExpressionId) -> Option<Binding> {
        let (ExpressionKind::Variable { resolution }
        | ExpressionKind::RecordPun { resolution, .. }) = &self.tree[expression].kind
        else {
            return None;
        };

        match *resolution {
            VariableResolution::Source(TermVariableResolution::Let(id)) => Some(Binding::Local(id)),
            VariableResolution::Source(TermVariableResolution::Reference(file_id, id)) => {
                (file_id == self.file_id).then_some(Binding::Term(id))
            }
            VariableResolution::Source(
                TermVariableResolution::Binder(_) | TermVariableResolution::RecordPun(_),
            )
            | VariableResolution::Generated(_) => None,
        }
    }

    fn expression_site(&self, expression: ExpressionId, site: Site) -> Site {
        let expression = &self.tree[expression];
        let crumb = match (&expression.kind, expression.source) {
            (ExpressionKind::EvidenceApplication { function, .. }, None) => {
                return self.expression_site(*function, site);
            }
            (ExpressionKind::RecordPun { source, .. }, _) => ErrorCrumb::RecordPun(*source),
            (_, Some(ExpressionSource::Expression(id))) => ErrorCrumb::CheckingExpression(id),
            (_, Some(ExpressionSource::DoStatement(id))) => ErrorCrumb::InferringDoBind(id),
            (_, None) => site.crumb,
        };
        Site { crumb, ..site }
    }

    fn push_binding(&mut self, source: Binding, site: Site) {
        let tree = self.tree;
        match source {
            Binding::Term(id) => {
                let Some(declaration) = tree.lookup_term(id) else {
                    return;
                };
                let TermDeclarationKind::Value(value) = &tree[declaration].kind else {
                    return;
                };
                let has_signature = matches!(
                    self.lowered.get_term_item_kind(id),
                    Some(TermItemKind::Value { signature: Some(_), .. })
                );
                self.push_equations(&value.abstractions, &value.equations, has_signature, site);
            }
            Binding::Local(id) => {
                let Some(declaration) = tree.lookup_let(id) else {
                    return;
                };
                let lowered = self.lowered.get_let_binding(id);
                let has_signature = lowered.is_some_and(|binding| binding.signature.is_some());
                let value = &tree[declaration].value;
                self.push_equations(&value.abstractions, &value.equations, has_signature, site);
            }
            Binding::Instance(id) => self.push_instance(source, tree.lookup_instance(id), site),
            Binding::Derive(id) => self.push_instance(source, tree.lookup_derive(id), site),
        }
    }

    fn push_instance(
        &mut self,
        source: Binding,
        declaration: Option<TermDeclarationId>,
        site: Site,
    ) {
        let tree = self.tree;
        let Some(declaration) = declaration else {
            return;
        };
        let TermDeclarationKind::Instance(InstanceDeclaration {
            evidences, implementation, ..
        }) = &tree[declaration].kind
        else {
            return;
        };
        if !evidences.is_empty() {
            return;
        }

        match implementation {
            InstanceImplementation::Members(members) => {
                for member in members.iter() {
                    if has_evidence(&member.abstractions) {
                        continue;
                    }

                    if !member.evidences.is_empty() {
                        for &evidence in member.evidences.iter() {
                            self.collect_evidence(source, evidence, site);
                        }
                        continue;
                    }

                    self.push_equations(&member.abstractions, &member.equations, false, site);
                }
            }
            InstanceImplementation::Delegate { evidence, .. } => {
                self.collect_evidence(source, *evidence, site);
            }
        }
    }

    fn push_equations(
        &mut self,
        abstractions: &[DeclarationAbstraction],
        equations: &[Equation],
        has_signature: bool,
        site: Site,
    ) {
        let has_evidence = has_evidence(abstractions);
        if has_evidence && self.pass == Pass::Elaborated {
            return;
        }

        let group_visible = site.group_visible || (has_signature && has_evidence);
        let site = Site { group_visible, ..site };

        for equation in equations {
            if !equation.binders.is_empty() && self.pass != Pass::Dependencies {
                continue;
            }

            if self.push_guarded(&equation.guarded_expression, site).is_break() {
                break;
            }
        }
    }

    fn push_guarded(&mut self, guarded: &GuardedExpression, site: Site) -> ControlFlow<()> {
        for alternative in guarded.alternatives.iter() {
            for guard in alternative.pattern_guards.iter() {
                let (PatternGuard::Boolean { expression }
                | PatternGuard::Pattern { expression, .. }) = guard;
                self.pending.push((*expression, site));
            }
            self.push_where(&alternative.where_expression, site);

            let delays_remaining = match &*alternative.pattern_guards {
                [] | [PatternGuard::Boolean { .. }] => false,
                [PatternGuard::Pattern { .. }] | [_, _, ..] => true,
            };
            if delays_remaining && self.pass == Pass::Elaborated {
                return ControlFlow::Break(());
            }
        }

        ControlFlow::Continue(())
    }

    fn push_where(&mut self, where_expression: &WhereExpression, site: Site) {
        let site = self.push_bindings(&where_expression.bindings, site);
        self.pending.push((where_expression.expression, site));
    }

    fn push_bindings(&mut self, bindings: &LetBindings, mut site: Site) -> Site {
        for chunk in bindings.chunks.iter() {
            match chunk {
                LetBindingChunk::Pattern { where_expression, .. }
                | LetBindingChunk::PatternError {
                    where_expression: Some(where_expression), ..
                } => {
                    self.push_where(where_expression, site);
                }
                LetBindingChunk::PatternError { where_expression: None, .. } => {}
                LetBindingChunk::Names { groups, .. } => {
                    let visible_groups = self.visible_groups(groups, site);
                    for (position, group) in groups.iter().enumerate() {
                        self.enter_group(group);

                        let group_visible = visible_groups
                            .as_ref()
                            .map_or(site.group_visible, |visible_groups| visible_groups[position]);

                        for &id in group.as_slice() {
                            self.push_binding(Binding::Local(id), Site { group_visible, ..site });
                        }
                    }

                    site.group_visible = true;
                }
            }
        }
        site
    }

    fn visible_groups(
        &mut self,
        groups: &[Scc<LetBindingNameGroupId>],
        site: Site,
    ) -> Option<Rc<[bool]>> {
        let has_recursion = groups.len() > 1 && groups.iter().any(Scc::is_recursive);
        if self.pass != Pass::TypeChecking || site.group_visible || !has_recursion {
            return None;
        }

        let binding = groups.first().map(group_binding)?;
        if let Some(visible_groups) = self.visible_groups.get(&binding).cloned() {
            self.check_visible_groups(groups, &visible_groups);
            return Some(visible_groups);
        }

        let visible_groups = Rc::from(self.find_visible_groups(groups));
        self.visible_groups.insert(binding, Rc::clone(&visible_groups));
        Some(visible_groups)
    }

    fn check_visible_groups(&mut self, groups: &[Scc<LetBindingNameGroupId>], expected: &[bool]) {
        if !mem::take(&mut self.checks_visible_groups) {
            return;
        }

        let cached = mem::take(&mut self.visible_groups);
        let actual = self.find_visible_groups(groups);
        assert_eq!(actual, expected, "invariant violated: visible groups changed");

        self.visible_groups = cached;
        self.checks_visible_groups = true;
    }

    fn find_visible_groups(&mut self, groups: &[Scc<LetBindingNameGroupId>]) -> Vec<bool> {
        let dependencies = self.sibling_dependencies(groups);
        let mut visible_groups = follows_recursion(groups, &dependencies);

        let mut blocked = Vec::with_capacity(groups.len());
        for (position, group) in groups.iter().enumerate() {
            let waits = !visible_groups[position] && self.reads_undefined(group);
            let mut dependencies = dependencies[position].iter();
            blocked.push(waits || dependencies.any(|&dependency| blocked[dependency]));
        }

        let mut groups = groups.iter().zip(blocked);
        if groups.any(|(group, blocked)| group.is_recursive() && !blocked) {
            visible_groups.fill(true);
        }

        visible_groups
    }

    fn reads_undefined(&mut self, group: &Scc<LetBindingNameGroupId>) -> bool {
        let pending = mem::take(&mut self.pending);
        let references = mem::take(&mut self.references);

        self.enter_group(group);
        for &id in group.as_slice() {
            self.collect(Binding::Local(id));
        }

        self.pending = pending;
        let references = mem::replace(&mut self.references, references);

        references.iter().any(|reference| {
            !reference.site.group_visible && self.undefined.contains(&reference.target)
        })
    }

    fn enter_group(&mut self, group: &Scc<LetBindingNameGroupId>) {
        if group.is_recursive() {
            let bindings = group.as_slice().iter().copied().map(Binding::Local);
            self.undefined.extend(bindings);
        }
    }

    fn sibling_dependencies(&self, groups: &[Scc<LetBindingNameGroupId>]) -> Vec<Vec<usize>> {
        let mut collector = self.with_pass(Pass::Dependencies);
        let mut positions = FxHashMap::default();
        let mut dependencies = Vec::with_capacity(groups.len());

        for (position, group) in groups.iter().enumerate() {
            for &id in group.as_slice() {
                collector.collect(Binding::Local(id));
            }

            let targets = collector.references.drain(..).map(|reference| reference.target);
            let targets = targets.filter_map(|target| positions.get(&target).copied());
            dependencies.push(targets.collect_vec());

            let bindings = group.as_slice().iter().copied().map(Binding::Local);
            positions.extend(bindings.map(|binding| (binding, position)));
        }

        dependencies
    }

    fn push_updates(&mut self, updates: &[RecordExpressionUpdate], site: Site) {
        for update in updates {
            match update {
                RecordExpressionUpdate::Error => {}
                RecordExpressionUpdate::Leaf { expression, .. } => {
                    self.pending.push((*expression, site));
                }
                RecordExpressionUpdate::Branch { updates, .. } => self.push_updates(updates, site),
            }
        }
    }

    fn push_children(&mut self, expression: ExpressionId, site: Site) {
        let tree = self.tree;
        match &tree[expression].kind {
            ExpressionKind::Error
            | ExpressionKind::String { .. }
            | ExpressionKind::Char { .. }
            | ExpressionKind::Boolean { .. }
            | ExpressionKind::Integer { .. }
            | ExpressionKind::Number { .. }
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Variable { .. }
            | ExpressionKind::RecordPun { .. }
            | ExpressionKind::Section { .. } => {}
            ExpressionKind::Lambda { expression, .. } => {
                if self.pass == Pass::Dependencies {
                    self.pending.push((*expression, site));
                }
            }
            ExpressionKind::Array { elements } => {
                let elements = elements.iter().map(|&element| (element, site));
                self.pending.extend(elements);
            }
            ExpressionKind::Record { fields } => {
                let fields = fields.iter().map(|field| {
                    let (RecordExpressionField::Field { expression, .. }
                    | RecordExpressionField::Pun { expression, .. }) = field;
                    (*expression, site)
                });
                self.pending.extend(fields);
            }
            ExpressionKind::RecordAccess { record, .. } => self.pending.push((*record, site)),
            ExpressionKind::RecordUpdate { record, updates } => {
                self.pending.push((*record, site));
                self.push_updates(updates, Site { group_visible: true, ..site });
            }
            ExpressionKind::TermApplication { function, argument } => {
                self.pending.push((*function, site));
                self.pending.push((*argument, site));
            }
            ExpressionKind::EvidenceApplication { function, .. } => {
                self.pending.push((*function, site));
            }
            ExpressionKind::EvidenceAbstraction { expression, .. } => match self.pass {
                Pass::TypeChecking | Pass::Dependencies => {
                    self.pending.push((*expression, Site { group_visible: true, ..site }));
                }
                Pass::Elaborated => {}
            },
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                let branches = [*condition, *then, *else_].map(|branch| (branch, site));
                self.pending.extend(branches);
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                let scrutinees = scrutinees.iter().map(|&scrutinee| (scrutinee, site));
                self.pending.extend(scrutinees);
                for alternative in alternatives.iter() {
                    if self.push_guarded(&alternative.guarded_expression, site).is_break() {
                        break;
                    }
                }
            }
            ExpressionKind::Let { bindings, expression } => {
                let site = self.push_bindings(bindings, site);
                self.pending.push((*expression, site));
            }
        }
    }
}
