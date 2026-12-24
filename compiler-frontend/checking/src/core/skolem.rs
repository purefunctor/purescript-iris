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
//! - the patterns and bodies of a recursive declaration without a signature own
//!   the skolems from comparing its inferred type with the type of its uses,
//!   but nothing owns them if it is a local without arguments.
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
//! variable mentions.
//!
//! A skolem owned by a pattern may also appear in the body of any `ado` that
//! binds or runs an action, and in the patterns of its statements, if the
//! forall that it comes from binds a variable of kind `Type`, and mentions it
//! only as the element of an array, the field of a record, or the result of a
//! function.
//!
//! Inside a local declaration, types are checked only for skolems introduced
//! by that declaration, by the signature of a declaration in a top-level group
//! of several declarations, by comparing the inferred type of a recursive
//! declaration with the type of its uses, or by a local signature as described
//! below. Constraints are checked for every skolem not described below.
//!
//! The variables of a local signature or annotated body are checked if the
//! solution of an older unification variable mentions them. They may appear
//! outside of that declaration in these types only:
//! - as in `purs`, the type of a pattern, of a local without a signature, of
//!   its whole definition, and of a matched expression. If the definition is a
//!   polymorphic name, its type may mention them where it is instantiated. If
//!   it is a call, they may not appear in the types of its function and
//!   argument;
//! - as in `purs`, the types in the bindings of an inferred `let` whose body
//!   names that declaration, directly or through other locals. The bindings
//!   up to the last pattern are excluded, and so is a `let` that is the whole
//!   definition of a local without arguments, or a matched expression;
//! - unlike in `purs`, the types inside a local function that could be
//!   generalised over them. It could, unless it encloses that declaration, or
//!   uses a variable from outside of itself that mentions them in its type and
//!   could not be generalised either.

mod functions;

use std::sync::Arc;
use std::{iter, mem};

use building_types::QueryResult;
use itertools::Itertools;
use lowering::TermVariableResolution;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::context::CheckContext;
use crate::core::skolem::functions::{LocalFunctions, LocalVariable};
use crate::core::{Name, SkolemScope, Type, TypeId, generalise, normalise, zonk};
use crate::error::{CheckingError, ErrorCrumb, ErrorKind, UnificationErrorKind};
use crate::source::binding_groups::AnnotatedBody;
use crate::state::{
    CheckState, IntroducingForall, OwnedSkolems, PatternPart, PatternVariable, SkolemOwner,
};
use crate::tree::{
    BinderId, BinderKind, BinderSource, CaseAlternative, DeclarationAbstraction, Equation,
    ExpressionId, ExpressionKind, ExpressionSource, GuardedAlternative, GuardedExpression,
    InstanceDeclaration, InstanceImplementation, InstanceMember, LetBindingChunk, LetBindings,
    LocalDeclaration, LocalDeclarationId, PatternGuard, RecordBinderField, RecordExpressionField,
    RecordExpressionUpdate, TermDeclaration, TermDeclarationKind, VariableResolution,
    WhereExpression,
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
    ExitAdo,
    ExitLocal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    Conservative,
    Discovery,
    Precise,
}

#[derive(Clone, Copy)]
enum Inspection {
    Constraint,
    Judgment,
    Declaration,
    Signature,
}

struct Escape {
    scope: SkolemScope,
    function: Option<LocalDeclarationId>,
    error: CheckingError,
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
    peer_skolems: &'c FxHashSet<SkolemScope>,
    escaping_skolems: &'c FxHashSet<SkolemScope>,
    annotated_expressions: &'c FxHashSet<ExpressionId>,
    unchecked_expressions: FxHashSet<ExpressionId>,
    inferred_bodies: FxHashSet<ExpressionId>,
    defining_bodies: FxHashSet<ExpressionId>,
    tasks: Vec<Task<'c>>,
    locals: Vec<LocalDeclarationId>,
    active: FxHashMap<SkolemScope, u32>,
    matched_binders: u32,
    ado_depth: u32,
    variable_skolems: FxHashMap<PatternVariable, Vec<SkolemScope>>,
    covariant_scopes: &'c FxHashSet<SkolemScope>,
    reported: FxHashSet<SkolemScope>,
    local_functions: LocalFunctions,
    inspected: FxHashSet<(SkolemScope, Option<LocalDeclarationId>)>,
    escapes: Vec<Escape>,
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
    expected_skolems.extend(&state.peer_skolems);
    expected_skolems.extend(&state.escaping_skolems);

