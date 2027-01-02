//! Conversion from the checked semantic tree into the owned functional tree.

mod application;
mod arity;
mod declaration;
mod eff;
mod eff_operands;
mod error;
mod evidence;
mod expression;
mod inline;
mod known;
mod normalize;
mod representation;
mod stylex;

use std::cell::RefCell;
use std::sync::Arc;

pub use error::{ModuleError, ModuleResult, UnsupportedState};
pub use known::FunctionalCore;

use building_types::{QueryError, QueryResult};
use checking::evidence::{EvidenceBinderId, InstanceCandidateOrigin};
use checking::tree as checking_tree;
use files::FileId;
use foreign_types::ForeignBinding;
use functional::optimize::{ExpressionReachability, inline_simple_bindings};
use functional::tree::{
    Declaration, Expression, ExpressionId, ExpressionKind, Field, FieldIdentity, GeneratedGlobalId,
    Global, GlobalId, IndirectModuleExports, InstanceIdentity, Literal, LocalId, Module,
    ModuleDependency, ModuleSurface, Origin, Parameter, Pattern, PatternId, PatternKind,
    RecursiveGroupId, Representation, Storage, SuperclassIdentity,
};
use indexing::{
    ImportId, ImportKind, IndexedTermItemKind, IndexedTypeItemKind, OrderedTermItemId, TermItemId,
};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::{SmolStr, format_smolstr};
use thiserror::Error;

use crate::declaration::{derive_declaration, instance_declaration, term_declaration};
use crate::evidence::{EvidenceHoisting, EvidenceKeys, EvidenceScope};

pub trait ExternalQueries: checking::ExternalQueries<FunctionalCore = Arc<FunctionalCore>> {
    fn optimized(&self, file_id: FileId) -> QueryResult<ModuleResult<Optimized>>;

    fn foreign_binding(&self, file_id: FileId, name: &str) -> QueryResult<ForeignBinding>;
}

type ConversionResult<T> = Result<T, ConversionError>;

