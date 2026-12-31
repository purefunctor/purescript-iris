use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::sync::Arc;

use building_types::{QueryResult, Severity};
use files::{FileId, ForeignFileCandidates, ForeignSourceKind};
use foreign_types::ForeignBinding;
use indexing::{IndexedModule, IndexedTermItemKind, TermItemId};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    ArrowFunctionExpression, AssignmentTargetPropertyIdentifier, BindingPattern, Declaration,
    Expression, FormalParameters, Function, IdentifierReference, SimpleAssignmentTarget, Statement,
    ThisExpression, VariableDeclarationKind,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::SourceType;
use oxc_syntax::module_record::{ExportEntry, ExportExportName, ExportLocalName};
use smol_str::SmolStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignModule {
    pub exports: BTreeSet<SmolStr>,
    pub bindings: BTreeMap<SmolStr, ForeignBinding>,
    pub errors: Arc<[Arc<str>]>,
}

impl ForeignModule {
    pub fn binding(&self, name: &str) -> ForeignBinding {
        self.bindings.get(name).copied().unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignValidation {
    pub errors: Arc<[ForeignError]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForeignError {
    MissingModule { declaration: TermItemId, name: SmolStr },
    AmbiguousModule { declaration: TermItemId },
    MissingImplementation { declaration: TermItemId, name: SmolStr },
    Parse { declaration: TermItemId, message: Arc<str> },
}

impl ForeignError {
    pub fn severity(&self) -> Severity {
        match self {
            ForeignError::Parse { .. } => Severity::Warning,
            ForeignError::MissingModule { .. }
            | ForeignError::AmbiguousModule { .. }
            | ForeignError::MissingImplementation { .. } => Severity::Error,
        }
    }
}

pub trait ForeignQueries {
    fn foreign_validation(&self, id: FileId) -> QueryResult<Arc<ForeignValidation>>;
}

pub fn parse_module(kind: ForeignSourceKind, content: &str) -> ForeignModule {
    let allocator = Allocator::default();
    let source_type = match kind {
        ForeignSourceKind::JavaScript => SourceType::mjs(),
        ForeignSourceKind::Jsx => SourceType::jsx(),
    };
    let parsed = Parser::new(&allocator, content, source_type).parse();

    let errors = parsed.diagnostics.into_iter().map(|diagnostic| diagnostic.to_string().into());
    let errors: Arc<[_]> = errors.collect();
    if !errors.is_empty() {
        return ForeignModule { exports: BTreeSet::new(), bindings: BTreeMap::new(), errors };
    }

    let local_exports = parsed.module_record.local_export_entries.iter();
    let indirect_exports = parsed.module_record.indirect_export_entries.iter();
    let entries = iter::chain(local_exports, indirect_exports);
    let exports = entries.filter_map(export_name);
    let exports = exports.collect();

    let mut functions = BTreeMap::new();
    let mut aliases = BTreeMap::new();
    let mut variables = BTreeSet::new();
    let mut locals = BTreeMap::<&str, ForeignBinding>::new();

    for statement in &parsed.program.body {
        let declaration = match statement {
            Statement::ExportDeclaration(export) => Some(&export.declaration),
            _ => statement.as_declaration(),
        };
        let declaration = match declaration {
            Some(Declaration::VariableDeclaration(declaration)) => declaration,
            Some(Declaration::FunctionDeclaration(function)) => {
                let Some(id) = &function.id else { continue };
                let prefix = if simple_function(function)
                    && let Some(body) = &function.body
                    && let [Statement::ReturnStatement(return_statement)] =
                        body.statements.as_slice()
                    && let Some(value) = &return_statement.argument
                    && is_closure(value)
                {
                    1 + pure_prefix(value, &variables)
                } else {
                    0
                };

                let binding = ForeignBinding {
                    stable: true,
                    receiver_independent: receiver_independent_function(function),
                    pure_prefix: prefix,
                    forwarding_arity: None,
                };
                functions.insert(SmolStr::new(id.name.as_str()), binding);
                continue;
            }
            _ => {
                aliases.clear();
                continue;
            }
        };

        if declaration.kind.is_using() {
            aliases.clear();
            continue;
        }

        for variable in &declaration.declarations {
            let (BindingPattern::BindingIdentifier(id), Some(value)) =
                (&variable.id, &variable.init)
            else {
                aliases.clear();
                continue;
            };

            if declaration.kind == VariableDeclarationKind::Var {
                variables.insert(id.name.as_str());
            }

            let prefix = match value.without_parentheses() {
                Expression::Identifier(reference) => {
                    aliases.get(reference.name.as_str()).copied().unwrap_or(0)
                }
                value => pure_prefix(value, &variables),
            };

            if declaration.kind == VariableDeclarationKind::Const {
                let receiver_independent = match value.without_parentheses() {
                    Expression::ArrowFunctionExpression(_) => true,
                    Expression::FunctionExpression(function) => {
                        receiver_independent_function(function)
                    }
                    Expression::Identifier(reference) => locals
                        .get(reference.name.as_str())
                        .is_some_and(|binding| binding.receiver_independent),
                    _ => false,
                };

                let binding = ForeignBinding {
                    stable: true,
                    receiver_independent,
                    pure_prefix: prefix,
                    forwarding_arity: forwarding_arity(value),
                };
                locals.insert(id.name.as_str(), binding);
            }

            if prefix == 0 {
                aliases.clear();
            } else {
                aliases.insert(id.name.as_str(), prefix);
            }
        }
    }

    if !functions.is_empty() {
        StableFunctions { inner: &mut functions }.visit_program(&parsed.program);
    }

    let mut bindings = BTreeMap::new();
    for entry in &parsed.module_record.local_export_entries {
        let ExportLocalName::Name(local) = &entry.local_name else { continue };
        let Some(name) = export_name(entry) else { continue };
        let local = local.name.as_str();
        if let Some(&binding) = locals.get(local).or_else(|| functions.get(local)) {
            bindings.insert(name, binding);
        }
    }

    ForeignModule { exports, bindings, errors }
}

#[derive(Default)]
struct ReceiverUse {
    observed: bool,
}

impl<'a> Visit<'a> for ReceiverUse {
    fn visit_this_expression(&mut self, _: &ThisExpression) {
        self.observed = true;
    }

    fn visit_identifier_reference(&mut self, reference: &IdentifierReference<'a>) {
        self.observed |= reference.name == "eval";
    }
}

fn receiver_independent_function(function: &Function<'_>) -> bool {
    let Some(body) = &function.body else { return false };
    let mut receiver = ReceiverUse::default();
    receiver.visit_formal_parameters(&function.params);
    receiver.visit_function_body(body);
    !receiver.observed
}

struct StableFunctions<'a> {
    inner: &'a mut BTreeMap<SmolStr, ForeignBinding>,
}

impl<'a> Visit<'a> for StableFunctions<'_> {
    fn visit_identifier_reference(&mut self, reference: &IdentifierReference<'a>) {
        if reference.name == "eval" {
            self.inner.clear();
        }
    }

    fn visit_simple_assignment_target(&mut self, target: &SimpleAssignmentTarget<'a>) {
        if let SimpleAssignmentTarget::AssignmentTargetIdentifier(id) = target {
            self.inner.remove(id.name.as_str());
        }
        walk::walk_simple_assignment_target(self, target);
    }

    fn visit_assignment_target_property_identifier(
        &mut self,
        target: &AssignmentTargetPropertyIdentifier<'a>,
    ) {
        self.inner.remove(target.binding.name.as_str());
        walk::walk_assignment_target_property_identifier(self, target);
    }
}

fn simple_function(function: &Function<'_>) -> bool {
    !function.r#async && !function.generator && simple_parameters(&function.params)
}

fn simple_arrow(arrow: &ArrowFunctionExpression<'_>) -> bool {
    !arrow.r#async && simple_parameters(&arrow.params)
}

fn simple_parameters(parameters: &FormalParameters<'_>) -> bool {
    parameters.rest.is_none()
        && parameters.items.iter().all(|parameter| {
            parameter.initializer.is_none()
                && matches!(parameter.pattern, BindingPattern::BindingIdentifier(_))
        })
}

fn is_closure(value: &Expression<'_>) -> bool {
    matches!(
        value.without_parentheses(),
        Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)
    )
}

