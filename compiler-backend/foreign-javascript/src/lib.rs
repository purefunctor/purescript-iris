use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::sync::Arc;

use building_types::{QueryResult, Severity};
use files::{FileId, ForeignFileCandidates, ForeignSourceKind};
use indexing::{IndexedModule, IndexedTermItemKind, TermItemId};
use oxc_allocator::Allocator;
use oxc_ast::ast::{BindingPattern, Declaration, Expression, Statement, VariableDeclarationKind};
use oxc_parser::Parser;
use oxc_span::SourceType;
use oxc_syntax::module_record::{ExportEntry, ExportExportName};
use smol_str::SmolStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignModule {
    pub exports: BTreeSet<SmolStr>,
    pub pure_prefixes: BTreeMap<SmolStr, usize>,
    pub errors: Arc<[Arc<str>]>,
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
        return ForeignModule { exports: BTreeSet::new(), pure_prefixes: BTreeMap::new(), errors };
    }

    let local_exports = parsed.module_record.local_export_entries.iter();
    let indirect_exports = parsed.module_record.indirect_export_entries.iter();
    let entries = iter::chain(local_exports, indirect_exports);
    let exports = entries.filter_map(export_name);
    let exports = exports.collect();

    let mut pure_prefixes = BTreeMap::new();
    for statement in &parsed.program.body {
        let Statement::ExportDeclaration(export) = statement else { continue };
        let Declaration::VariableDeclaration(declaration) = &export.declaration else {
            continue;
        };
        if declaration.kind != VariableDeclarationKind::Const {
            continue;
        }

        for variable in &declaration.declarations {
            let BindingPattern::BindingIdentifier(id) = &variable.id else { continue };
            let Some(value) = &variable.init else { continue };
            let prefix = pure_prefix(value);
            if prefix > 0 {
                pure_prefixes.insert(SmolStr::new(id.name.as_str()), prefix);
            }
        }
    }

    ForeignModule { exports, pure_prefixes, errors }
}

fn pure_prefix(mut value: &Expression<'_>) -> usize {
    let mut depth = 0usize;
    loop {
        let (parameters, body, expression) = match value.without_parentheses() {
            Expression::FunctionExpression(function)
                if !function.r#async && !function.generator =>
            {
                (&function.params, function.body.as_deref(), None)
            }
            Expression::ArrowFunctionExpression(arrow) if !arrow.r#async => {
                (&arrow.params, arrow.body.as_function_body(), arrow.get_expression())
            }
            _ => return depth.saturating_sub(1),
        };
        if parameters.rest.is_some()
            || parameters.items.iter().any(|parameter| {
                parameter.initializer.is_some()
                    || !matches!(parameter.pattern, BindingPattern::BindingIdentifier(_))
            })
        {
            return depth;
        }

        let returned = expression.or_else(|| {
            let [Statement::ReturnStatement(statement)] = body?.statements.as_slice() else {
                return None;
            };
            statement.argument.as_ref()
        });
        let Some(next) = returned else { return depth };

        depth += 1;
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

    use super::parse_module;

    #[test]
    fn only_direct_closure_returns_are_pure_prefixes() {
        let module = parse_module(
            ForeignSourceKind::JavaScript,
            r#"
            export const curry = x => function (y) { return z => x(y, z); };
            export const nested = x => ({ y }) => z => z;
            export const eager = x => { observe(x); return y => y; };
            export const defaults = (x = observe()) => y => x;
            export const destructure = ([x]) => y => x;
            export let mutable = x => y => y;
        "#,
        );

        assert!(module.errors.is_empty());
        assert_eq!(module.pure_prefixes.len(), 2);
        assert_eq!(module.pure_prefixes["curry"], 2);
        assert_eq!(module.pure_prefixes["nested"], 1);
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
