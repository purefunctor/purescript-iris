use std::sync::Arc;

use files::FileId;
use indexing::{EquationSourceId, TermItemId};
use lowering::{
    BinderKind, DoStatement, DoStatementId, Equation, ExpressionArgument, ExpressionId,
    ExpressionKind, ExpressionRecordItem, GraphNode, GuardedExpression, LetBindingChunk,
    RecordPunId, RecordUpdate, TermItemKind, TermVariableResolution, TypeId, WhereExpression,
};
use petgraph::prelude::DiGraphMap;
use petgraph::visit::DfsPostOrder;
use rustc_hash::{FxBuildHasher, FxHashMap};
use smol_str::SmolStr;

use crate::context::CheckContext;
use crate::state::CheckState;
use crate::{ExternalQueries, core};

pub struct Member<'c, T> {
    pub id: T,
    pub name: Option<&'c SmolStr>,
    pub signed: bool,
    pub equations: &'c [Equation],
}

pub fn order_members<Q, T>(context: &CheckContext<Q>, mut members: Vec<Member<T>>) -> Vec<T>
where
    Q: ExternalQueries,
    T: Copy,
{
    if let [member] = &members[..] {
        return vec![member.id];
    }

    members.sort_by_key(|member| member.name);

    let positions = members.iter().enumerate();
    let positions = positions.map(|(position, member)| (member.name, position));
    let positions = positions.collect::<FxHashMap<_, _>>();

    let mut users = DiGraphMap::<usize, (), FxBuildHasher>::default();
    for (position, member) in members.iter().enumerate() {
        users.add_node(position);
        for used in ImmediateUses::collect(context, member.equations) {
            if let Some(&used) = positions.get(&Some(used)) {
                users.add_edge(used, position, ());
            }
        }
    }

    let mut order = Vec::with_capacity(members.len());
    let mut search = DfsPostOrder::empty(&users);
    for position in 0..members.len() {
        search.move_to(position);
        while let Some(position) = search.next(&users) {
            order.push(position);
        }
    }

    order.reverse();
    order.sort_by_key(|&position| !members[position].signed);

    order.into_iter().map(|position| members[position].id).collect()
}

pub struct AnnotatedBody {
    pub signature: TypeId,
    enclosing: Vec<ExpressionId>,
    value: Option<ExpressionId>,
    source: Option<EquationSourceId>,
}

impl AnnotatedBody {
    pub fn find<Q>(context: &CheckContext<Q>, equations: &[Equation]) -> Option<AnnotatedBody>
    where
        Q: ExternalQueries,
    {
        let [Equation { source, binders, guarded: Some(guarded) }] = equations else {
            return None;
        };

        let GuardedExpression::Unconditional {
            where_expression: Some(WhereExpression { expression, bindings }),
        } = guarded
        else {
            return None;
        };

        if !binders.is_empty() || !bindings.is_empty() {
            return None;
        }

        let mut expression = *expression;
        let mut enclosing = Vec::new();

        while let Some(id) = expression {
            match context.lowered.tree.get_expression_kind(id)? {
                ExpressionKind::Parenthesized { .. } | ExpressionKind::Typed { .. }
                    if context.sectioned.expressions.contains_key(&id) =>
                {
                    return None;
                }
                ExpressionKind::Parenthesized { parenthesized } => {
                    enclosing.push(id);
                    expression = *parenthesized;
                }
                ExpressionKind::Typed { expression, type_: Some(signature) } => {
                    enclosing.push(id);
                    return Some(AnnotatedBody {
                        signature: *signature,
                        enclosing,
                        value: *expression,
                        source: *source,
                    });
                }
                _ => return None,
            }
        }

        None
    }

    pub fn find_registered<Q>(
        state: &CheckState,
        context: &CheckContext<Q>,
        equations: &[Equation],
    ) -> Option<AnnotatedBody>
    where
        Q: ExternalQueries,
    {
        let body = AnnotatedBody::find(context, equations)?;
        state.checked.node_types.types.get(body.signature)?;

        Some(body)
    }

    pub fn into_equation(self, state: &mut CheckState, signature_type: core::TypeId) -> Equation {
        for expression in self.enclosing {
            state.checked.node_types.expressions.insert(expression, signature_type);
        }

        let where_expression = WhereExpression { expression: self.value, bindings: Arc::default() };
        let guarded = GuardedExpression::Unconditional { where_expression: Some(where_expression) };

        Equation { source: self.source, binders: Arc::default(), guarded: Some(guarded) }
    }
}