#[derive(Debug, Error)]
enum ConversionError {
    #[error(transparent)]
    Query(#[from] QueryError),
    #[error(transparent)]
    Module(#[from] ModuleError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum BindingSource {
    SourceBinder(lowering::BinderId),
    CheckedBinder(checking_tree::BinderId),
    Let(lowering::LetBindingNameGroupId),
    RecordPun(lowering::RecordPunId),
    Evidence(EvidenceBinderId),
}

struct Dependency {
    module_name: SmolStr,
    indexed: Option<Arc<indexing::IndexedModule>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Functional {
    pub module: Arc<Module>,
    dictionaries: FxHashMap<GlobalId, ExpressionId>,
    next_local: u32,
    next_generated_global: u32,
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

fn result<T>(converted: ConversionResult<T>) -> QueryResult<ModuleResult<T>> {
    match converted {
        Ok(value) => Ok(Ok(value)),
        Err(ConversionError::Query(error)) => Err(error),
        Err(ConversionError::Module(error)) => Ok(Err(error)),
    }
}

pub fn convert_module<Q>(queries: &Q, file_id: FileId) -> QueryResult<ModuleResult<Functional>>
where
    Q: ExternalQueries,
{
    if checking::has_frontend_errors(queries, file_id)? {
        return Ok(Err(ModuleError::SourceErrors { file_id }));
    }

    let checked = queries.checked(file_id)?;
    let context = Context::for_conversion(queries, file_id, queries.functional_core()?, &checked);
    result(context.and_then(convert))
}

pub fn optimize_module<Q>(
    queries: &Q,
    functional: &Functional,
) -> QueryResult<ModuleResult<Optimized>>
where
    Q: ExternalQueries,
{
    let file_id = functional.module.file_id;
    let checked = queries.checked(file_id)?;
    let context = Context::new(queries, file_id, queries.functional_core()?, &checked);
    result(context.and_then(|context| optimize(context, functional)))
}

struct Context<'c, Q> {
    queries: &'c Q,
    file_id: FileId,
    module_name: SmolStr,
    indexed: Arc<indexing::IndexedModule>,
    lowered: Arc<lowering::LoweredModule>,
    checked_core: Arc<checking::CheckedCore>,
    functional_core: Arc<FunctionalCore>,
    checked: &'c checking::CheckedModule,
    recursive_groups: FxHashMap<TermItemId, RecursiveGroupId>,
    record_pun_names: FxHashMap<lowering::RecordPunId, SmolStr>,
    dependencies: FxHashMap<FileId, Dependency>,
    runtime_references: FxHashSet<GlobalId>,
    indexed_dependencies: RefCell<FxHashMap<FileId, Arc<indexing::IndexedModule>>>,
    /// The virtual StyleX modules whose terms were referenced, the only source of StyleX
    /// intrinsics and expressions.
    referenced_stylex_modules: FxHashSet<FileId>,

    parameters: FxHashMap<BindingSource, Parameter>,
    next_local: u32,
    next_generated_global: u32,
    evidence_keys: EvidenceKeys,
    evidence_scopes: Vec<EvidenceScope>,
    evidence_hoisting: EvidenceHoisting,
    instance_names: RefCell<checking_tree::pretty::InstanceNames>,

    expression_steps: Vec<(Option<Origin>, expression::Step<'c>)>,
    origin: Option<Origin>,
    storage: Storage,
}

impl<'c, Q> Context<'c, Q>
where
    Q: checking::ExternalQueries,
{
    fn new(
        queries: &'c Q,
        file_id: FileId,
        functional_core: Arc<FunctionalCore>,
        checked: &'c checking::CheckedModule,
    ) -> ConversionResult<Context<'c, Q>> {
        let content = queries.content(file_id)?;
        let (parsed, _) = queries.parsed(file_id)?;
        let module_name = parsed.module_name(&content).filter(|name| !name.is_empty()).ok_or(
            ModuleError::Unsupported { file_id, state: UnsupportedState::MissingModuleName },
        )?;
        let indexed = queries.indexed(file_id)?;
        let lowered = queries.lowered(file_id)?;
        let checked_core = queries.checked_core()?;

        Ok(Context {
            queries,
            file_id,
            module_name,
            indexed,
            lowered,
            checked_core,
            functional_core,
            checked,
            recursive_groups: FxHashMap::default(),
            record_pun_names: FxHashMap::default(),
            dependencies: FxHashMap::default(),
            runtime_references: FxHashSet::default(),
            indexed_dependencies: RefCell::default(),
            referenced_stylex_modules: FxHashSet::default(),

            parameters: FxHashMap::default(),
            next_local: 0,
            next_generated_global: 0,
            evidence_keys: EvidenceKeys::default(),
            evidence_scopes: Vec::new(),
            evidence_hoisting: EvidenceHoisting::default(),
            instance_names: RefCell::new(checking_tree::pretty::InstanceNames::default()),

            expression_steps: Vec::new(),
            origin: None,
            storage: Storage::default(),
        })
    }

    fn for_conversion(
        queries: &'c Q,
        file_id: FileId,
        functional_core: Arc<FunctionalCore>,
        checked: &'c checking::CheckedModule,
    ) -> ConversionResult<Context<'c, Q>> {
        let mut context = Context::new(queries, file_id, functional_core, checked)?;
        let grouped = queries.grouped(file_id)?;
        for (position, group) in grouped.term_scc.iter().enumerate() {
            if !group.is_recursive() {
                continue;
            }
            let group_id = RecursiveGroupId(position as u32);
            for &term_id in group.as_slice() {
                context.recursive_groups.insert(term_id, group_id);
            }
        }

        for (_, binder) in context.lowered.tree.iter_binder() {
            let lowering::BinderKind::Record { record } = binder else { continue };
            for field in record.iter() {
                if let lowering::BinderRecordItem::RecordPun { id, name: Some(name) } = field {
                    context.record_pun_names.insert(*id, SmolStr::clone(name));
                }
            }
        }

        Ok(context)
    }
}

fn convert<Q>(mut context: Context<'_, Q>) -> ConversionResult<Functional>
where
    Q: ExternalQueries,
{
    let exported = context.queries.exported(context.file_id)?;
    let RuntimeExports { local, surface } = runtime_exports(&mut context, &exported)?;
    let ordered_terms = context.indexed.items.ordered_terms().iter().copied();
    let ordered_terms = ordered_terms.collect_vec();
    let mut declarations = Vec::new();
    for item_id in ordered_terms {
        let declaration = match item_id {
            OrderedTermItemId::Term(term_id) => {
                term_declaration(&mut context, term_id, local.contains(&term_id))?
            }
            OrderedTermItemId::Instance(instance_id) => {
                Some(instance_declaration(&mut context, instance_id)?)
            }
            OrderedTermItemId::Derive(derive_id) => {
                Some(derive_declaration(&mut context, derive_id)?)
            }
        };
        declarations.extend(declaration);
    }

    validate_runtime_exports(&context, &declarations, &surface)?;

    let mut reachability = ExpressionReachability::default();
    let mut signed_literals = Vec::new();
    for root in inline::value_roots(&declarations) {
        let mut needs_sign = false;
        reachability.visit(&context.storage, [root], |kind| match kind {
            ExpressionKind::Global { global } | ExpressionKind::Constructor { global }
                if inline::imported(global.id, context.file_id).is_some() =>
            {
                context.runtime_references.insert(global.id);
            }
            ExpressionKind::Literal { literal: Literal::Integer(value) } => {
                needs_sign |= *value == -i64::from(i32::MIN);
            }
            _ => {}
        });
        if needs_sign {
            signed_literals.push(root);
        }
    }

    if !signed_literals.is_empty() {
        let recursive =
            context.recursive_groups.keys().map(|&id| GlobalId::Term(context.file_id, id));
        inline_simple_bindings(&mut context.storage, signed_literals, &recursive.collect());
    }

    let dictionaries = context.hoist_closed_evidence(&mut declarations)?;
    context.lower_eff_programs(&declarations)?;

    let stylex_theme_imports = context.validate_stylex_uses(&declarations)?;
    let runtime_imports = context.runtime_references.difference(&stylex_theme_imports);
    let runtime_imports = runtime_imports.filter_map(|&id| inline::imported(id, context.file_id));
    let runtime_imports = runtime_imports.collect::<FxHashSet<_>>();

    let resolved = context.queries.resolved(context.file_id)?;
    let import_statements = import_statements(&context, &resolved)?;
    let stylex_import = context
        .referenced_stylex_modules
        .iter()
        .filter_map(|file_id| import_statements.get(file_id).copied())
        .min();

    let dependencies = context.dependencies.iter().map(|(&file_id, dependency)| ModuleDependency {
        file_id,
        module_name: SmolStr::clone(&dependency.module_name),
        import: import_statements.get(&file_id).copied(),
        runtime: runtime_imports.contains(&file_id),
    });
    let mut dependencies = dependencies.collect_vec();
    dependencies.sort_by(|left, right| {
        left.module_name.cmp(&right.module_name).then_with(|| left.file_id.cmp(&right.file_id))
    });

    let module = Module {
        file_id: context.file_id,
        name: context.module_name,
        dependencies: dependencies.into(),
        surface,
        declarations: declarations.into(),
        inline: FxHashMap::default(),
        directives: FxHashMap::default(),
        method_directives: Vec::new(),
        foreign_references: FxHashSet::default(),
        stylex_theme_imports,
        stylex_import,
        storage: context.storage,
    };

    Ok(Functional {
        module: Arc::new(module),
        dictionaries,
        next_local: context.next_local,
        next_generated_global: context.next_generated_global,
    })
}

fn optimize<Q>(mut context: Context<'_, Q>, functional: &Functional) -> ConversionResult<Optimized>
where
    Q: ExternalQueries,
{
    let input = &functional.module;
    context.next_local = functional.next_local;
    context.next_generated_global = functional.next_generated_global;
    context.storage = input.storage.clone();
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
    let roots = inline::value_roots(&declarations);
    inline_simple_bindings(&mut context.storage, roots, &recursive_globals);

    let foreign_references =
        normalize::declarations(&mut context, &declarations, &directives, &closures)?;
    let inline = inline::closed_workers(&mut context, &mut declarations, &directives.exports)?;
    arity::optimize(
        &mut context.storage,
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
        let resolved = context.queries.resolved(context.file_id)?;
        let imports = import_statements(&context, &resolved)?;
        for (file_id, dependency) in context.dependencies {
            dependencies.push(ModuleDependency {
                file_id,
                module_name: dependency.module_name,
                import: imports.get(&file_id).copied(),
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
        storage: context.storage,
    };
    let module = inline::summarize_exports(module, &context.functional_core);
    Ok(Optimized { module: Arc::new(module) })
}

fn import_statements(
    context: &Context<'_, impl checking::ExternalQueries>,
    resolved: &resolving::ResolvedModule,
) -> QueryResult<FxHashMap<FileId, ImportId>> {
    let unqualified = resolved.unqualified.values().flatten();
    let qualified = resolved.qualified.values().flatten();
    let mut direct = FxHashMap::default();
    let mut reexporting = FxHashMap::default();
    for import in unqualified.chain(qualified) {
        insert_earliest_import(&mut direct, import.file, import.id);
        for (_, file_id, term_id, kind) in import.iter_terms() {
            if matches!(kind, ImportKind::Hidden) {
                continue;
            }
            insert_earliest_import(&mut reexporting, file_id, import.id);
            if let Some((target_file_id, _)) = context.term_operator_target(file_id, term_id)? {
                insert_earliest_import(&mut reexporting, target_file_id, import.id);
            }
        }
        for (_, file_id, type_id, kind) in import.iter_types() {
            if matches!(kind, ImportKind::Hidden) {
                continue;
            }
            insert_earliest_import(&mut reexporting, file_id, import.id);
            if let Some((target_file_id, _)) = context.type_operator_target(file_id, type_id)? {
                insert_earliest_import(&mut reexporting, target_file_id, import.id);
            }
        }
        for (_, file_id, _, kind) in import.iter_classes() {
            if !matches!(kind, ImportKind::Hidden) {
                insert_earliest_import(&mut reexporting, file_id, import.id);
            }
        }
    }
    reexporting.extend(direct);
    Ok(reexporting)
}

fn insert_earliest_import(
    statements: &mut FxHashMap<FileId, ImportId>,
    file_id: FileId,
    import: ImportId,
) {
    let statement = statements.entry(file_id).or_insert(import);
    *statement = ImportId::min(*statement, import);
}

struct RuntimeExports {
    local: FxHashSet<TermItemId>,
    surface: ModuleSurface,
}

fn runtime_exports(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    exports: &resolving::ExportedModule,
) -> ConversionResult<RuntimeExports> {
    let mut local = FxHashSet::default();
    for &term_id in exports.local.iter() {
        let Some(global) = local_runtime_export(context, term_id)? else {
            continue;
        };
        let GlobalId::Term(file_id, term_id) = global.id else {
            unreachable!("invariant violated: resolved term export became an instance")
        };
        if file_id == context.file_id {
            local.insert(term_id);
        }
    }

    let mut indirect = Vec::new();
    for exports in exports.indirect.iter() {
        let mut globals = Vec::new();
        for &term_id in exports.terms.iter() {
            if let Some(global) = runtime_term_global(context, exports.file_id, term_id)? {
                globals.push(global);
            }
        }
        globals.sort_by(|left, right| left.item_name.cmp(&right.item_name));
        if !globals.is_empty() {
            indirect
                .push(IndirectModuleExports { file_id: exports.file_id, globals: globals.into() });
        }
    }
    indirect.sort_by(|left, right| {
        context.dependencies[&left.file_id]
            .module_name
            .cmp(&context.dependencies[&right.file_id].module_name)
            .then_with(|| left.file_id.cmp(&right.file_id))
    });

    let surface = ModuleSurface { indirect: indirect.into() };
    Ok(RuntimeExports { local, surface })
}

fn local_runtime_export(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    term_id: TermItemId,
) -> ConversionResult<Option<Global>> {
    let indexed = Arc::clone(&context.indexed);
    if !matches!(indexed.items[term_id].kind, IndexedTermItemKind::Operator { .. }) {
        return runtime_term_global(context, context.file_id, term_id);
    }

    let resolution = context.lowered.tree.get_term_item_kind(term_id).and_then(|kind| match kind {
        lowering::TermItemKind::Operator { resolution, .. } => *resolution,
        _ => None,
    });
    let Some((file_id, term_id)) = resolution else {
        let state = UnsupportedState::MissingRuntimeExportOperatorResolution { term_id };
        return Err(context.unsupported(state));
    };
    if file_id != context.file_id {
        return Ok(None);
    }
    runtime_term_global(context, file_id, term_id)
}

fn runtime_term_global(
    context: &mut Context<'_, impl checking::ExternalQueries>,
    file_id: FileId,
    term_id: TermItemId,
) -> ConversionResult<Option<Global>> {
    context.validate_runtime_reference(file_id, term_id)?;
    let indexed = context.indexed_module(file_id)?;
    match &indexed.items[term_id].kind {
        IndexedTermItemKind::Value { .. } | IndexedTermItemKind::Foreign { .. } => {
            Ok(Some(context.term_global(file_id, term_id)?))
        }
        IndexedTermItemKind::Constructor { .. } => {
            if context.constructor_is_newtype(file_id, term_id)? {
                Ok(None)
            } else {
                Ok(Some(context.term_global(file_id, term_id)?))
            }
        }
        IndexedTermItemKind::ClassMember { .. } => Ok(Some(context.term_global(file_id, term_id)?)),
        IndexedTermItemKind::Operator { .. } => Ok(None),
    }
}

fn validate_runtime_exports(
    context: &Context<'_, impl checking::ExternalQueries>,
    declarations: &[Declaration],
    surface: &ModuleSurface,
) -> ConversionResult<()> {
    let local = declarations.iter().filter(|declaration| declaration.exported);
    let local = local.map(|declaration| &declaration.global);
    let indirect = surface.indirect.iter().flat_map(|exports| exports.globals.iter());
    let globals = local.chain(indirect);
    let mut names = FxHashMap::default();
    for global in globals {
        if let Some(existing) = names.insert(SmolStr::clone(&global.item_name), global.id)
            && existing != global.id
        {
            let state = UnsupportedState::ConflictingRuntimeExport {
                name: global.item_name.to_string(),
                existing,
                duplicate: global.id,
            };
            return Err(context.unsupported(state));
        }
    }
    Ok(())
}

impl<'c, Q> Context<'c, Q>
where
    Q: checking::ExternalQueries,
{
    fn checked_binder_parameter(
        &mut self,
        binder_id: checking_tree::BinderId,
    ) -> ConversionResult<Parameter> {
        let source = self.binding_source(binder_id);
        self.parameter(source, |context| {
            let name = context.checked_binder_name(binder_id);
            let type_id = context.checked.tree[binder_id].type_id;
            Ok((name, context.representation(type_id)?))
        })
    }

    fn binding_source(&self, binder_id: checking_tree::BinderId) -> BindingSource {
        match self.checked.tree[binder_id].source {
            checking_tree::BinderSource::Binder(source) => BindingSource::SourceBinder(source),
            _ => BindingSource::CheckedBinder(binder_id),
        }
    }

    fn checked_binder_name(&self, binder_id: checking_tree::BinderId) -> SmolStr {
        let binder = &self.checked.tree[binder_id];
        match &binder.kind {
            checking_tree::BinderKind::Named { name, .. } => name.clone(),
            _ => match binder.source {
                checking_tree::BinderSource::Binder(source) => self.source_binder_name(source),
                checking_tree::BinderSource::Generated { name, .. } => {
                    SmolStr::clone(self.queries.lookup_smol_str(name))
                }
                checking_tree::BinderSource::Section(source) => {
                    format_smolstr!("section{}", source.into_raw().get())
                }
                _ => format_smolstr!("local{}", binder_id.into_raw().into_u32()),
            },
        }
    }

    fn source_binder_name(&self, binder: lowering::BinderId) -> SmolStr {
        match self.lowered.tree.get_binder_kind(binder) {
            Some(lowering::BinderKind::Variable { variable: Some(name) }) => name.clone(),
            Some(lowering::BinderKind::Named { named: Some(name), .. }) => name.clone(),
            _ => format_smolstr!("binder{}", binder.into_raw().get()),
        }
    }

    fn local_parameter(
        &mut self,
        source: lowering::LetBindingNameGroupId,
    ) -> ConversionResult<Parameter> {
        self.parameter(BindingSource::Let(source), |context| {
            let group = context.lowered.tree.get_let_binding_group(source);
            let name = group
                .name
                .clone()
                .unwrap_or_else(|| format_smolstr!("binding{}", source.into_raw().into_u32()));
            let tree = &context.checked.tree;
            let declaration = tree.lookup_let(source).ok_or_else(|| {
                context.unsupported(UnsupportedState::MissingLocalDeclaration(source))
            })?;
            Ok((name, context.representation(tree[declaration].type_id)?))
        })
    }

    fn record_pun_parameter(
        &mut self,
        source: lowering::RecordPunId,
    ) -> ConversionResult<Parameter> {
        self.parameter(BindingSource::RecordPun(source), |context| {
            let name = context.record_pun_name(source);
            let type_id = context.checked.node_types.lookup_pun(source);
            Ok((name, context.optional_representation(type_id)?))
        })
    }

    fn type_parameter_name(
        &self,
        type_id: checking::TypeId,
        fallback: SmolStr,
    ) -> QueryResult<SmolStr> {
        let name = match *self.queries.lookup_type(type_id) {
            checking::Type::Application(function, _)
            | checking::Type::KindApplication(function, _)
            | checking::Type::Forall(_, function)
            | checking::Type::Constrained(_, function)
            | checking::Type::ConstraintOrigin(function, _) => {
                return self.type_parameter_name(function, fallback);
            }
            checking::Type::Function(_, _) => Some(SmolStr::new("function")),
            checking::Type::Constructor(file_id, type_id)
            | checking::Type::Synonym(file_id, type_id) => self
                .type_item_name(file_id, type_id)?
                .and_then(|name| lowercase_initial(&name).map(SmolStr::new)),
            checking::Type::Row(_) => Some(SmolStr::new("record")),
            checking::Type::Services(_) => Some(SmolStr::new("services")),
            checking::Type::Rigid(rigid, _, _) => self.rigid_type_name(rigid)?,
            checking::Type::Integer(_)
            | checking::Type::String(..)
            | checking::Type::Unification(_)
            | checking::Type::Free(_)
            | checking::Type::Unknown(_) => None,
        };
        let name = name.unwrap_or(fallback);
        Ok(format_smolstr!("${name}"))
    }

    fn rigid_type_name(&self, rigid: checking::core::Name) -> QueryResult<Option<SmolStr>> {
        let checked = if rigid.file == self.file_id {
            self.checked
        } else {
            &*self.queries.checked(rigid.file)?
        };
        Ok(checked
            .lookup_name(rigid)
            .map(|name| SmolStr::clone(self.queries.lookup_smol_str(name))))
    }

    fn parameter<F>(&mut self, source: BindingSource, describe: F) -> ConversionResult<Parameter>
    where
        F: FnOnce(&Context<'c, Q>) -> ConversionResult<(SmolStr, Representation)>,
    {
        if let Some(parameter) = self.parameters.get(&source) {
            return Ok(parameter.clone());
        }

        let (name, representation) = describe(self)?;
        let parameter = self.fresh_parameter(name, representation)?;
        self.parameters.insert(source, parameter.clone());
        Ok(parameter)
    }

    fn fresh_parameter(
        &mut self,
        name: SmolStr,
        representation: Representation,
    ) -> ConversionResult<Parameter> {
        let id = LocalId(self.next_local);
        self.next_local = self
            .next_local
            .checked_add(1)
            .ok_or_else(|| self.unsupported(UnsupportedState::LocalIdentityOverflow))?;
        Ok(Parameter { id, name, representation })
    }

    fn fresh_generated_global(&mut self, item_name: SmolStr) -> ConversionResult<Global> {
        let id = GeneratedGlobalId(self.next_generated_global);
        self.next_generated_global = self
            .next_generated_global
            .checked_add(1)
            .ok_or_else(|| self.unsupported(UnsupportedState::GeneratedGlobalIdentityOverflow))?;
        Ok(Global { id: GlobalId::Generated(self.file_id, id), item_name })
    }

    fn fresh_specialization(
        &mut self,
        prefix: &str,
        file: FileId,
        name: &str,
    ) -> ConversionResult<Global> {
        let module = self.source_module_name(file)?.replace('.', "_");
        let index = self.next_generated_global;
        self.fresh_generated_global(format_smolstr!("${prefix}_{module}_{name}_{index}"))
    }

    fn parameter_abstraction(
        &mut self,
        parameters: impl IntoIterator<Item = Parameter>,
        body: ExpressionId,
    ) -> ExpressionId {
        let patterns =
            parameters.into_iter().map(|parameter| self.pattern(PatternKind::Variable(parameter)));
        let patterns = patterns.collect_vec();
        self.abstraction(patterns, body)
    }

    fn evidence_abstraction(
        &mut self,
        parameters: impl IntoIterator<Item = Parameter>,
        body: ExpressionId,
    ) -> ExpressionId {
        let patterns =
            parameters.into_iter().map(|parameter| self.pattern(PatternKind::Variable(parameter)));
        let patterns = patterns.collect_vec();
        self.abstraction_with_implicit(patterns, body, true)
    }

    fn abstraction(&mut self, parameters: Vec<PatternId>, body: ExpressionId) -> ExpressionId {
        self.abstraction_with_implicit(parameters, body, false)
    }

    fn abstraction_with_implicit(
        &mut self,
        parameters: Vec<PatternId>,
        body: ExpressionId,
        implicit: bool,
    ) -> ExpressionId {
        if parameters.is_empty() {
            body
        } else {
            let parameters = parameters.into();
            self.expression(ExpressionKind::Abstraction { parameters, body, implicit })
        }
    }

    fn expression(&mut self, kind: ExpressionKind) -> ExpressionId {
        self.storage.allocate_expression(Expression { kind, origin: self.origin })
    }

    fn with_origin<T>(
        &mut self,
        origin: Option<Origin>,
        convert: impl FnOnce(&mut Context<'c, Q>) -> T,
    ) -> T {
        let Some(origin) = origin else {
            return convert(self);
        };
        let enclosing = self.origin.replace(origin);
        let converted = convert(self);
        self.origin = enclosing;
        converted
    }

    fn pattern(&mut self, kind: PatternKind) -> PatternId {
        self.storage.allocate_pattern(Pattern { kind, origin: self.origin })
    }

    fn label_field(&self, label: SmolStr) -> Field {
        Field { identity: FieldIdentity::Label(SmolStr::clone(&label)), name: label }
    }

    fn member_field(&self, (file_id, term_id): (FileId, TermItemId)) -> QueryResult<Field> {
        let indexed = self.indexed_module(file_id)?;
        let name = match &indexed.items[term_id].name {
            Some(name) => SmolStr::clone(name),
            None => self.term_fallback(term_id),
        };
        Ok(Field { identity: FieldIdentity::Member(file_id, term_id), name })
    }

    fn superclass_field(
        &self,
        superclass: checking::evidence::SuperclassId,
    ) -> ConversionResult<Field> {
        let identity = SuperclassIdentity {
            file_id: superclass.file_id,
            class: superclass.type_id,
            source: superclass.source_id,
        };
        let checked = if superclass.file_id == self.file_id {
            self.checked
        } else {
            &*self.queries.checked(superclass.file_id)?
        };
        let declaration = checked.tree.lookup_type_declaration(superclass.type_id);
        let class = declaration.and_then(|declaration| {
            let declaration = &checked.tree[declaration];
            if let checking_tree::TypeDeclarationKind::Class(class) = &declaration.declaration {
                Some(class)
            } else {
                None
            }
        });
        let candidate = class.and_then(|class| {
            class.superclasses.iter().enumerate().find(|(_, candidate)| candidate.id == superclass)
        });
        let (position, base) = match candidate {
            Some((position, candidate)) => {
                let base = self.constraint_class_name(candidate.constraint)?;
                (position, base.unwrap_or_else(|| SmolStr::new("Superclass")))
            }
            None => (0, SmolStr::new("Superclass")),
        };
        let name = format_smolstr!("{base}{position}");
        Ok(Field { identity: FieldIdentity::Superclass(identity), name })
    }

    fn constraint_class_name(&self, constraint: checking::TypeId) -> QueryResult<Option<SmolStr>> {
        let mut current = constraint;
        loop {
            match *self.queries.lookup_type(current) {
                checking::Type::Application(function, _)
                | checking::Type::KindApplication(function, _)
                | checking::Type::ConstraintOrigin(function, _) => current = function,
                checking::Type::Constructor(file_id, type_id)
                | checking::Type::Synonym(file_id, type_id) => {
                    return self.type_item_name(file_id, type_id);
                }
                checking::Type::Forall(_, _)
                | checking::Type::Constrained(_, _)
                | checking::Type::Function(_, _)
                | checking::Type::Row(_)
                | checking::Type::Services(_)
                | checking::Type::Rigid(_, _, _)
                | checking::Type::Integer(_)
                | checking::Type::String(..)
                | checking::Type::Unification(_)
                | checking::Type::Free(_)
                | checking::Type::Unknown(_) => return Ok(None),
            }
        }
    }

    fn source_module_name(&self, file_id: FileId) -> QueryResult<SmolStr> {
        if file_id == self.file_id {
            return Ok(SmolStr::clone(&self.module_name));
        }
        if let Some(dependency) = self.dependencies.get(&file_id) {
            return Ok(SmolStr::clone(&dependency.module_name));
        }
        let indexed = self.indexed_module(file_id)?;
        let name = indexed
            .name
            .clone()
            .expect("invariant violated: referenced checked module has no source module name");
        Ok(name)
    }

    fn indexed_module(&self, file_id: FileId) -> QueryResult<Arc<indexing::IndexedModule>> {
        if file_id == self.file_id {
            Ok(Arc::clone(&self.indexed))
        } else if let Some(indexed) =
            self.dependencies.get(&file_id).and_then(|dependency| dependency.indexed.as_ref())
        {
            Ok(Arc::clone(indexed))
        } else {
            if let Some(indexed) = self.indexed_dependencies.borrow().get(&file_id) {
                return Ok(Arc::clone(indexed));
            }
            let indexed = self.queries.indexed(file_id)?;
            self.indexed_dependencies.borrow_mut().insert(file_id, Arc::clone(&indexed));
            Ok(indexed)
        }
    }

    fn lowered_module(&self, file_id: FileId) -> QueryResult<Arc<lowering::LoweredModule>> {
        if file_id == self.file_id {
            Ok(Arc::clone(&self.lowered))
        } else {
            self.queries.lowered(file_id)
        }
    }

    fn term_operator_target(
        &self,
        file_id: FileId,
        term_id: TermItemId,
    ) -> QueryResult<Option<(FileId, TermItemId)>> {
        let indexed = self.indexed_module(file_id)?;
        if !matches!(indexed.items[term_id].kind, IndexedTermItemKind::Operator { .. }) {
            return Ok(None);
        }
        let lowered = self.lowered_module(file_id)?;
        let resolution = lowered.tree.get_term_item_kind(term_id).and_then(|kind| match kind {
            lowering::TermItemKind::Operator { resolution, .. } => *resolution,
            _ => None,
        });
        Ok(resolution)
    }

    fn type_operator_target(
        &self,
        file_id: FileId,
        type_id: indexing::TypeItemId,
    ) -> QueryResult<Option<(FileId, indexing::TypeItemId)>> {
        let indexed = self.indexed_module(file_id)?;
        if !matches!(indexed.items[type_id].kind, IndexedTypeItemKind::Operator { .. }) {
            return Ok(None);
        }
        let lowered = self.lowered_module(file_id)?;
        let resolution = lowered.tree.get_type_item_kind(type_id).and_then(|kind| match kind {
            lowering::TypeItemKind::Operator { resolution, .. } => *resolution,
            _ => None,
        });
        Ok(resolution)
    }

    fn type_item_name(
        &self,
        file_id: FileId,
        type_id: indexing::TypeItemId,
    ) -> QueryResult<Option<SmolStr>> {
        let indexed = self.indexed_module(file_id)?;
        Ok(indexed.items[type_id].name.clone())
    }

    fn term_global(&mut self, file_id: FileId, term_id: TermItemId) -> ConversionResult<Global> {
        let indexed = self.indexed_module(file_id)?;
        let item_name = if let Some(name) = &indexed.items[term_id].name {
            SmolStr::clone(name)
        } else {
            self.term_fallback(term_id)
        };
        self.register_dependency(file_id, Some(Arc::clone(&indexed)))?;
        Ok(Global { id: GlobalId::Term(file_id, term_id), item_name })
    }

    fn constructor_is_newtype(&self, file_id: FileId, term_id: TermItemId) -> QueryResult<bool> {
        let indexed = self.indexed_module(file_id)?;
        let Some(type_id) = indexed.constructor_type(term_id) else {
            return Ok(false);
        };
        Ok(matches!(indexed.items[type_id].kind, IndexedTypeItemKind::Newtype { .. }))
    }

    fn constructor_arity(&self, file_id: FileId, term_id: TermItemId) -> ConversionResult<usize> {
        let checked =
            if file_id == self.file_id { self.checked } else { &*self.queries.checked(file_id)? };
        let declaration_id = checked
            .tree
            .lookup_term(term_id)
            .ok_or_else(|| self.unsupported(UnsupportedState::MissingTermDeclaration(term_id)))?;
        let declaration = &checked.tree[declaration_id];
        let checking_tree::TermDeclarationKind::Constructor(constructor) = &declaration.kind else {
            unreachable!("invariant violated: constructor expression resolved to another term kind")
        };
        Ok(constructor.arguments.len())
    }

    fn instance_global(&mut self, origin: InstanceCandidateOrigin) -> ConversionResult<Global> {
        let identity = match origin {
            InstanceCandidateOrigin::Instance(file_id, id) => {
                InstanceIdentity::Declared(file_id, id)
            }
            InstanceCandidateOrigin::Derive(file_id, id) => InstanceIdentity::Derived(file_id, id),
        };
        let item_name = self.instance_name(identity)?;
        let file_id = match identity {
            InstanceIdentity::Declared(file_id, _) | InstanceIdentity::Derived(file_id, _) => {
                file_id
            }
        };
        self.register_dependency(file_id, None)?;
        Ok(Global { id: GlobalId::Instance(identity), item_name })
    }

    fn register_dependency(
        &mut self,
        file_id: FileId,
        indexed: Option<Arc<indexing::IndexedModule>>,
    ) -> QueryResult<()> {
        if file_id == self.file_id || self.dependencies.contains_key(&file_id) {
            return Ok(());
        }
        if self.module_is_virtual(file_id) {
            self.referenced_stylex_modules.insert(file_id);
            return Ok(());
        }
        let module_name = self.source_module_name(file_id)?;
        self.dependencies.insert(file_id, Dependency { module_name, indexed });
        Ok(())
    }

    fn instance_name(&self, identity: InstanceIdentity) -> QueryResult<SmolStr> {
        let origin = match identity {
            InstanceIdentity::Declared(file_id, id) => {
                InstanceCandidateOrigin::Instance(file_id, id)
            }
            InstanceIdentity::Derived(file_id, id) => InstanceCandidateOrigin::Derive(file_id, id),
        };
        let pretty = checking::tree::pretty::Pretty::new(self.queries, self.checked);
        pretty.render_instance_name_with_cache(
            self.file_id,
            origin,
            &mut self.instance_names.borrow_mut(),
        )
    }

    fn record_pun_source(
        &self,
        binder_id: checking_tree::BinderId,
        label: &str,
    ) -> Option<lowering::RecordPunId> {
        let checking_tree::BinderSource::Binder(source) = self.checked.tree[binder_id].source
        else {
            return None;
        };
        let lowering::BinderKind::Record { record } = self.lowered.tree.get_binder_kind(source)?
        else {
            return None;
        };
        record.iter().find_map(|field| {
            let lowering::BinderRecordItem::RecordPun { id, name } = field else {
                return None;
            };
            name.as_deref().filter(|name| *name == label).map(|_| *id)
        })
    }

    fn record_pun_name(&self, source: lowering::RecordPunId) -> SmolStr {
        match self.record_pun_names.get(&source) {
            Some(name) => SmolStr::clone(name),
            None => format_smolstr!("pun{}", source.into_raw().get()),
        }
    }

    fn term_fallback(&self, term_id: TermItemId) -> SmolStr {
        format_smolstr!("term{}", term_id.into_raw().into_u32())
    }

    fn unsupported(&self, state: UnsupportedState) -> ConversionError {
        ModuleError::Unsupported { file_id: self.file_id, state }.into()
    }
}

fn lowercase_initial(name: &str) -> Option<String> {
    let mut characters = name.chars();
    let first = characters.next()?;
    let first = first.to_lowercase().collect::<String>();
    Some(format!("{first}{}", characters.as_str()))
}