    if expected_skolems.is_empty() {
        return Ok(());
    }

    let covariant_scopes = covariant_scopes(state, context)?;
    let mut checker =
        new_checker(state, context, &expected_skolems, &covariant_scopes, Pass::Conservative);
    run_checker(&mut checker);

    if !checker.errors.is_empty() && !state.checked.tree.arena.lets.is_empty() {
        let mut discovery =
            new_checker(state, context, &expected_skolems, &covariant_scopes, Pass::Discovery);
        run_checker(&mut discovery);

        checker = new_checker(state, context, &expected_skolems, &covariant_scopes, Pass::Precise);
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
    covariant_scopes: &'c FxHashSet<SkolemScope>,
    pass: Pass,
) -> SkolemChecker<'c, 'context, 'queries, Q>
where
    Q: ExternalQueries,
{
    let CheckState {
        checked,
        judgments,
        owned_skolems,
        peer_skolems,
        escaping_skolems,
        annotated_expressions,
        inferred_bodies,
        pattern_parts,
        ..
    } = state;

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

    let inferred_bodies = if escaping_skolems.is_empty() {
        FxHashSet::default()
    } else {
        inferred_bodies.iter().copied().collect()
    };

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
        peer_skolems,
        escaping_skolems,
        annotated_expressions,
        unchecked_expressions: FxHashSet::default(),
        inferred_bodies,
        defining_bodies: FxHashSet::default(),
        tasks: declaration_tasks(checked),
        locals: Vec::new(),
        active: FxHashMap::default(),
        matched_binders: 0,
        ado_depth: 0,
        variable_skolems,
        covariant_scopes,
        reported,
        local_functions: LocalFunctions::default(),
        inspected: FxHashSet::default(),
        escapes: Vec::new(),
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
    let checked = checker.checked;
    let declaration = &checked.tree[declaration_id];

    let variable = LocalVariable::Declaration(declaration_id);
    enter_local_variable(checker, variable, declaration.type_id);

    if !checker.escaping_skolems.is_empty() && is_function(checked, declaration) {
        checker.local_functions.insert_function(declaration_id);
    }

    checker.locals.push(declaration_id);
    checker.tasks.push(Task::ExitLocal);

    let crumb = ErrorCrumb::CheckingLetName(declaration.source);

    inspect_abstractions(checker, &declaration.value.abstractions, crumb);

    if checker.escaping_skolems.is_empty() || is_annotated(checker, declaration) {
        inspect_type(checker, declaration.type_id, crumb);
    } else {
        enter_local_definition(checker, declaration);
        inspect_declared_type(checker, declaration.type_id, crumb);
    }

    let equations =
        declaration.value.equations.iter().map(|equation| Task::Equation(equation, crumb));
    checker.tasks.extend(equations);
}

fn is_function(checked: &CheckedModule, declaration: &LocalDeclaration) -> bool {
    let is_lambda = |expression| {
        let definition = without_evidence(checked, expression);
        matches!(checked.tree[definition].kind, ExpressionKind::Lambda { .. })
    };

    declaration.value.equations.iter().all(|equation| {
        let alternatives = &equation.guarded_expression.alternatives;

        !equation.binders.is_empty()
            || matches!(
                alternatives.as_ref(),
                [GuardedAlternative { pattern_guards, where_expression }]
                    if pattern_guards.is_empty()
                        && where_expression.bindings.chunks.is_empty()
                        && is_lambda(where_expression.expression)
            )
    })
}

fn enter_local_variable<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    variable: LocalVariable,
    type_id: TypeId,
) where
    Q: ExternalQueries,
{
    if !checker.escaping_skolems.is_empty() {
        let mut mentioned = mentioned_scopes(checker.context, type_id);
        mentioned.retain(|scope| checker.escaping_skolems.contains(scope));
        checker.local_functions.insert_binding(variable, &checker.locals, mentioned);
    }
}

