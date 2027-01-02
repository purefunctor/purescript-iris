mod arity;
mod inline;
mod normalize;

use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;
use foreign_types::ForeignBinding;
use functional::optimize::{inline_simple_bindings, value_roots};
use functional::tree::{
    ExpressionId, ExpressionKind, Global, GlobalId, Module, ModuleDependency, Origin,
};
use functional_convert::{
    Builder, ConversionResult, Functional, FunctionalCore, KnownTerm, ModuleResult, module_result,
};
use rustc_hash::FxHashSet;
use smol_str::{SmolStr, format_smolstr};

pub trait ExternalQueries: checking::ExternalQueries<FunctionalCore = Arc<FunctionalCore>> {
    fn optimized(&self, file_id: FileId) -> QueryResult<ModuleResult<Optimized>>;

    fn foreign_binding(&self, file_id: FileId, name: &str) -> QueryResult<ForeignBinding>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Optimized {
    pub module: Arc<Module>,
}

impl From<&Functional> for Optimized {
    fn from(functional: &Functional) -> Optimized {
        Optimized { module: Arc::clone(&functional.module) }
    }
}

struct Context<'c, Q> {
    queries: &'c Q,
    file_id: FileId,
    module_name: SmolStr,
    checked_core: Arc<checking::CheckedCore>,
    functional_core: Arc<FunctionalCore>,
    dependencies: FxHashSet<FileId>,
    builder: Builder,
}

impl<'c, Q> Context<'c, Q>
where
    Q: checking::ExternalQueries,
{
    fn register_dependency(&mut self, file: FileId) {
        if file != self.file_id && !self.functional_core.module_is_virtual(file) {
            self.dependencies.insert(file);
        }
    }

    fn known_term(&self, expression: ExpressionId) -> Option<KnownTerm> {
        let ExpressionKind::Global { global } = &self.builder.storage[expression].kind else {
            return None;
        };
        let GlobalId::Term(file, term) = global.id else { return None };
        self.functional_core.known_terms.get(&(file, term)).copied()
    }

    fn fresh_specialization(
        &mut self,
        prefix: &str,
        file: FileId,
        name: &str,
    ) -> ConversionResult<Global> {
        let module = self.queries.indexed(file)?;
        let module = module.name.as_ref().expect("checked module has a name").replace('.', "_");
        let index = self.builder.next_generated_global;
        self.builder.fresh_generated_global(format_smolstr!("${prefix}_{module}_{name}_{index}"))
    }

    fn with_origin<T>(
        &mut self,
        origin: Option<Origin>,
        emit: impl FnOnce(&mut Context<'c, Q>) -> T,
    ) -> T {
        let enclosing = self.builder.origin;
        self.builder.origin = origin.or(enclosing);
        let result = emit(self);
        self.builder.origin = enclosing;
        result
    }
}

pub fn optimize_module<Q>(
    queries: &Q,
    functional: &Functional,
) -> QueryResult<ModuleResult<Optimized>>
where
    Q: ExternalQueries,
{
    let file_id = functional.module.file_id;
    let context = Context {
        queries,
        file_id,
        module_name: functional.module.name.clone(),
        checked_core: queries.checked_core()?,
        functional_core: queries.functional_core()?,
        dependencies: FxHashSet::default(),
        builder: Builder {
            file_id,
            next_local: functional.next_local,
            next_generated_global: functional.next_generated_global,
            origin: None,
            storage: functional.module.storage.clone(),
        },
    };
    module_result(optimize(context, functional))
}

fn optimize<Q>(mut context: Context<'_, Q>, functional: &Functional) -> ConversionResult<Optimized>
where
    Q: ExternalQueries,
{
    let input = &functional.module;
    let mut declarations = input.declarations.to_vec();

    let source = context.queries.content(context.file_id)?;
    let directives = inline::directives(&source, &context.module_name, &declarations);
    let closures = inline::inline_imports(
        &mut context,
        &mut declarations,
        &directives,
        &functional.dictionaries,
    )?;

    let recursive_globals = declarations
        .iter()
        .filter_map(|declaration| declaration.recursive_group.map(|_| declaration.global.id));
    let recursive_globals = recursive_globals.collect::<FxHashSet<_>>();
    let roots = value_roots(&declarations);
    inline_simple_bindings(&mut context.builder.storage, roots, &recursive_globals);

    let foreign_references =
        normalize::declarations(&mut context, &declarations, &directives, &closures)?;
    let inline = inline::closed_workers(&mut context, &mut declarations, &directives.exports)?;
    arity::optimize(
        &mut context.builder.storage,
        &mut declarations,
        &directives.local,
        &foreign_references,
        &closures,
    );

    for dependency in input.dependencies.iter() {
        context.dependencies.remove(&dependency.file_id);
    }
    let dependencies = if context.dependencies.is_empty() {
        Arc::clone(&input.dependencies)
    } else {
        let mut dependencies = input.dependencies.to_vec();
        for file_id in context.dependencies {
            let indexed = context.queries.indexed(file_id)?;
            dependencies.push(ModuleDependency {
                file_id,
                module_name: indexed.name.clone().expect("checked module has a name"),
                import: functional.imports.get(&file_id).copied(),
                runtime: false,
            });
        }
        dependencies.sort_by(|left, right| {
            left.module_name.cmp(&right.module_name).then_with(|| left.file_id.cmp(&right.file_id))
        });
        dependencies.into()
    };

    let module = Module {
        file_id: input.file_id,
        name: context.module_name,
        dependencies,
        surface: input.surface.clone(),
        declarations: declarations.into(),
        inline,
        directives: directives.exports,
        method_directives: directives.methods,
        foreign_references,
        stylex_theme_imports: input.stylex_theme_imports.clone(),
        stylex_import: input.stylex_import,
        storage: context.builder.storage,
    };
    let module = inline::summarize_exports(module, &context.functional_core);
    Ok(Optimized { module: Arc::new(module) })
}
