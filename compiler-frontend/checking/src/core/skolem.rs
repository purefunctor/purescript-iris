//! Checks that each skolem introduced by an expected forall appears only in
//! judgments structurally dominated by that forall's typed expression.
//!
//! Checking that a type is a subtype of a forall, or unifying a forall with a
//! type that is not one, also introduces a skolem. It is owned by the innermost
//! expression or pattern being checked, and may appear only in judgments
//! structurally dominated by an owner. If the owner is an outermost pattern of
//! an equation, `case` alternative, lambda, or guard, the skolem may also
//! appear in the body and in the guards that follow; if it is a `let` pattern,
//! in the bindings after it and in the body of the `let`. Unifying two foralls
//! also introduces a skolem, but depth alone keeps it in scope, so it is not
//! checked here.
//!
//! Some comparisons choose their owners explicitly:
//! - the pattern of a `do` statement owns the skolems from comparing the
//!   statement's continuation with the argument that `bind` expects;
//! - the pattern of an `ado` statement owns the skolems from comparing the
//!   statement's action with the argument that `map` or `apply` expects;
//! - the patterns of an equation own the skolems from comparing the equation
//!   with the type of its group;
//! - the bodies of a recursive local without arguments or a signature own the
//!   skolems from comparing its inferred type with the type of its uses.
//!
//! A pattern in a `case` or `let`, or one that instantiates a polymorphic
//! argument or guard, can introduce skolems into the type of the expression it
//! matches. These may also appear in the type of the matched expression, in the
//! constraints of its evidence applications, and in the patterns matched with
//! it, but not in the expressions inside of it. The action of an `ado`
//! statement is matched in the same way, as are the results of its conditional
//! and `let` expressions.
//!
//! Using a variable bound by a `case` or `ado` pattern can also introduce
//! skolems. These may appear throughout the `case` alternative or the body of
//! the `ado`, and in the patterns of its other statements. In the pattern that
//! binds the variable, they may appear only in the parts that the type of the
//! variable mentions. The same holds for a skolem that a pattern in the body
//! of an `ado` introduces, if both the forall that it comes from and the
//! variables of the `ado` mention it only as the element of an array, the field
//! of a record, or the result of a function.
//!
//! Inside a local declaration, types are checked only for skolems introduced
//! by that declaration, while constraints are checked for every skolem.

use std::iter;
use std::sync::Arc;

use building_types::QueryResult;
use itertools::Itertools;
use lowering::TermVariableResolution;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::context::CheckContext;
use crate::core::{Name, SkolemScope, Type, TypeId, generalise, normalise, zonk};
use crate::error::{CheckingError, ErrorCrumb, ErrorKind, UnificationErrorKind};
use crate::state::{
    CheckState, IntroducingForall, OwnedSkolems, PatternPart, PatternVariable, SkolemOwner,
};
use crate::tree::{
    BinderId, BinderKind, BinderSource, CaseAlternative, DeclarationAbstraction, Equation,
    ExpressionId, ExpressionKind, GuardedAlternative, GuardedExpression, InstanceDeclaration,
    InstanceImplementation, InstanceMember, LetBindingChunk, LetBindings, LocalDeclarationId,
    PatternGuard, RecordBinderField, RecordExpressionField, RecordExpressionUpdate,
    TermDeclaration, TermDeclarationKind, VariableResolution, WhereExpression,
};
use crate::{CheckedModule, ExternalQueries};