fn enter_reference<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, resolution: VariableResolution)
where
    Q: ExternalQueries,
{
    if checker.escaping_skolems.is_empty() {
        return;
    }

    let variable = match resolution {
        VariableResolution::Source(TermVariableResolution::Let(source)) => {
            checker.checked.tree.lookup_let(source).map(LocalVariable::Declaration)
        }
        VariableResolution::Source(resolution) => {
            pattern_variable(resolution).map(LocalVariable::Pattern)
        }
        VariableResolution::Generated(binder) => Some(LocalVariable::Generated(binder)),
    };

    if let Some(variable) = variable {
        checker.local_functions.insert_reference(variable, &checker.locals);
    }
}

fn is_annotated<Q>(checker: &SkolemChecker<'_, '_, '_, Q>, declaration: &LocalDeclaration) -> bool
where
    Q: ExternalQueries,
{
    let lowered = &checker.context.lowered.tree;

    lowered.get_let_binding(declaration.source).is_some_and(|binding| {
        binding.signature.is_some()
            || AnnotatedBody::find(checker.context, &binding.equations).is_some()
    })
}

fn enter_local_definition<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    declaration: &LocalDeclaration,
) where
    Q: ExternalQueries,
{
    let [equation] = declaration.value.equations.as_ref() else { return };
    let [alternative] = equation.guarded_expression.alternatives.as_ref() else { return };

    if !alternative.pattern_guards.is_empty() {
        return;
    }

    if equation.binders.is_empty() {
        enter_where_definition(checker, &alternative.where_expression);
    } else {
        enter_bound_name(checker, &alternative.where_expression);
    }
}

fn enter_where_definition<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    where_expression: &WhereExpression,
) where
    Q: ExternalQueries,
{
    if checker.escaping_skolems.is_empty() {
        return;
    }

    enter_defining_where(checker, where_expression);

    let WhereExpression { bindings, expression } = where_expression;

    if bindings.chunks.is_empty() {
        enter_definition(checker, *expression);
    } else {
        enter_bound_name(checker, where_expression);
    }
}

fn enter_bound_name<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    where_expression: &WhereExpression,
) where
    Q: ExternalQueries,
{
    let WhereExpression { bindings, expression } = where_expression;

    if bindings.binds_only_names() {
        enter_name(checker, *expression);
    }
}

fn enter_definition<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, expression: ExpressionId)
where
    Q: ExternalQueries,
{
    let checked = checker.checked;

    if checker.escaping_skolems.is_empty() {
        return;
    }

    if evidence_applications(checked, expression)
        .any(|expression| checker.annotated_expressions.contains(&expression))
    {
        enter_name(checker, expression);
        return;
    }

    checker.unchecked_expressions.extend(evidence_applications(checked, expression));

    match &checked.tree[expression].kind {
        ExpressionKind::IfThenElse { then, else_, .. } => {
            enter_name(checker, *then);
            enter_name(checker, *else_);
        }
        ExpressionKind::Lambda { binders, expression } if binds_one_variable(checked, binders) => {
            enter_name(checker, *expression);
        }
        _ => enter_name(checker, expression),
    }
}

fn binds_one_variable(checked: &CheckedModule, binders: &[BinderId]) -> bool {
    let [binder] = binders else { return false };
    matches!(checked.tree[*binder].kind, BinderKind::Variable)
}