fn forwarding_arity(mut value: &Expression<'_>) -> Option<usize> {
    let mut names = Vec::new();
    loop {
        let (parameters, body, expression) = match value.without_parentheses() {
            Expression::FunctionExpression(function)
                if function.id.is_none() && simple_function(function) =>
            {
                (&function.params, function.body.as_deref(), None)
            }
            Expression::ArrowFunctionExpression(arrow) if simple_arrow(arrow) => {
                (&arrow.params, arrow.body.as_function_body(), arrow.get_expression())
            }
            _ => return None,
        };

        let [parameter] = parameters.items.as_slice() else { return None };
        let BindingPattern::BindingIdentifier(id) = &parameter.pattern else { return None };
        if names.contains(&id.name.as_str()) {
            return None;
        }
        names.push(id.name.as_str());

        value = expression.or_else(|| {
            let [Statement::ReturnStatement(return_statement)] = body?.statements.as_slice() else {
                return None;
            };
            return_statement.argument.as_ref()
        })?;

        let Expression::CallExpression(call) = value.without_parentheses() else { continue };
        let Expression::Identifier(callee) = &call.callee else { return None };
        let (function, parameters) = names.split_first()?;
        if call.optional || callee.name != *function || call.arguments.len() != parameters.len() {
            return None;
        }

        let forwarded = call.arguments.iter().zip(parameters).all(|(argument, name)| {
            matches!(argument.as_expression(), Some(Expression::Identifier(id)) if id.name == *name)
        });
        return forwarded.then_some(names.len());
    }
}