enum Task<'c> {
    Term(&'c TermDeclaration, ErrorCrumb),
    Member(&'c InstanceMember, ErrorCrumb),
    Local(LocalDeclarationId),
    Equation(&'c Equation, ErrorCrumb),
    Guarded(&'c GuardedExpression, ErrorCrumb),
    GuardedAlternative(&'c GuardedAlternative, ErrorCrumb),
    Where(&'c WhereExpression, ErrorCrumb),
    Alternative(&'c CaseAlternative, ErrorCrumb),
    Updates(&'c [RecordExpressionUpdate], ErrorCrumb),
    Binder(BinderId, ErrorCrumb),
    Expression(ExpressionId, ErrorCrumb),
    ExitScope(SkolemScope),
    ExitMatched,
    ExitLocal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    Conservative,
    Discovery,
    Precise,
}

#[derive(Default)]
struct VariableVariance {
    covariant: FxHashSet<Name>,
    invariant: FxHashSet<Name>,
}

struct SkolemChecker<'c, 'context, 'queries, Q>
where
    Q: ExternalQueries,
{
    checked: &'c CheckedModule,
    context: &'context CheckContext<'queries, Q>,
    judgments: &'c FxHashSet<ExpressionId>,
    owned_skolems: &'c FxHashMap<SkolemOwner, OwnedSkolems>,
    pattern_parts: &'c FxHashMap<ExpressionId, Vec<PatternPart>>,
    /// Crumbs from the enclosing checking context, which keep errors in
    /// local declarations attributed to their top-level declaration.
    enclosing: Arc<[ErrorCrumb]>,
    pass: Pass,
    expected_skolems: &'c FxHashSet<SkolemScope>,
    local_skolems: FxHashSet<(LocalDeclarationId, SkolemScope)>,
    tasks: Vec<Task<'c>>,
    locals: Vec<LocalDeclarationId>,
    active: FxHashMap<SkolemScope, u32>,
    matched_binders: u32,
    variable_skolems: FxHashMap<PatternVariable, Vec<SkolemScope>>,
    variable_variances: &'c FxHashMap<PatternVariable, VariableVariance>,
    reported: FxHashSet<SkolemScope>,
    errors: Vec<CheckingError>,
}

pub fn check<Q>(state: &mut CheckState, context: &CheckContext<Q>) -> QueryResult<()>
where
    Q: ExternalQueries,
{
    let mut expected_skolems = FxHashSet::default();
    for (_, expression) in state.checked.tree.arena.expressions.iter() {
        let scopes = leading_scopes(context, expression.type_id);
        expected_skolems.extend(scopes);
    }
    let introduced = state.owned_skolems.values().flat_map(|owned| &owned.introduced);
    expected_skolems.extend(introduced);

    if expected_skolems.is_empty() {
        return Ok(());
    }

    let variances = variable_variances(state, context)?;
    let mut checker =
        new_checker(state, context, &expected_skolems, &variances, Pass::Conservative);
    run_checker(&mut checker);

    if !checker.errors.is_empty() && !state.checked.tree.arena.lets.is_empty() {
        let mut discovery =
            new_checker(state, context, &expected_skolems, &variances, Pass::Discovery);
        run_checker(&mut discovery);

        checker = new_checker(state, context, &expected_skolems, &variances, Pass::Precise);
        checker.local_skolems = discovery.local_skolems;
        run_checker(&mut checker);
    }

    let SkolemChecker { errors, .. } = checker;
    state.checked.errors.extend(errors);

    Ok(())
}

fn new_checker<'c, 'context, 'queries, Q>(
    state: &'c CheckState,
    context: &'context CheckContext<'queries, Q>,
    expected_skolems: &'c FxHashSet<SkolemScope>,
    variable_variances: &'c FxHashMap<PatternVariable, VariableVariance>,
    pass: Pass,
) -> SkolemChecker<'c, 'context, 'queries, Q>
where
    Q: ExternalQueries,
{
    let CheckState { checked, judgments, owned_skolems, pattern_parts, .. } = state;

    let reported = checked.errors.iter().filter_map(|error| {
        let ErrorKind::Unification(UnificationErrorKind::EscapedSkolem { skolem, .. }) = error.kind
        else {
            return None;
        };
        let Type::Rigid(name, _, _) = *context.lookup_type(skolem) else { return None };
        name.scope()
    });
    let reported = reported.collect();

    let mut variable_skolems = FxHashMap::<_, Vec<_>>::default();
    for (&owner, OwnedSkolems { introduced, .. }) in owned_skolems {
        if let SkolemOwner::Expression(expression) = owner
            && let ExpressionKind::Variable { resolution } = &checked.tree[expression].kind
            && let VariableResolution::Source(resolution) = *resolution
            && let Some(variable) = pattern_variable(resolution)
        {
            variable_skolems.entry(variable).or_default().extend(introduced);
        }
    }

    SkolemChecker {
        checked,
        context,
        judgments,
        owned_skolems,
        pattern_parts,
        enclosing: Arc::from([]),
        pass,
        expected_skolems,
        local_skolems: FxHashSet::default(),
        tasks: declaration_tasks(checked),
        locals: Vec::new(),
        active: FxHashMap::default(),
        matched_binders: 0,
        variable_skolems,
        variable_variances,
        reported,
        errors: Vec::new(),
    }
}

fn pattern_variable(resolution: TermVariableResolution) -> Option<PatternVariable> {
    match resolution {
        TermVariableResolution::Binder(binder) => Some(PatternVariable::Binder(binder)),
        TermVariableResolution::RecordPun(pun) => Some(PatternVariable::RecordPun(pun)),
        TermVariableResolution::Let(_) | TermVariableResolution::Reference(_, _) => None,
    }
}

fn declaration_tasks(checked: &CheckedModule) -> Vec<Task<'_>> {
    let terms = checked.tree.iter_terms();
    let terms = terms.collect_vec();
    let tasks = terms.iter().map(|&(source, declaration)| {
        let crumb = ErrorCrumb::TermDeclaration(source);
        Task::Term(&checked.tree[declaration], crumb)
    });
    let instances = checked.tree.iter_instances().map(|(source, declaration)| {
        let crumb = ErrorCrumb::InstanceDeclaration(source);
        Task::Term(&checked.tree[declaration], crumb)
    });
    let derives = checked.tree.iter_derives().map(|(source, declaration)| {
        let crumb = ErrorCrumb::DeriveDeclaration(source);
        Task::Term(&checked.tree[declaration], crumb)
    });
    let mut tasks = tasks.chain(instances).chain(derives).collect_vec();
    tasks.reverse();

    tasks
}

fn check_term<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    declaration: &'c TermDeclaration,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    inspect_type(checker, declaration.type_id, crumb);

    match &declaration.kind {
        TermDeclarationKind::Value(value) => {
            inspect_abstractions(checker, &value.abstractions, crumb);
            let equations = value.equations.iter().map(|equation| Task::Equation(equation, crumb));
            checker.tasks.extend(equations);
        }
        TermDeclarationKind::Foreign => {}
        TermDeclarationKind::Constructor(constructor) => {
            for &argument in constructor.arguments.iter() {
                inspect_type(checker, argument, crumb);
            }
        }
        TermDeclarationKind::Instance(instance) => check_instance(checker, instance, crumb),
    }
}

fn check_instance<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    instance: &'c InstanceDeclaration,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    for &parameter in instance.rigid_parameters.iter() {
        inspect_rigid_kind(checker, parameter, crumb);
    }
    for evidence in instance.evidences.iter() {
        inspect_type(checker, evidence.constraint, crumb);
    }
    for superclass in instance.superclasses.iter() {
        inspect_type(checker, superclass.constraint, crumb);
    }

    match &instance.implementation {
        InstanceImplementation::Members(members) => {
            let members = members.iter().map(|member| Task::Member(member, crumb));
            checker.tasks.extend(members);
        }
        InstanceImplementation::Delegate { constraint, .. } => {
            inspect_type(checker, *constraint, crumb);
        }
    }
}

fn check_member<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    member: &'c InstanceMember,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    inspect_type(checker, member.implementation_type, crumb);
    inspect_abstractions(checker, &member.abstractions, crumb);
    let equations = member.equations.iter().map(|equation| Task::Equation(equation, crumb));
    checker.tasks.extend(equations);
}

fn check_local_declaration<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    declaration_id: LocalDeclarationId,
) where
    Q: ExternalQueries,
{
    checker.locals.push(declaration_id);
    checker.tasks.push(Task::ExitLocal);

    let checked = checker.checked;
    let declaration = &checked.tree[declaration_id];
    let crumb = ErrorCrumb::CheckingLetName(declaration.source);
    inspect_type(checker, declaration.type_id, crumb);
    inspect_abstractions(checker, &declaration.value.abstractions, crumb);

    let equations =
        declaration.value.equations.iter().map(|equation| Task::Equation(equation, crumb));
    checker.tasks.extend(equations);
}