fn enter_name<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, expression: ExpressionId)
where
    Q: ExternalQueries,
{
    if checker.escaping_skolems.is_empty() {
        return;
    }

    let checked = checker.checked;

    let enclosing = iter::successors(Some(expression), |&expression| {
        let expression = without_evidence(checked, expression);
        let ExpressionKind::Let { bindings, expression } = &checked.tree[expression].kind else {
            return None;
        };
        bindings.binds_only_names().then_some(*expression)
    });

    let enclosing = enclosing.collect_vec();

    if let Some(&expression) = enclosing.last()
        && is_polymorphic(checker, expression)
    {
        let expressions = enclosing.iter();
        let expressions =
            expressions.flat_map(|&expression| evidence_applications(checked, expression));

        let instantiated = expressions.filter(|&expression| {
            matches!(
                checked.tree[expression].kind,
                ExpressionKind::EvidenceApplication { .. } | ExpressionKind::Let { .. }
            )
        });

        let instantiated = instantiated.collect_vec();

        if !instantiated.iter().any(|expression| checker.annotated_expressions.contains(expression))
        {
            checker.unchecked_expressions.extend(instantiated);
        }
    }
}

fn is_polymorphic<Q>(checker: &SkolemChecker<'_, '_, '_, Q>, expression: ExpressionId) -> bool
where
    Q: ExternalQueries,
{
    let checked = checker.checked;

    if let ExpressionKind::EvidenceApplication { .. } = checked.tree[expression].kind {
        return true;
    }

    let type_id = checker.context.lookup_type(checked.tree[expression].type_id);
    matches!(type_id, Type::Forall(_, _) | Type::Constrained(_, _))
}

fn evidence_applications(
    checked: &CheckedModule,
    expression: ExpressionId,
) -> impl Iterator<Item = ExpressionId> {
    iter::successors(Some(expression), |&expression| match checked.tree[expression].kind {
        ExpressionKind::EvidenceApplication { function, .. } => Some(function),
        _ => None,
    })
}

fn without_evidence(checked: &CheckedModule, expression: ExpressionId) -> ExpressionId {
    evidence_applications(checked, expression).last().unwrap_or(expression)
}

fn instantiated_type(checked: &CheckedModule, expression: ExpressionId) -> TypeId {
    let expression = &checked.tree[expression];

    let instantiated = expression.source.and_then(|source| match source {
        ExpressionSource::Expression(source) => checked.node_types.lookup_expression(source),
        ExpressionSource::DoStatement(_) => None,
    });

    instantiated.unwrap_or(expression.type_id)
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
                enter_definition(checker, *expression);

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
    check_bindings(checker, &where_expression.bindings, where_expression.expression, crumb);
    checker.tasks.push(Task::Expression(where_expression.expression, crumb));
}

fn check_bindings<'c, Q>(
    checker: &mut SkolemChecker<'c, '_, '_, Q>,
    bindings: &'c LetBindings,
    body: ExpressionId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    let mut chunks = bindings.chunks.iter();
    let last_pattern = chunks.rposition(|chunk| !matches!(chunk, LetBindingChunk::Names { .. }));
    let enclosed = last_pattern.map_or(0, |index| index + 1);

    for (index, chunk) in bindings.chunks.iter().enumerate() {
        if index == enclosed {
            enter_named_signature(checker, body);
        }

        match chunk {
            LetBindingChunk::Pattern { binder, where_expression, .. } => {
                enter_where_definition(checker, where_expression);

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

fn enter_defining_where<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    where_expression: &WhereExpression,
) where
    Q: ExternalQueries,
{
    let WhereExpression { bindings, expression } = where_expression;

    if bindings.chunks.is_empty() {
        enter_defining_let(checker, *expression);
    } else {
        checker.defining_bodies.insert(without_evidence(checker.checked, *expression));
    }
}

fn enter_defining_let<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, expression: ExpressionId)
where
    Q: ExternalQueries,
{
    if checker.escaping_skolems.is_empty() {
        return;
    }

    let checked = checker.checked;

    let definition = without_evidence(checked, expression);
    if let ExpressionKind::Let { expression, .. } = checked.tree[definition].kind {
        checker.defining_bodies.insert(without_evidence(checked, expression));
    }
}

fn enter_named_signature<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>, body: ExpressionId)
where
    Q: ExternalQueries,
{
    let checked = checker.checked;

    if checker.escaping_skolems.is_empty()
        || !evidence_applications(checked, body)
            .any(|expression| checker.inferred_bodies.contains(&expression))
        || checker.defining_bodies.contains(&without_evidence(checked, body))
    {
        return;
    }

    let mut visited = FxHashSet::default();
    let mut named = named_local(checker, body);

    while let Some(declaration) = named
        && visited.insert(declaration.source)
    {
        if is_annotated(checker, declaration) {
            enter_signature(checker, &declaration.value.abstractions);
            return;
        }

        named = match declaration.value.equations.as_ref() {
            [equation] if equation.binders.is_empty() => {
                match equation.guarded_expression.alternatives.as_ref() {
                    [alternative]
                        if alternative.pattern_guards.is_empty()
                            && alternative.where_expression.bindings.binds_only_names() =>
                    {
                        named_local(checker, alternative.where_expression.expression)
                    }
                    _ => None,
                }
            }
            _ => None,
        };
    }
}

fn enter_signature<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    abstractions: &[DeclarationAbstraction],
) where
    Q: ExternalQueries,
{
    for abstraction in abstractions {
        let DeclarationAbstraction::Type { rigid, .. } = abstraction else { return };

        if let Type::Rigid(name, _, _) = *checker.context.lookup_type(*rigid)
            && let Some(scope) = name.scope()
        {
            enter_scope(checker, scope);
        }
    }
}