struct ImmediateUses<'c, 'q, Q>
where
    Q: ExternalQueries,
{
    context: &'c CheckContext<'q, Q>,
    pending: Vec<ExpressionId>,
    uses: Vec<&'c SmolStr>,
}

impl<'c, 'q, Q> ImmediateUses<'c, 'q, Q>
where
    Q: ExternalQueries,
{
    fn collect(context: &'c CheckContext<'q, Q>, equations: &'c [Equation]) -> Vec<&'c SmolStr> {
        let mut collector = ImmediateUses { context, pending: Vec::new(), uses: Vec::new() };

        collector.push_equations(equations);
        while let Some(expression) = collector.pending.pop() {
            collector.push_expression(expression);
        }

        collector.uses
    }

    fn push_term(&mut self, file_id: FileId, item_id: TermItemId) {
        if file_id == self.context.id {
            self.uses.extend(&self.context.indexed.items[item_id].name);
        }
    }

    fn push_variable(&mut self, resolution: Option<TermVariableResolution>) {
        match resolution {
            Some(TermVariableResolution::Reference(file_id, item_id)) => {
                self.push_term(file_id, item_id)
            }
            Some(TermVariableResolution::Let(id)) => {
                self.uses.extend(&self.context.lowered.tree.get_let_binding_group(id).name);
            }
            Some(TermVariableResolution::Binder(id)) => {
                if let Some(
                    BinderKind::Variable { variable: name } | BinderKind::Named { named: name, .. },
                ) = self.context.lowered.tree.get_binder_kind(id)
                {
                    self.uses.extend(name);
                }
            }
            Some(TermVariableResolution::RecordPun(id)) => self.push_pun(id),
            None => {}
        }
    }

    fn push_pun(&mut self, id: RecordPunId) {
        let Some(node) = self.context.lowered.nodes.record_pun_node(id) else { return };
        let GraphNode::Binder { puns, .. } = &self.context.lowered.graph[node] else { return };

        let name = puns.iter().find_map(|(name, &pun)| (pun == id).then_some(name));
        self.uses.extend(name);
    }

    fn push_operator(&mut self, resolution: Option<(FileId, TermItemId)>) {
        let Some((file_id, item_id)) = resolution else { return };
        if file_id != self.context.id {
            return;
        }

        if let Some(TermItemKind::Operator { resolution: Some((file_id, item_id)), .. }) =
            self.context.lowered.tree.get_term_item_kind(item_id)
        {
            self.push_term(*file_id, *item_id);
        }
    }

    fn push_equations(&mut self, equations: &'c [Equation]) {
        for equation in equations {
            if equation.binders.is_empty() {
                self.push_guarded(equation.guarded.as_ref());
            }
        }
    }

    fn push_guarded(&mut self, guarded: Option<&'c GuardedExpression>) {
        match guarded {
            Some(GuardedExpression::Unconditional { where_expression }) => {
                self.push_where(where_expression.as_ref());
            }
            Some(GuardedExpression::Conditionals { pattern_guarded }) => {
                for alternative in pattern_guarded.iter() {
                    for guard in alternative.pattern_guards.iter() {
                        self.pending.extend(guard.expression);
                    }
                    self.push_where(alternative.where_expression.as_ref());
                }
            }
            None => {}
        }
    }

    fn push_where(&mut self, where_expression: Option<&'c WhereExpression>) {
        if let Some(WhereExpression { expression, bindings }) = where_expression {
            self.push_bindings(bindings);
            self.pending.extend(*expression);
        }
    }

    fn push_bindings(&mut self, chunks: &'c [LetBindingChunk]) {
        for chunk in chunks {
            match chunk {
                LetBindingChunk::Pattern { where_expression, .. } => {
                    self.push_where(where_expression.as_ref());
                }
                LetBindingChunk::Names { bindings, .. } => {
                    for &id in bindings.iter() {
                        if let Some(binding) = self.context.lowered.tree.get_let_binding(id) {
                            self.push_equations(&binding.equations);
                        }
                    }
                }
            }
        }
    }

    fn push_do(
        &mut self,
        bind: Option<TermVariableResolution>,
        discard: Option<TermVariableResolution>,
        statements: &[DoStatementId],
    ) {
        for (position, &statement) in statements.iter().enumerate() {
            let is_last = position + 1 == statements.len();
            match self.context.lowered.tree.get_do_statement(statement) {
                Some(DoStatement::Let { statements }) => self.push_bindings(statements),
                Some(DoStatement::Bind { expression, .. }) => {
                    self.push_variable(bind);
                    self.pending.extend(*expression);
                    return;
                }
                Some(DoStatement::Discard { expression }) => {
                    if !is_last {
                        self.push_variable(discard);
                    }
                    self.pending.extend(*expression);
                    return;
                }
                None => {}
            }
        }
    }

    fn push_ado(&mut self, statements: &[DoStatementId], result: Option<ExpressionId>) {
        let mut has_action = false;
        for &statement in statements {
            match self.context.lowered.tree.get_do_statement(statement) {
                Some(DoStatement::Let { statements }) => {
                    if !has_action {
                        self.push_bindings(statements);
                    }
                }
                Some(
                    DoStatement::Bind { expression, .. } | DoStatement::Discard { expression },
                ) => {
                    has_action = true;
                    self.pending.extend(*expression);
                }
                None => {}
            }
        }

        if !has_action {
            self.pending.extend(result);
        }
    }

    fn push_updates(&mut self, updates: &[RecordUpdate]) {
        for update in updates {
            match update {
                RecordUpdate::Leaf { expression, .. } => self.pending.extend(*expression),
                RecordUpdate::Branch { updates, .. } => self.push_updates(updates),
            }
        }
    }

    fn push_expression(&mut self, expression: ExpressionId) {
        if self.context.sectioned.expressions.contains_key(&expression) {
            return;
        }

        let Some(kind) = self.context.lowered.tree.get_expression_kind(expression) else {
            return;
        };

        match kind {
            ExpressionKind::Typed { expression, .. }
            | ExpressionKind::Parenthesized { parenthesized: expression }
            | ExpressionKind::RecordAccess { record: expression, .. } => {
                self.pending.extend(*expression);
            }
            ExpressionKind::OperatorChain { head, tail } => {
                self.pending.extend(*head);
                for pair in tail.iter() {
                    let resolution =
                        pair.id.and_then(|id| self.context.lowered.tree.get_term_operator(id));
                    self.push_operator(resolution);
                    self.pending.extend(pair.element);
                }
            }
            ExpressionKind::InfixChain { head, tail } => {
                self.pending.extend(*head);
                for pair in tail.iter() {
                    self.pending.extend(pair.tick);
                    self.pending.extend(pair.element);
                }
            }
            ExpressionKind::Negate { negate, expression } => {
                self.push_variable(*negate);
                self.pending.extend(*expression);
            }
            ExpressionKind::Application { function, arguments } => {
                self.pending.extend(*function);
                for argument in arguments.iter() {
                    if let ExpressionArgument::Term(expression) = argument {
                        self.pending.extend(*expression);
                    }
                }
            }
            ExpressionKind::IfThenElse { if_, then, else_ } => {
                self.pending.extend([*if_, *then, *else_].into_iter().flatten());
            }
            ExpressionKind::LetIn { bindings, expression } => {
                self.push_bindings(bindings);
                self.pending.extend(*expression);
            }
            ExpressionKind::CaseOf { trunk, branches } => {
                self.pending.extend(trunk.iter().copied());
                for branch in branches.iter() {
                    self.push_guarded(branch.guarded_expression.as_ref());
                }
            }
            ExpressionKind::Do { bind, discard, statements } => {
                self.push_do(*bind, *discard, statements);
            }
            ExpressionKind::Ado { map, apply, pure, statements, expression } => {
                self.push_variable(*map);
                self.push_variable(*apply);
                self.push_variable(*pure);
                self.push_ado(statements, *expression);
            }
            ExpressionKind::Variable { resolution } => self.push_variable(*resolution),
            ExpressionKind::OperatorName { resolution } => self.push_operator(*resolution),
            ExpressionKind::Array { array } => self.pending.extend(array.iter().copied()),
            ExpressionKind::Record { record } => {
                for item in record.iter() {
                    match item {
                        ExpressionRecordItem::RecordField { value, .. } => {
                            self.pending.extend(*value);
                        }
                        ExpressionRecordItem::RecordPun { name, .. } => {
                            self.uses.extend(name);
                        }
                    }
                }
            }
            ExpressionKind::RecordUpdate { record, updates } => {
                self.pending.extend(*record);
                self.push_updates(updates);
            }
            ExpressionKind::Lambda { .. }
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Section
            | ExpressionKind::Hole
            | ExpressionKind::String { .. }
            | ExpressionKind::Char { .. }
            | ExpressionKind::Boolean { .. }
            | ExpressionKind::Integer { .. }
            | ExpressionKind::Number { .. } => {}
        }
    }
}