fn check_equation<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    equation: &'c Equation,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    enter_binders(checker, &equation.binders);

    checker.tasks.push(Task::Guarded(&equation.guarded_expression, crumb));
    let binders = equation.binders.iter().map(|&binder| Task::Binder(binder, crumb));
    checker.tasks.extend(binders);
}

fn check_guarded<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    guarded: &'c GuardedExpression,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    let alternatives = guarded.alternatives.iter();
    let alternatives = alternatives.map(|alternative| Task::GuardedAlternative(alternative, crumb));
    checker.tasks.extend(alternatives);
}

fn check_guarded_alternative<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    alternative: &'c GuardedAlternative,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    for guard in alternative.pattern_guards.iter() {
        match guard {
            PatternGuard::Boolean { expression } => {
                checker.tasks.push(Task::Expression(*expression, crumb));
            }
            PatternGuard::Pattern { binder, expression, .. } => {
                checker.tasks.push(Task::Binder(*binder, crumb));
                checker.tasks.push(Task::Expression(*expression, crumb));
                enter_owner(checker, SkolemOwner::Binder(*binder));
            }
        }
    }

    checker.tasks.push(Task::Where(&alternative.where_expression, crumb));
}

fn check_where<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    where_expression: &'c WhereExpression,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    check_bindings(checker, &where_expression.bindings, crumb);
    checker.tasks.push(Task::Expression(where_expression.expression, crumb));
}

fn check_bindings<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    bindings: &'c LetBindings,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    for chunk in bindings.chunks.iter() {
        match chunk {
            LetBindingChunk::Pattern { binder, where_expression, .. } => {
                checker.tasks.push(Task::Binder(*binder, crumb));
                checker.tasks.push(Task::Where(where_expression, crumb));
                enter_owner(checker, SkolemOwner::Binder(*binder));
            }
            LetBindingChunk::PatternError { where_expression, .. } => {
                if let Some(where_expression) = where_expression {
                    checker.tasks.push(Task::Where(where_expression, crumb));
                }
            }
            LetBindingChunk::Names { declarations, .. } => {
                let declarations = declarations.iter().map(|&declaration| Task::Local(declaration));
                checker.tasks.extend(declarations);
            }
        }
    }
}

fn check_alternative<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    alternative: &'c CaseAlternative,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    enter_variable_skolems(checker, &alternative.binders);
    enter_binders(checker, &alternative.binders);

    checker.tasks.push(Task::Guarded(&alternative.guarded_expression, crumb));

    checker.matched_binders += 1;
    checker.tasks.push(Task::ExitMatched);
    let binders = alternative.binders.iter().map(|&binder| Task::Binder(binder, crumb));
    checker.tasks.extend(binders);
}