fn named_local<'c, Q>(
    checker: &SkolemChecker<'c, '_, '_, Q>,
    expression: ExpressionId,
) -> Option<&'c LocalDeclaration>
where
    Q: ExternalQueries,
{
    let checked = checker.checked;
    let mut body = expression;

    while let ExpressionKind::Let { bindings, expression } =
        &checked.tree[without_evidence(checked, body)].kind
        && bindings.binds_only_names()
    {
        body = *expression;
    }

    if evidence_applications(checked, body)
        .any(|expression| checker.annotated_expressions.contains(&expression))
    {
        return None;
    }

    let ExpressionKind::Variable {
        resolution: VariableResolution::Source(TermVariableResolution::Let(source)),
    } = checked.tree[without_evidence(checked, body)].kind
    else {
        return None;
    };

    let declaration = checked.tree.lookup_let(source)?;
    Some(&checked.tree[declaration])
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

    if !checker.escaping_skolems.is_empty() {
        enter_local_variable(checker, LocalVariable::Generated(binder_id), binder.type_id);

        for (variable, type_id) in pattern_variables(checked, checker.context, &[binder_id]) {
            enter_local_variable(checker, LocalVariable::Pattern(variable), type_id);
        }
    }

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
        if checker.unchecked_expressions.contains(&expression_id) {
            inspect_declared_type(checker, expression.type_id, crumb);
        } else {
            inspect_type(checker, expression.type_id, crumb);
        }
    }

    match &expression.kind {
        ExpressionKind::Error
        | ExpressionKind::String { .. }
        | ExpressionKind::Char { .. }
        | ExpressionKind::Boolean { .. }
        | ExpressionKind::Integer { .. }
        | ExpressionKind::Number { .. }
        | ExpressionKind::Constructor { .. } => {}
        ExpressionKind::Variable { resolution } | ExpressionKind::RecordPun { resolution, .. } => {
            enter_reference(checker, *resolution);
        }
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
                    RecordExpressionField::Field { expression, .. } => *expression,
                    RecordExpressionField::Pun { expression, .. } => {
                        inspect_record_pun(checker, *expression, crumb);
                        *expression
                    }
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

            inspect_application(checker, expression_id, *function, *argument, crumb);

            checker.tasks.push(Task::Expression(*function, crumb));
            checker.tasks.push(Task::Expression(*argument, crumb));
        }
        ExpressionKind::EvidenceApplication { function, constraint, .. } => {
            if !matched {
                inspect_evidence(checker, *constraint, crumb);
            }

            if !checker.unchecked_expressions.contains(&expression_id) {
                inspect_type_with(checker, expression.type_id, crumb, Inspection::Signature);
            }

            checker.tasks.push(Task::Expression(*function, crumb));
        }
        ExpressionKind::EvidenceAbstraction { binder, expression } => {
            inspect_evidence(checker, checked.evidence[*binder].constraint, crumb);
            checker.tasks.push(Task::Expression(*expression, crumb));
        }
        ExpressionKind::Lambda { binders, expression } => {
            if let Some(parts) = checker.pattern_parts.get(&expression_id) {
                checker.ado_depth += 1;
                checker.tasks.push(Task::ExitAdo);

                inspect_pattern_parts(checker, parts, crumb);
                enter_variable_skolems(checker, binders);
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
            for &scrutinee in scrutinees.iter() {
                enter_defining_let(checker, scrutinee);
                enter_definition(checker, scrutinee);

                if let ExpressionKind::Variable { resolution } = checked.tree[scrutinee].kind {
                    enter_reference(checker, resolution);
                }
            }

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
            check_bindings(checker, bindings, *expression, crumb);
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
        let scopes = scopes.flatten().copied().collect_vec();

        for &scope in &scopes {
            *checker.active.entry(scope).or_default() += 1;
        }

        inspect_type(checker, part.type_id, crumb);

        for &scope in &scopes {
            exit_scope(checker, scope);
        }
    }
}

