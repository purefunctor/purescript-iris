use files::FileId;
use indexing::TermItemId;
use itertools::Itertools;
use lowering::{LetBindingNameGroupId, LoweredTree, Scc, TermItemKind, TermVariableResolution};
use petgraph::algo::tarjan_scc;
use petgraph::prelude::DiGraphMap;
use rustc_hash::{FxBuildHasher, FxHashMap};
use smol_str::SmolStr;

use crate::ExternalQueries;
use crate::context::CheckContext;
use crate::error::{ErrorCrumb, TermErrorKind};
use crate::state::CheckState;
use crate::tree::{
    CheckedTree, DeclarationAbstraction, ExpressionId, ExpressionKind, ExpressionSource,
    GuardedExpression, LetBindingChunk, LetBindings, PatternGuard, RecordExpressionField,
    RecordExpressionUpdate, TermDeclarationKind, ValueDeclaration, VariableResolution,
    WhereExpression,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Binding {
    Term(TermItemId),
    Local(LetBindingNameGroupId),
}

impl Binding {
    fn crumb(self) -> ErrorCrumb {
        match self {
            Binding::Term(id) => ErrorCrumb::TermDeclaration(id),
            Binding::Local(id) => ErrorCrumb::CheckingLetName(id),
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
    Dependencies,
}

struct ImmediateReferences<'c> {
    file_id: FileId,
    tree: &'c CheckedTree,
    lowered: &'c LoweredTree,
    pass: Pass,
    pending: Vec<(ExpressionId, Site)>,
    references: Vec<ImmediateReference>,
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

fn check_group<Q>(state: &mut CheckState, context: &CheckContext<Q>, group: &[Binding])
where
    Q: ExternalQueries,
{
    let mut collector = ImmediateReferences::new(state, context, Pass::TypeChecking);
    for &source in group {
        collector.collect(source);
    }

    let mut references = collector.references;
    references.retain(|reference| group.contains(&reference.target));
    if references.is_empty() {
        return;
    }

    let components = immediate_components(&references);
    for ImmediateReference { source, target, site } in references {
        let is_cyclic = components[&source] == components[&target];
        if site.group_visible && !is_cyclic {
            continue;
        }

        let name = binding_name(context, target);
        state.with_error_crumb(source.crumb(), |state| {
            state.with_error_crumb(site.crumb, |state| {
                state.insert_error(TermErrorKind::CycleInDeclaration { name });
            });
        });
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

fn binding_name<Q>(context: &CheckContext<Q>, binding: Binding) -> SmolStr
where
    Q: ExternalQueries,
{
    let name = match binding {
        Binding::Term(id) => &context.indexed.items[id].name,
        Binding::Local(id) => &context.lowered.tree.get_let_binding_group(id).name,
    };
    name.clone().expect("invariant violated: referenced binding has no name")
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
            pass,
            pending: Vec::new(),
            references: Vec::new(),
        }
    }

    fn with_pass(&self, pass: Pass) -> ImmediateReferences<'c> {
        ImmediateReferences { pass, pending: Vec::new(), references: Vec::new(), ..*self }
    }

    fn collect(&mut self, source: Binding) {
        let site = Site { crumb: source.crumb(), group_visible: false };
        self.push_binding(source, site);
        self.pending.reverse();

        while let Some((expression, site)) = self.pending.pop() {
            let site = self.expression_site(expression, site);
            if let Some(target) = self.referenced_binding(expression) {
                self.references.push(ImmediateReference { source, target, site });
            }

            let start = self.pending.len();
            self.push_children(expression, site);
            self.pending[start..].reverse();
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
            (ExpressionKind::RecordPun { source, .. }, _) => ErrorCrumb::RecordPun(*source),
            (_, Some(ExpressionSource::Expression(id))) => ErrorCrumb::CheckingExpression(id),
            (_, Some(ExpressionSource::DoStatement(id))) => ErrorCrumb::InferringDoBind(id),
            (_, None) => site.crumb,
        };
        Site { crumb, ..site }
    }

    fn push_binding(&mut self, binding: Binding, site: Site) {
        let tree = self.tree;
        match binding {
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
                self.push_value(value, has_signature, site);
            }
            Binding::Local(id) => {
                let Some(declaration) = tree.lookup_let(id) else {
                    return;
                };
                let lowered = self.lowered.get_let_binding(id);
                let has_signature = lowered.is_some_and(|binding| binding.signature.is_some());
                self.push_value(&tree[declaration].value, has_signature, site);
            }
        }
    }

    fn push_value(&mut self, value: &ValueDeclaration, has_signature: bool, site: Site) {
        let has_evidence = value
            .abstractions
            .iter()
            .any(|abstraction| matches!(abstraction, DeclarationAbstraction::Evidence { .. }));
        let group_visible = site.group_visible || (has_signature && has_evidence);
        let site = Site { group_visible, ..site };

        for equation in value.equations.iter() {
            if equation.binders.is_empty() || self.pass == Pass::Dependencies {
                self.push_guarded(&equation.guarded_expression, site);
            }
        }
    }

    fn push_guarded(&mut self, guarded: &GuardedExpression, site: Site) {
        for alternative in guarded.alternatives.iter() {
            for guard in alternative.pattern_guards.iter() {
                let (PatternGuard::Boolean { expression }
                | PatternGuard::Pattern { expression, .. }) = guard;
                self.pending.push((*expression, site));
            }
            self.push_where(&alternative.where_expression, site);
        }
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
        &self,
        groups: &[Scc<LetBindingNameGroupId>],
        site: Site,
    ) -> Option<Vec<bool>> {
        let has_recursion = groups.len() > 1 && groups.iter().any(Scc::is_recursive);
        if self.pass != Pass::TypeChecking || site.group_visible || !has_recursion {
            return None;
        }

        let dependencies = self.sibling_dependencies(groups);
        Some(follows_recursion(groups, &dependencies))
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
            ExpressionKind::EvidenceAbstraction { expression, .. } => {
                self.pending.push((*expression, Site { group_visible: true, ..site }));
            }
            ExpressionKind::IfThenElse { condition, then, else_ } => {
                let branches = [*condition, *then, *else_].map(|branch| (branch, site));
                self.pending.extend(branches);
            }
            ExpressionKind::Case { scrutinees, alternatives } => {
                let scrutinees = scrutinees.iter().map(|&scrutinee| (scrutinee, site));
                self.pending.extend(scrutinees);
                for alternative in alternatives.iter() {
                    self.push_guarded(&alternative.guarded_expression, site);
                }
            }
            ExpressionKind::Let { bindings, expression } => {
                let site = self.push_bindings(bindings, site);
                self.pending.push((*expression, site));
            }
        }
    }
}