fn check_updates<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    updates: &'c [RecordExpressionUpdate],
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    for update in updates {
        match update {
            RecordExpressionUpdate::Error => {}
            RecordExpressionUpdate::Leaf { expression, .. } => {
                checker.tasks.push(Task::Expression(*expression, crumb));
            }
            RecordExpressionUpdate::Branch { updates, .. } => {
                checker.tasks.push(Task::Updates(updates, crumb));
            }
        }
    }
}

fn check_binder<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    binder_id: BinderId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    if enter_owner(checker, SkolemOwner::Binder(binder_id)) {
        checker.matched_binders += 1;
        checker.tasks.push(Task::ExitMatched);
    }

    let checked = checker.checked;
    let binder = &checked.tree[binder_id];
    inspect_binder_type(checker, binder.type_id, crumb);
    match &binder.kind {
        BinderKind::Error
        | BinderKind::Integer { .. }
        | BinderKind::Number { .. }
        | BinderKind::Variable
        | BinderKind::Wildcard
        | BinderKind::String { .. }
        | BinderKind::Char { .. }
        | BinderKind::Boolean { .. } => {}
        BinderKind::Typed { binder, annotation } => {
            inspect_binder_type(checker, *annotation, crumb);
            checker.tasks.push(Task::Binder(*binder, crumb));
        }
        BinderKind::Named { binder, .. } => {
            checker.tasks.push(Task::Binder(*binder, crumb));
        }
        BinderKind::Array { elements } => {
            let elements = elements.iter().map(|&element| Task::Binder(element, crumb));
            checker.tasks.extend(elements);
        }
        BinderKind::Record { fields } => {
            for field in fields.iter() {
                if let RecordBinderField::Field { binder, .. } = field {
                    checker.tasks.push(Task::Binder(*binder, crumb));
                }
            }
        }
        BinderKind::Constructor { arguments, .. } => {
            let arguments = arguments.iter().map(|&argument| Task::Binder(argument, crumb));
            checker.tasks.extend(arguments);
        }
    }
}

fn check_expression<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    expression_id: ExpressionId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    let checked = checker.checked;
    let expression = &checked.tree[expression_id];

    for scope in leading_scopes(checker.context, expression.type_id) {
        enter_scope(checker, scope);
    }

    let matched = enter_owner(checker, SkolemOwner::Expression(expression_id));

    if !matched && checker.judgments.contains(&expression_id) {
        inspect_type(checker, expression.type_id, crumb);
    }

    match &expression.kind {
        ExpressionKind::Error
        | ExpressionKind::String { .. }
        | ExpressionKind::Char { .. }
        | ExpressionKind::Boolean { .. }
        | ExpressionKind::Integer { .. }
        | ExpressionKind::Number { .. }
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Variable { .. }
        | ExpressionKind::RecordPun { .. } => {}
        ExpressionKind::Section { binder } => {
            checker.tasks.push(Task::Binder(*binder, crumb));
        }
        ExpressionKind::Array { elements } => {
            let elements = elements.iter().map(|&element| Task::Expression(element, crumb));
            checker.tasks.extend(elements);
        }
        ExpressionKind::Record { fields } => {
            for field in fields.iter() {
                let expression = match field {
                    RecordExpressionField::Field { expression, .. }
                    | RecordExpressionField::Pun { expression, .. } => *expression,
                };
                checker.tasks.push(Task::Expression(expression, crumb));
            }
        }
        ExpressionKind::RecordAccess { record, .. } => {
            checker.tasks.push(Task::Expression(*record, crumb));
        }
        ExpressionKind::RecordUpdate { record, updates } => {
            checker.tasks.push(Task::Expression(*record, crumb));
            checker.tasks.push(Task::Updates(updates, crumb));
        }
        ExpressionKind::TermApplication { function, argument } => {
            if matched {
                inspect_partial_applications(checker, *function, crumb);
            }

            checker.tasks.push(Task::Expression(*function, crumb));
            checker.tasks.push(Task::Expression(*argument, crumb));
        }
        ExpressionKind::EvidenceApplication { function, constraint, .. } => {
            if !matched {
                inspect_evidence(checker, *constraint, crumb);
            }

            checker.tasks.push(Task::Expression(*function, crumb));
        }
        ExpressionKind::EvidenceAbstraction { binder, expression } => {
            inspect_evidence(checker, checked.evidence[*binder].constraint, crumb);
            checker.tasks.push(Task::Expression(*expression, crumb));
        }
        ExpressionKind::Lambda { binders, expression } => {
            if let Some(parts) = checker.pattern_parts.get(&expression_id) {
                inspect_pattern_parts(checker, parts, crumb);
                enter_variable_skolems(checker, binders);

                let variables = parts.iter().flat_map(|part| &part.variables);
                for scope in covariant_skolems(checker, variables) {
                    activate_scope(checker, scope);
                }
            }
            enter_binders(checker, binders);

            checker.tasks.push(Task::Expression(*expression, crumb));
            let binders = binders.iter().map(|&binder| Task::Binder(binder, crumb));
            checker.tasks.extend(binders);
        }
        ExpressionKind::IfThenElse { condition, then, else_ } => {
            checker.tasks.push(Task::Expression(*condition, crumb));
            checker.tasks.push(Task::Expression(*then, crumb));
            checker.tasks.push(Task::Expression(*else_, crumb));
        }
        ExpressionKind::Case { scrutinees, alternatives } => {
            let scrutinees = scrutinees.iter().copied().filter(|&scrutinee| {
                !matches!(checked.tree[scrutinee].kind, ExpressionKind::Variable { .. })
            });
            let scrutinees = scrutinees.map(|scrutinee| Task::Expression(scrutinee, crumb));
            checker.tasks.extend(scrutinees);
            let alternatives =
                alternatives.iter().map(|alternative| Task::Alternative(alternative, crumb));
            checker.tasks.extend(alternatives);
        }
        ExpressionKind::Let { bindings, expression } => {
            check_bindings(checker, bindings, crumb);
            checker.tasks.push(Task::Expression(*expression, crumb));
        }
    }
}