fn covariant_scopes<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
) -> QueryResult<FxHashSet<SkolemScope>>
where
    Q: ExternalQueries,
{
    let mut covariant = FxHashSet::default();
    if state.pattern_parts.is_empty() {
        return Ok(covariant);
    }

    let pattern_scopes = state.owned_skolems.iter().filter_map(|(owner, owned)| {
        let is_pattern = matches!(owner, SkolemOwner::Binder(_));
        is_pattern.then_some(&owned.introduced)
    });
    let pattern_scopes = pattern_scopes.flatten().copied();
    let pattern_scopes = pattern_scopes.collect::<FxHashSet<_>>();

    let introducing_foralls = state.introducing_foralls.iter().filter_map(|forall| {
        let scope = forall.skolem.scope()?;
        pattern_scopes.contains(&scope).then_some((scope, *forall))
    });
    let introducing_foralls = introducing_foralls.collect_vec();

    for (scope, IntroducingForall { binder, inner, .. }) in introducing_foralls {
        let inner = zonk::zonk(state, context, inner)?;
        if is_covariant(state, context, binder, inner)? {
            covariant.insert(scope);
        }
    }

    Ok(covariant)
}

fn is_covariant<Q>(
    state: &mut CheckState,
    context: &CheckContext<Q>,
    variable: Name,
    type_id: TypeId,
) -> QueryResult<bool>
where
    Q: ExternalQueries,
{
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
                if name == variable {
                    let kind = normalise::expand(state, context, kind)?;
                    if !(covariant && kind == context.prim.t) {
                        return Ok(false);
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

    Ok(true)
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
                if let Type::Rigid(name, _, _) = *checker.context.lookup_type(*rigid)
                    && let Some(scope) = name.scope()
                {
                    enter_scope(checker, scope);

                    if checker.escaping_skolems.contains(&scope) {
                        checker.local_functions.insert_signature(scope, &checker.locals);
                    }
                }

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
    inspect_type_with(checker, annotation, crumb, Inspection::Judgment);
}

fn inspect_declared_type<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    annotation: TypeId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    inspect_type_with(checker, annotation, crumb, Inspection::Declaration);
}

fn inspect_record_pun<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    expression: ExpressionId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    let checked = checker.checked;

    let type_id = checked.tree[expression].type_id;
    inspect_type_with(checker, type_id, crumb, Inspection::Signature);
}

fn inspect_application<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    application: ExpressionId,
    function: ExpressionId,
    argument: ExpressionId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    if checker.escaping_skolems.is_empty() {
        return;
    }

    let checked = checker.checked;

    if let ExpressionKind::EvidenceApplication { .. } = checked.tree[function].kind {
        checker.unchecked_expressions.extend(evidence_applications(checked, function));
    }

    if checker.unchecked_expressions.contains(&application) {
        for expression in [argument, without_evidence(checked, function)] {
            let type_id = instantiated_type(checked, expression);
            inspect_type_with(checker, type_id, crumb, Inspection::Signature);
        }
    } else {
        let type_id = checked.tree[application].type_id;
        inspect_type_with(checker, type_id, crumb, Inspection::Signature);
    }
}