fn pure_prefix(mut value: &Expression<'_>, variables: &BTreeSet<&str>) -> usize {
    let mut prefix = 0;
    let mut arguments = Vec::new();

    loop {
        let (parameters, body, expression) = match value.without_parentheses() {
            Expression::FunctionExpression(function) if simple_function(function) => {
                (&function.params, function.body.as_deref(), None)
            }
            Expression::ArrowFunctionExpression(arrow) if simple_arrow(arrow) => {
                (&arrow.params, arrow.body.as_function_body(), arrow.get_expression())
            }
            _ => return prefix,
        };

        for parameter in &parameters.items {
            if let BindingPattern::BindingIdentifier(id) = &parameter.pattern {
                arguments.push(id.name.as_str());
            }
        }

        let inert = |expression: &Expression<'_>| {
            is_closure(expression)
                || matches!(
                    expression.without_parentheses(),
                    Expression::Identifier(id) if arguments.contains(&id.name.as_str())
                )
        };
        let known = |expression: &Expression<'_>| {
            matches!(
                expression.without_parentheses(),
                Expression::Identifier(id) if variables.contains(id.name.as_str())
            )
        };

        let statements = body.map(|body| body.statements.as_slice()).unwrap_or_default();
        if let [Statement::IfStatement(branch), Statement::ReturnStatement(fallback)] = statements
            && branch.alternate.is_none()
            && known(&branch.test)
            && let Statement::BlockStatement(block) = &branch.consequent
            && let [Statement::ReturnStatement(return_statement)] = block.body.as_slice()
            && return_statement.argument.as_ref().is_some_and(inert)
            && fallback.argument.as_ref().is_some_and(inert)
        {
            return prefix + 1;
        }

        let returned = expression.or_else(|| {
            let [Statement::ReturnStatement(return_statement)] = statements else {
                return None;
            };
            return_statement.argument.as_ref()
        });
        let Some(next) = returned else { return prefix };

        if let Expression::ConditionalExpression(branch) = next.without_parentheses()
            && known(&branch.test)
            && inert(&branch.consequent)
            && inert(&branch.alternate)
        {
            return prefix + 1;
        }

        if !is_closure(next) {
            return prefix;
        }
        prefix += 1;
        value = next;
    }
}