fn inspect_partial_applications<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    mut expression_id: ExpressionId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    let checked = checker.checked;

    loop {
        let expression = &checked.tree[expression_id];
        match &expression.kind {
            ExpressionKind::TermApplication { function, .. } => {
                inspect_type(checker, expression.type_id, crumb);
                expression_id = *function;
            }
            ExpressionKind::EvidenceApplication { function, .. } => {
                expression_id = *function;
            }
            _ => break,
        }
    }
}

fn enter_owner<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, owner: SkolemOwner) -> bool
where
    Q: ExternalQueries,
{
    let Some(OwnedSkolems { introduced, matched, .. }) = checker.owned_skolems.get(&owner) else {
        return false;
    };

    for &scope in introduced {
        enter_scope(checker, scope);
    }

    *matched
}

pub(crate) fn pattern_parts<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    pattern: BinderId,
) -> QueryResult<Vec<PatternPart>>
where
    Q: ExternalQueries,
{
    let pattern_type = state.checked.tree[pattern].type_id;
    let unsolved = generalise::unsolved_unifications(state, context, pattern_type)?;

    let mut variables = vec![];
    for (variable, type_id) in pattern_variables(&state.checked, context, &[pattern]) {
        let mentioned = generalise::unsolved_unifications(state, context, type_id)?;
        variables.push((variable, mentioned));
    }

    let parts = unsolved.into_iter().map(|id| {
        let type_id = context.queries.intern_type(Type::Unification(id));
        let variables = variables.iter().filter_map(|(variable, mentioned)| {
            let is_mentioned = mentioned.contains(&id);
            is_mentioned.then_some(*variable)
        });
        let variables = variables.collect();
        PatternPart { pattern, type_id, variables }
    });

    Ok(parts.collect())
}

fn pattern_variables<Q>(
    checked: &CheckedModule,
    context: &CheckContext<Q>,
    binders: &[BinderId],
) -> Vec<(PatternVariable, TypeId)>
where
    Q: ExternalQueries,
{
    let mut pending = binders.to_vec();
    let mut variables = vec![];

    while let Some(binder_id) = pending.pop() {
        let binder = &checked.tree[binder_id];

        if let BinderSource::Binder(source) = binder.source {
            variables.push((PatternVariable::Binder(source), binder.type_id));

            if let Some(lowering::BinderKind::Record { record }) =
                context.lowered.tree.get_binder_kind(source)
            {
                let puns = record.iter().filter_map(|item| {
                    let lowering::BinderRecordItem::RecordPun { id, .. } = item else {
                        return None;
                    };
                    let type_id = checked.node_types.lookup_pun(*id)?;
                    Some((PatternVariable::RecordPun(*id), type_id))
                });
                variables.extend(puns);
            }
        }

        match &binder.kind {
            BinderKind::Typed { binder, .. } | BinderKind::Named { binder, .. } => {
                pending.push(*binder);
            }
            BinderKind::Array { elements: children }
            | BinderKind::Constructor { arguments: children, .. } => {
                pending.extend(children.iter());
            }
            BinderKind::Record { fields } => {
                let binders = fields.iter().filter_map(|field| match field {
                    RecordBinderField::Field { binder, .. } => Some(*binder),
                    RecordBinderField::Pun { .. } => None,
                });
                pending.extend(binders);
            }
            BinderKind::Error
            | BinderKind::Integer { .. }
            | BinderKind::Number { .. }
            | BinderKind::Variable
            | BinderKind::Wildcard
            | BinderKind::String { .. }
            | BinderKind::Char { .. }
            | BinderKind::Boolean { .. } => {}
        }
    }

    variables
}

fn enter_variable_skolems<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, binders: &[BinderId])
where
    Q: ExternalQueries,
{
    if checker.variable_skolems.is_empty() {
        return;
    }

    let variables = pattern_variables(checker.checked, checker.context, binders);
    let scopes =
        variables.iter().filter_map(|(variable, _)| checker.variable_skolems.get(variable));
    let scopes = scopes.flatten().copied().collect_vec();

    for scope in scopes {
        enter_scope(checker, scope);
    }
}