fn inspect_binder_type<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    annotation: TypeId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    if checker.matched_binders == 0 {
        inspect_declared_type(checker, annotation, crumb);
    }
}

fn inspect_evidence<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    constraint: TypeId,
    crumb: ErrorCrumb,
) where
    Q: ExternalQueries,
{
    inspect_type_with(checker, constraint, crumb, Inspection::Constraint);
}

#[inline]
fn inspect_type_with<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    annotation: TypeId,
    crumb: ErrorCrumb,
    inspection: Inspection,
) where
    Q: ExternalQueries,
{
    if let Inspection::Signature = inspection
        && checker.escaping_skolems.is_empty()
    {
        return;
    }

    if checker.pass == Pass::Discovery || !has_scoped_rigid(checker, annotation) {
        return;
    }

    inspect_scoped_type(checker, annotation, crumb, inspection);
}

fn inspect_scoped_type<Q>(
    checker: &mut SkolemChecker<'_, '_, '_, Q>,
    annotation: TypeId,
    crumb: ErrorCrumb,
    inspection: Inspection,
) where
    Q: ExternalQueries,
{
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
                    && is_inspected(checker, inspection, scope)
                    && !checker.active.contains_key(&scope)
                    && !(checker.ado_depth > 0 && checker.covariant_scopes.contains(&scope))
                    && !checker.reported.contains(&scope)
                    && let function = checker.local_functions.innermost(&checker.locals)
                    && checker.inspected.insert((scope, function))
                {
                    let skolem = type_id;
                    let kind =
                        UnificationErrorKind::EscapedSkolem { skolem, type_id: annotation }.into();
                    let crumbs = checker.enclosing.iter().copied().chain([crumb]).dedup().collect();
                    let error = CheckingError { kind, crumbs };
                    checker.escapes.push(Escape { scope, function, error });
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

fn is_inspected<Q>(
    checker: &SkolemChecker<'_, '_, '_, Q>,
    inspection: Inspection,
    scope: SkolemScope,
) -> bool
where
    Q: ExternalQueries,
{
    let from_signature = checker.escaping_skolems.contains(&scope);

    match inspection {
        Inspection::Constraint => !from_signature,
        Inspection::Judgment if from_signature => true,
        Inspection::Judgment | Inspection::Declaration => {
            let introduced_within = checker.peer_skolems.contains(&scope)
                || checker.locals.last().is_none_or(|&local| {
                    checker.pass == Pass::Conservative
                        || checker.local_skolems.contains(&(local, scope))
                });

            !from_signature && introduced_within
        }
        Inspection::Signature => from_signature,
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
    let mentioned = mentioned_scopes(checker.context, type_id);
    mentioned.iter().any(|scope| checker.expected_skolems.contains(scope))
}

fn mentioned_scopes<Q>(context: &CheckContext<Q>, type_id: TypeId) -> FxHashSet<SkolemScope>
where
    Q: ExternalQueries,
{
    let mut mentioned = FxHashSet::default();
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
                mentioned.extend(name.scope());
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

    mentioned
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
            Task::ExitAdo => {
                checker.ado_depth -= 1;
            }
            Task::ExitLocal => {
                checker.locals.pop();
            }
        }
    }

    report_escapes(checker);
}

fn report_escapes<Q>(checker: &mut SkolemChecker<'_, '_, '_, Q>)
where
    Q: ExternalQueries,
{
    if checker.escapes.is_empty() {
        return;
    }

    let generalised = checker.local_functions.generalised();
    let escapes = mem::take(&mut checker.escapes);

    let escapes = escapes.into_iter().filter(|Escape { scope, function, .. }| {
        !function.is_some_and(|function| generalised.is_generalised_within(function, *scope))
            && checker.reported.insert(*scope)
    });

    let errors = escapes.map(|Escape { error, .. }| error);
    checker.errors.extend(errors);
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