fn export_name(entry: &ExportEntry<'_>) -> Option<SmolStr> {
    let ExportExportName::Name(name) = &entry.export_name else {
        return None;
    };
    Some(SmolStr::new(name.name.as_str()))
}

pub fn validate_module(
    indexed: &IndexedModule,
    candidates: ForeignFileCandidates,
    foreign: Option<&ForeignModule>,
) -> ForeignValidation {
    let declarations = indexed.items.iter_terms().filter_map(|(declaration, item)| {
        if !matches!(item.kind, IndexedTermItemKind::Foreign { .. }) {
            return None;
        }
        let name = item.name.clone()?;
        Some((declaration, name))
    });
    let declarations = declarations.collect::<Vec<_>>();

    let mut errors = Vec::new();
    if candidates.count() > 1 {
        if let Some((declaration, _)) = declarations.first() {
            errors.push(ForeignError::AmbiguousModule { declaration: *declaration });
        }
        return ForeignValidation { errors: errors.into() };
    }
    let Some(foreign) = foreign else {
        let missing_modules = declarations
            .into_iter()
            .map(|(declaration, name)| ForeignError::MissingModule { declaration, name });
        errors.extend(missing_modules);
        return ForeignValidation { errors: errors.into() };
    };

    if let Some((declaration, _)) = declarations.first() {
        for message in foreign.errors.iter() {
            errors.push(ForeignError::Parse {
                declaration: *declaration,
                message: Arc::clone(message),
            });
        }
    }

    if !foreign.errors.is_empty() {
        return ForeignValidation { errors: errors.into() };
    }

    let missing_implementations = declarations.into_iter().filter_map(|(declaration, name)| {
        if foreign.exports.contains(&name) {
            None
        } else {
            Some(ForeignError::MissingImplementation { declaration, name })
        }
    });
    errors.extend(missing_implementations);

    ForeignValidation { errors: errors.into() }
}

#[cfg(test)]
mod tests {
    use files::ForeignSourceKind;

    use crate::parse_module;

    #[test]
    fn pure_prefix_stops_before_eager_code_or_parameter_binding() {
        let module = parse_module(
            ForeignSourceKind::JavaScript,
            r#"
            export const curry = x => function (y) { return z => x(y, z); };
            export const nested = x => ({ y }) => z => z;
            export const eager = x => { observe(x); return y => y; };
            export const defaults = (x = observe()) => y => x;
            export const destructure = ([x]) => y => x;
            export let mutable = x => y => y;
            export const force = f => f();
            export const optional = f => f?.();
            export const asyncForce = async f => f();
        "#,
        );

        assert!(module.errors.is_empty());
        assert_eq!(module.binding("curry").pure_prefix, 2);
        assert_eq!(module.binding("curry").forwarding_arity, Some(3));
        assert_eq!(module.binding("nested").pure_prefix, 1);
        assert_eq!(module.binding("nested").forwarding_arity, None);
        assert_eq!(module.binding("force").pure_prefix, 0);
        assert_eq!(module.binding("force").forwarding_arity, Some(1));

        for name in ["eager", "defaults", "destructure", "mutable", "optional", "asyncForce"] {
            let binding = module.binding(name);
            assert_eq!(binding.pure_prefix, 0, "{name}");
            assert_eq!(binding.forwarding_arity, None, "{name}");
        }
    }