fn inspect_pattern_parts<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    parts: &[PatternPart],
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    for part in parts {
        let other_statements = parts.iter().filter(|other| other.pattern != part.pattern);
        let variables = iter::once(part).chain(other_statements).flat_map(|part| &part.variables);
        let scopes = variables.filter_map(|variable| checker.variable_skolems.get(variable));
        let mut scopes = scopes.flatten().copied().collect_vec();
        scopes.extend(covariant_skolems(checker, &part.variables));

        for &scope in &scopes {
            *checker.active.entry(scope).or_default() += 1;
        }

        inspect_type(checker, part.type_id, crumb);

        for &scope in &scopes {
            exit_scope(checker, scope);
        }
    }
}

fn covariant_skolems<'v, Q>(
    checker: &SkolemChecker<'_, '_, '_, Q>,
    variables: impl IntoIterator<Item = &'v PatternVariable>,
) -> FxHashSet<SkolemScope>
where
    Q: ExternalQueries,
{
    let mut covariant = FxHashSet::default();
    let mut invariant = FxHashSet::<Name>::default();

    for variable in variables {
        if let Some(variance) = checker.variable_variances.get(variable) {
            covariant.extend(&variance.covariant);
            invariant.extend(&variance.invariant);
        }
    }

    let covariant = covariant.into_iter().filter(|name| !invariant.contains(name));

    covariant.filter_map(Name::scope).collect()
}

fn variable_variances<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
) -> QueryResult<FxHashMap<PatternVariable, VariableVariance>>
where
    Q: ExternalQueries,
{
    let parts = state.pattern_parts.values().flatten();
    let variables = parts.flat_map(|part| &part.variables).copied();
    let variables = variables.collect::<FxHashSet<_>>();

    let mut variances = FxHashMap::default();
    if variables.is_empty() {
        return Ok(variances);
    }

    let pattern_scopes = state.owned_skolems.iter().filter_map(|(owner, owned)| {
        let is_pattern = matches!(owner, SkolemOwner::Binder(_));
        is_pattern.then_some(&owned.introduced)
    });
    let pattern_scopes = pattern_scopes.flatten().copied();
    let pattern_scopes = pattern_scopes.collect::<FxHashSet<_>>();

    let introducing_foralls = state.introducing_foralls.iter().filter(|forall| {
        let scope = forall.skolem.scope();
        scope.is_some_and(|scope| pattern_scopes.contains(&scope))
    });
    let introducing_foralls = introducing_foralls.copied().collect_vec();

    let mut pattern_skolems = FxHashSet::default();
    for IntroducingForall { skolem, binder, inner } in introducing_foralls {
        let bound = FxHashSet::from_iter([binder]);
        let inner = zonk::zonk(state, context, inner)?;
        let variance = type_variance(state, context, &bound, inner)?;
        if variance.invariant.is_empty() {
            pattern_skolems.insert(skolem);
        }
    }

    if pattern_skolems.is_empty() {
        return Ok(variances);
    }

    for variable in variables {
        let type_id = match variable {
            PatternVariable::Binder(binder) => {
                let Some(
                    lowering::BinderKind::Variable { .. } | lowering::BinderKind::Named { .. },
                ) = context.lowered.tree.get_binder_kind(binder)
                else {
                    continue;
                };
                state.checked.node_types.lookup_binder(binder)
            }
            PatternVariable::RecordPun(pun) => state.checked.node_types.lookup_pun(pun),
        };

        if let Some(type_id) = type_id {
            let variance = type_variance(state, context, &pattern_skolems, type_id)?;
            variances.insert(variable, variance);
        }
    }

    Ok(variances)
}

fn type_variance<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    names: &FxHashSet<Name>,
    type_id: TypeId,
) -> QueryResult<VariableVariance>
where
    Q: ExternalQueries,
{
    let mut variance = VariableVariance::default();
    let mut pending = vec![(type_id, true)];
    let mut visited = FxHashSet::default();

    while let Some((type_id, covariant)) = pending.pop() {
        if !context.lookup_type_flags(type_id).has_rigid() || !visited.insert((type_id, covariant))
        {
            continue;
        }

        let type_id = normalise::expand(state, context, type_id)?;
        match *context.lookup_type(type_id) {
            Type::Application(function, argument) => {
                let preserves = function == context.prim.array || function == context.prim.record;
                pending.push((function, false));
                pending.push((argument, covariant && preserves));
            }
            Type::Function(argument, result) => {
                pending.push((argument, false));
                pending.push((result, covariant));
            }
            Type::KindApplication(function, argument)
            | Type::Constrained(function, argument)
            | Type::ConstraintOrigin(function, argument)
            | Type::Kinded(function, argument) => {
                pending.push((function, false));
                pending.push((argument, false));
            }
            Type::Forall(binder, inner) => {
                let binder = context.lookup_forall_binder(binder);
                pending.push((binder.kind, false));
                pending.push((inner, covariant));
            }
            Type::Row(row) => {
                let row = context.lookup_row_type(row);
                pending.extend(row.fields.iter().map(|field| (field.id, covariant)));
                pending.extend(row.tail.map(|tail| (tail, false)));
            }
            Type::Services(set_id) => {
                let set = context.lookup_service_set(set_id);
                pending.extend(set.members.iter().map(|member| (member.service, false)));
                pending.extend(set.tail.map(|tail| (tail, false)));
            }
            Type::Rigid(name, _, kind) => {
                if names.contains(&name) {
                    if covariant && kind == context.prim.t {
                        variance.covariant.insert(name);
                    } else {
                        variance.invariant.insert(name);
                    }
                }
                pending.push((kind, false));
            }
            Type::Constructor(_, _)
            | Type::Synonym(_, _)
            | Type::Integer(_)
            | Type::String(_, _)
            | Type::Unification(_)
            | Type::Free(_)
            | Type::Unknown(_) => {}
        }
    }

    Ok(variance)
}

fn enter_binders<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, binders: &[BinderId])
where
    Q: ExternalQueries,
{
    for &binder in binders {
        enter_owner(checker, SkolemOwner::Binder(binder));
    }
}

fn enter_scope<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, scope: SkolemScope)
where
    Q: ExternalQueries,
{
    if checker.pass == Pass::Discovery {
        let locals = checker.locals.iter().map(|&local| (local, scope));
        checker.local_skolems.extend(locals);
    }

    activate_scope(checker, scope);
}

fn activate_scope<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, scope: SkolemScope)
where
    Q: ExternalQueries,
{
    *checker.active.entry(scope).or_default() += 1;
    checker.tasks.push(Task::ExitScope(scope));
}

fn exit_scope<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, scope: SkolemScope)
where
    Q: ExternalQueries,
{
    let count =
        checker.active.get_mut(&scope).expect("invariant violated: exited inactive skolem scope");
    *count -= 1;
    if *count == 0 {
        checker.active.remove(&scope);
    }
}

fn inspect_abstractions<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    abstractions: &[DeclarationAbstraction],
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    for abstraction in abstractions {
        match abstraction {
            DeclarationAbstraction::Type { binder, rigid } => {
                let binder = checker.context.lookup_forall_binder(*binder);
                inspect_type(checker, binder.kind, crumb);
                inspect_rigid_kind(checker, *rigid, crumb);
            }
            DeclarationAbstraction::Evidence { constraint, .. } => {
                inspect_evidence(checker, *constraint, crumb);
            }
            DeclarationAbstraction::Argument => {}
        }
    }
}

fn inspect_rigid_kind<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    rigid: TypeId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    if let Type::Rigid(_, _, kind) = *checker.context.lookup_type(rigid) {
        inspect_type(checker, kind, crumb);
    }
}

fn inspect_type<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    annotation: TypeId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    let local = checker.locals.last().copied();
    inspect_type_within(checker, annotation, crumb, local);
}

fn inspect_binder_type<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    annotation: TypeId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    if checker.matched_binders == 0 {
        inspect_type(checker, annotation, crumb);
    }
}

fn inspect_evidence<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    constraint: TypeId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    inspect_type_within(checker, constraint, crumb, None);
}

fn inspect_type_within<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    annotation: TypeId,
    crumb: ErrorCrumb,
    local: Option<LocalDeclarationId>,
) where
    Q: ExternalQueries,
{
    if checker.pass == Pass::Discovery || !has_scoped_rigid(checker, annotation) {
        return;
    }

    let mut pending = vec![annotation];
    let mut visited = FxHashSet::default();

    while let Some(type_id) = pending.pop() {
        if !has_scoped_rigid(checker, type_id) || !visited.insert(type_id) {
            continue;
        }

        match *checker.context.lookup_type(type_id) {
            Type::Application(function, argument)
            | Type::KindApplication(function, argument)
            | Type::Constrained(function, argument)
            | Type::ConstraintOrigin(function, argument)
            | Type::Function(function, argument)
            | Type::Kinded(function, argument) => {
                pending.push(function);
                pending.push(argument);
            }
            Type::Forall(binder, inner) => {
                let binder = checker.context.lookup_forall_binder(binder);
                pending.push(binder.kind);
                pending.push(inner);
            }
            Type::Row(row) => {
                let row = checker.context.lookup_row_type(row);
                let fields = row.fields.iter().map(|field| field.id);
                pending.extend(fields);
                pending.extend(row.tail);
            }
            Type::Services(set_id) => {
                let set = checker.context.lookup_service_set(set_id);
                pending.extend(set.members.iter().map(|member| member.service));
                pending.extend(set.tail);
            }
            Type::Rigid(name, _, kind) => {
                if let Some(scope) = name.scope()
                    && checker.expected_skolems.contains(&scope)
                    && local.is_none_or(|local| {
                        checker.pass == Pass::Conservative
                            || checker.local_skolems.contains(&(local, scope))
                    })
                    && !checker.active.contains_key(&scope)
                    && checker.reported.insert(scope)
                {
                    let skolem = type_id;
                    let kind =
                        UnificationErrorKind::EscapedSkolem { skolem, type_id: annotation }.into();
                    let crumbs = checker.enclosing.iter().copied().chain([crumb]).dedup().collect();
                    checker.errors.push(CheckingError { kind, crumbs });
                }
                pending.push(kind);
            }
            Type::Constructor(_, _)
            | Type::Synonym(_, _)
            | Type::Integer(_)
            | Type::String(_, _)
            | Type::Unification(_)
            | Type::Free(_)
            | Type::Unknown(_) => {}
        }
    }
}