    #[test]
    fn only_stable_closure_exports_have_pure_prefixes() {
        let module = parse_module(
            ForeignSourceKind::JavaScript,
            r#"
            var shared = x => y => z => x(y, z);
            export const first = shared, second = shared;
            shared = observe;
            export const replaced = shared;
            export function stable(x) { return y => x(y); }
            const applied = stable(f);
            export function mutable(x) { return y => x(y); }
            export function destructured(x) { return y => x(y); }
            export function reassigned(x) { return x; }
            function local(x) { return y => x(y); }
            const privateForce = f => f();
            export { local as renamed, mutable as changed, privateForce as force };
            export { external } from "other";
            export function replace() {
                mutable = observe;
                ({ destructured } = source);
                (reassigned) = observe;
            }
        "#,
        );

        assert!(module.errors.is_empty());
        assert!(module.binding("stable").stable);
        assert!(module.binding("replace").stable);
        assert!(module.binding("renamed").stable);
        assert_eq!(module.binding("force").forwarding_arity, Some(1));
        assert_eq!(module.binding("renamed").pure_prefix, 1);
        assert_eq!(module.binding("first").pure_prefix, 2);
        assert_eq!(module.binding("second").pure_prefix, 2);
        assert_eq!(module.binding("stable").pure_prefix, 1);
        assert_eq!(module.binding("replaced").pure_prefix, 0);
        assert_eq!(module.binding("replace").pure_prefix, 0);
        assert_eq!(module.binding("force").pure_prefix, 0);

        for name in ["mutable", "destructured", "reassigned", "local", "changed", "external"] {
            assert_eq!(module.binding(name), Default::default(), "{name}");
        }

        let module = parse_module(
            ForeignSourceKind::JavaScript,
            "export function f(x) { return y => x(y); } eval('f = observe');",
        );
        assert!(module.errors.is_empty());
        assert!(module.bindings.is_empty());
    }

    #[test]
    fn receiver_independence_requires_stable_functions() {
        let module = parse_module(
            ForeignSourceKind::JavaScript,
            r#"
            const local = function (x) { return x; };
            export const alias = local;
            export const arrow = () => this;
            export function plain(x) { return y => x(y); }
            export function captured() { return () => this; }
            export const defaults = function (x = this) { return x; };
            export function replaced() {}
            replaced = captured;
            export const indirect = replaced;
        "#,
        );

        assert!(module.errors.is_empty());
        let names = module
            .bindings
            .iter()
            .filter_map(|(name, binding)| binding.receiver_independent.then_some(name.as_str()));
        assert!(names.eq(["alias", "arrow", "plain"]));

        let module = parse_module(
            ForeignSourceKind::JavaScript,
            "export const dynamic = function () { return eval('this'); };",
        );
        assert!(!module.binding("dynamic").receiver_independent);
    }

    #[test]
    fn conditional_closure_selection_requires_inert_tests_and_branches() {
        let module = parse_module(
            ForeignSourceKind::JavaScript,
            r#"
            var enabled = detect();
            export const select = fallback => enabled ? x => x : fallback;
            export const nested = fallback => f => { if (enabled) { return x => f(x); } return fallback; };
            export const eager = fallback => enabled ? fallback() : x => x;
            export const getter = fallback => enabled ? object.method : fallback;
            export const unknown = fallback => missing ? x => x : fallback;
        "#,
        );

        assert!(module.errors.is_empty());
        assert_eq!(module.binding("select").pure_prefix, 1);
        assert_eq!(module.binding("nested").pure_prefix, 2);
        assert_eq!(module.binding("eager").pure_prefix, 0);
        assert_eq!(module.binding("getter").pure_prefix, 0);
        assert_eq!(module.binding("unknown").pure_prefix, 0);
    }

    #[test]
    fn jsx_modules_are_parsed_with_jsx_syntax_enabled() {
        let module = parse_module(
            ForeignSourceKind::Jsx,
            "export const component = <section>Hello</section>;",
        );

        assert!(module.errors.is_empty(), "{:#?}", module.errors);
        assert!(module.exports.contains("component"));
    }

    #[test]
    fn rejects_identifiers_newer_than_the_node_22_baseline() {
        let module = parse_module(ForeignSourceKind::JavaScript, "const \u{10940} = 1;");

        let errors = module.errors.iter().map(|error| error.as_ref()).collect::<Vec<_>>();
        assert_eq!(errors, ["Invalid Character `\u{10940}`"]);
    }
}