fn has_scoped_rigid<Q>(checker: &SkolemChecker<'_, '_, '_, Q>, type_id: TypeId) -> bool
where
    Q: ExternalQueries,
{
    // Only a scoped rigid variable can be an expected skolem. The audit does
    // not look through unification variables, so a type whose flags report no
    // scoped rigid variable cannot mention an expected skolem.
    let has_scoped_rigid = checker.context.lookup_type_flags(type_id).has_scoped_rigid();
    debug_assert!(
        has_scoped_rigid || !mentions_expected_skolem(checker, type_id),
        "invariant violated: a type without scoped rigids mentions an expected skolem",
    );
    has_scoped_rigid
}

fn mentions_expected_skolem<Q>(checker: &SkolemChecker<'_, '_, '_, Q>, type_id: TypeId) -> bool
where
    Q: ExternalQueries,
{
    let context = checker.context;
    let mut pending = vec![type_id];
    let mut visited = FxHashSet::default();

    while let Some(type_id) = pending.pop() {
        if !context.lookup_type_flags(type_id).has_rigid() || !visited.insert(type_id) {
            continue;
        }

        match *context.lookup_type(type_id) {
            Type::Application(function, argument)
            | Type::KindApplication(function, argument)
            | Type::Constrained(function, argument)
            | Type::ConstraintOrigin(function, argument)
            | Type::Function(function, argument)
            | Type::Kinded(function, argument) => {
                pending.push(function);
                pending.push(argument);
            }
            Type::Forall(binder, inner) => {
                let binder = context.lookup_forall_binder(binder);
                pending.push(binder.kind);
                pending.push(inner);
            }
            Type::Row(row) => {
                let row = context.lookup_row_type(row);
                let fields = row.fields.iter().map(|field| field.id);
                pending.extend(fields);
                pending.extend(row.tail);
            }
            Type::Services(set_id) => {
                let set = context.lookup_service_set(set_id);
                pending.extend(set.members.iter().map(|member| member.service));
                pending.extend(set.tail);
            }
            Type::Rigid(name, _, kind) => {
                if name.scope().is_some_and(|scope| checker.expected_skolems.contains(&scope)) {
                    return true;
                }
                pending.push(kind);
            }
            Type::Constructor(_, _)
            | Type::Synonym(_, _)
            | Type::Integer(_)
            | Type::String(_, _)
            | Type::Unification(_)
            | Type::Free(_)
            | Type::Unknown(_) => {}
        }
    }

    false
}

fn run_checker<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>)
where
    Q: ExternalQueries,
{
    while let Some(task) = checker.tasks.pop() {
        match task {
            Task::Term(declaration, crumb) => {
                checker.enclosing = Arc::from([crumb]);
                check_term(checker, declaration, crumb);
            }
            Task::Member(member, crumb) => check_member(checker, member, crumb),
            Task::Local(declaration) => check_local_declaration(checker, declaration),
            Task::Equation(equation, crumb) => check_equation(checker, equation, crumb),
            Task::Guarded(guarded, crumb) => check_guarded(checker, guarded, crumb),
            Task::GuardedAlternative(alternative, crumb) => {
                check_guarded_alternative(checker, alternative, crumb);
            }
            Task::Where(where_expression, crumb) => {
                check_where(checker, where_expression, crumb);
            }
            Task::Alternative(alternative, crumb) => {
                check_alternative(checker, alternative, crumb);
            }
            Task::Updates(updates, crumb) => check_updates(checker, updates, crumb),
            Task::Binder(binder, crumb) => check_binder(checker, binder, crumb),
            Task::Expression(expression, crumb) => {
                check_expression(checker, expression, crumb);
            }
            Task::ExitScope(scope) => exit_scope(checker, scope),
            Task::ExitMatched => {
                checker.matched_binders -= 1;
            }
            Task::ExitLocal => {
                checker.locals.pop();
            }
        }
    }
}

fn leading_scopes<Q>(
    context: &CheckContext<Q>,
    mut type_id: TypeId,
) -> impl Iterator<Item = SkolemScope>
where
    Q: ExternalQueries,
{
    iter::from_fn(move || {
        let Type::Forall(binder, inner) = *context.lookup_type(type_id) else { return None };
        let binder = context.lookup_forall_binder(binder);
        let scope = binder.name.scope()?;
        type_id = inner;
        Some(scope)
    })
}
