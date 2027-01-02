use files::ForeignSourceKind;
use functional::initializers::{
    cyclic_initializers, initializer_components, initializer_postorder,
};
use functional::tree::{
    Declaration, DeclarationKind, EffectExpression, ExpressionKind, GlobalId, InlineHint,
    Module as FunctionalModule, Origin,
};
use itertools::{Itertools, izip};
use oxc_allocator::Allocator;
use rustc_hash::{FxHashMap, FxHashSet};
use smol_str::{SmolStr, format_smolstr};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::convert::generator::names::NameAllocator;
use crate::convert::generator::render::case::{ArrayLookups, uses_array_lookup};
use crate::convert::generator::render::declaration::{
    render_constructors, render_foreign_declarations, render_lazy_initializers,
    render_source_functions, render_value_declarations,
};
use crate::convert::generator::render::inline::is_abstraction;
use crate::convert::generator::render::references::GlobalTraversal;
use crate::convert::generator::render::structure::{
    ReachableExpressions, collect_module_references, has_local_lazy_initializers,
    has_runtime_operators, instance_initializers,
};
use crate::convert::generator::render::stylex::{collect_stylex_references, collect_stylex_theme};
use crate::convert::generator::render::tail_call::{
    TailCallIdentity, TailCallProfile, global_profiles, tail_call_groups,
};
use crate::convert::generator::render::{
    ForeignImport, FunctionContext, FunctionRenderer, Generator, ModuleRenderer, NamedImport,
    OutputFile, global_file, partial,
};
use crate::error::{ModuleDiagnostic, ModuleResult};
use crate::module::{
    Module, ModuleFiles, STYLEX_THEME_FILENAME, foreign_filename, foreign_module_filename,
    module_filename, runtime_filename, stylex_theme_module_filename,
};
use crate::program_text::ProgramText;
use crate::tree::Tree;
use crate::writer::Writer;

impl<'m> Generator<'m> {
    pub fn new<Q>(
        module: &'m FunctionalModule,
        foreign_kind: Option<ForeignSourceKind>,
        queries: &Q,
    ) -> building_types::QueryResult<Generator<'m>>
    where
        Q: crate::ExternalQueries,
    {
        let mut allocator = NameAllocator::default();
        let mut global_names = FxHashMap::default();
        let mut reference_readers = FxHashMap::default();
        for declaration in module.declarations.iter() {
            let name = allocator.allocate(&declaration.global.item_name);
            global_names.insert(declaration.global.id, name);

            if declaration.exported
                && !matches!(
                    module.directives.get(&declaration.global.id),
                    Some(InlineHint::Explicit(2..))
                )
                && let Some(reader) = super::effect::reference_reader(&module.storage, declaration)
            {
                reference_readers.insert(declaration.global.id, reader);
            }
        }

        let mut module_dependencies = FxHashMap::default();
        for dependency in module.dependencies.iter() {
            module_dependencies.entry(dependency.file_id).or_insert(dependency);
        }

        let external_references = collect_module_references(module);
        let reachable = ReachableExpressions::new(module);
        let mut array_lookups = None;
        let mut foreign_forwarders = FxHashMap::default();
        let referenced_files = external_references.iter().map(|global| global_file(global.id));
        for file in referenced_files.unique().chain(foreign_kind.map(|_| module.file_id)) {
            foreign_forwarders.extend(queries.foreign_forwarders(file)?);

            if module_dependencies.get(&file).is_some_and(|d| d.module_name == "Data.Array")
                && reachable.any(|kind| uses_array_lookup(&module.storage, kind, file))
                && let Ok(owner) = queries.functional(file)?
            {
                array_lookups = ArrayLookups::collect(&owner);
            }
        }

        let results = module.storage.expressions().filter_map(|(_, expression)| {
            let ExpressionKind::Effect { effect: EffectExpression::Bind { parameter, .. } } =
                &expression.kind
            else {
                return None;
            };
            Some(parameter.id)
        });
        let mut unused_effect_results = results.collect::<FxHashSet<_>>();
        if !unused_effect_results.is_empty() {
            for (_, expression) in module.storage.expressions() {
                if let ExpressionKind::Local { parameter } = &expression.kind {
                    unused_effect_results.remove(&parameter.id);
                }
            }
        }

        if !reference_readers.is_empty() {
            let mut calls = FxHashMap::default();
            for id in reachable.direct_calls().filter(|id| reference_readers.contains_key(id)) {
                *calls.entry(id).or_insert(0) += 1;
            }
            reference_readers.retain(|id, _| matches!(calls.get(id), Some(1 | 2)));
        }

        let has_stylex = reachable.any(|kind| matches!(kind, ExpressionKind::StyleX(_)));
        let stylex_references =
            if has_stylex { collect_stylex_references(module) } else { Vec::new() };
        let foreign_references = external_references
            .iter()
            .filter(|global| module.foreign_references.contains(&global.id));

        let mut external_named_imports = FxHashMap::default();
        for global in stylex_references.iter().chain(foreign_references) {
            let file_id = global_file(global.id);
            let dependency = module_dependencies
                .get(&file_id)
                .expect("invariant violated: external global has no module dependency");
            let preferred = format_smolstr!("{}_{}", dependency.module_name, global.item_name);
            let local_binding_name = allocator.allocate(preferred.replace('.', "_"));
            let foreign = if module.foreign_references.contains(&global.id) {
                Some(
                    queries
                        .foreign_file(file_id)?
                        .map_or(ForeignSourceKind::JavaScript, |f| f.kind()),
                )
            } else {
                None
            };
            let binding = NamedImport {
                exported_name: SmolStr::clone(&global.item_name),
                local_binding_name,
                foreign,
                rendered: Cell::new(false),
            };
            external_named_imports.insert(global.id, binding);
        }

        let mut external_module_namespaces = FxHashMap::default();
        for global in external_references
            .iter()
            .filter(|global| !external_named_imports.contains_key(&global.id))
        {
            let file_id = global_file(global.id);
            let dependency = module_dependencies
                .get(&file_id)
                .expect("invariant violated: external global has no module dependency");
            external_module_namespaces
                .entry(file_id)
                .or_insert_with(|| allocator.allocate(dependency.module_name.replace('.', "_")));
        }

        let stylex_namespace = has_stylex.then(|| allocator.allocate("$stylex"));
        let stylex_theme = if has_stylex { collect_stylex_theme(module) } else { None };

        let has_foreign = module
            .declarations
            .iter()
            .any(|declaration| matches!(declaration.kind, DeclarationKind::Foreign { .. }));
        let foreign_import = has_foreign.then(|| ForeignImport {
            namespace: allocator.allocate("$foreign"),
            kind: foreign_kind.unwrap_or(ForeignSourceKind::JavaScript),
        });

        let mut pure_partials = Default::default();
        let (lazy_globals, direct_instances) =
            instance_initializers(queries, module, &mut pure_partials)?;
        let value_declarations =
            sorted_value_declarations(module, &lazy_globals, &direct_instances);
        partial::pure_partials(
            queries,
            module,
            &value_declarations,
            &lazy_globals,
            &direct_instances,
            &mut pure_partials,
        )?;

        let requires_runtime = !lazy_globals.is_empty()
            || has_local_lazy_initializers(module, &reachable)
            || has_runtime_operators(&reachable);
        let runtime_namespace = allocator.allocate("$runtime");
        let lazy_global_names = lazy_globals.into_iter().map(|id| {
            let global_name = &global_names[&id];
            let lazy_name = allocator.allocate(format_smolstr!("$lazy_{global_name}"));
            (id, lazy_name)
        });
        let lazy_global_names = lazy_global_names.collect();

        let mut global_tail_call_groups = Vec::new();
        let mut global_tail_call_group_positions = FxHashMap::default();
        for profiles in global_profiles(module) {
            let dispatcher_name = |profiles: &[TailCallProfile]| {
                let mut dispatcher_names = profiles.iter().map(|profile| {
                    let TailCallIdentity::Global(global) = profile.identity else {
                        unreachable!("invariant violated: global tail-call group contains a local")
                    };
                    global_names[&global].as_str()
                });
                let dispatcher_suffix = dispatcher_names.join("_");
                allocator.allocate(format_smolstr!("$tail_{dispatcher_suffix}"))
            };
            for group in tail_call_groups(module, &profiles, dispatcher_name) {
                let position = global_tail_call_groups.len();
                for profile in &group.profiles {
                    let TailCallIdentity::Global(global) = profile.identity else {
                        unreachable!("invariant violated: global tail-call group contains a local")
                    };
                    global_tail_call_group_positions.insert(global, position);
                }
                global_tail_call_groups.push(group);
            }
        }
        let reserved_module_names = allocator.allocated_names().cloned().collect();
        let reserved_module_names = Rc::new(reserved_module_names);

        Ok(Generator {
            module,
            module_dependencies,
            global_names,
            unused_effect_results,
            reference_readers,
            external_module_namespaces,
            rendered_module_namespaces: RefCell::default(),
            external_named_imports,
            stylex_namespace,
            stylex_theme,
            foreign_import,
            runtime_namespace,
            requires_runtime: Cell::new(requires_runtime),
            lazy_global_names,
            value_declarations,
            pure_partials,
            array_lookups,
            foreign_forwarders,
            global_tail_call_groups,
            global_tail_call_group_positions,
            reserved_module_names,
        })
    }

    pub(crate) fn generate(self) -> ModuleResult<Module> {
        let allocator = Allocator::default();
        let program_text = ProgramText::new();
        let mut tree = Tree::new(&allocator, ProgramText::clone(&program_text));
        let mut writer = Writer::new(&allocator, program_text);
        let initializer_cycle = {
            let mut renderer = ModuleRenderer {
                generator: &self,
                tree: &mut tree,
                writer: &mut writer,
                file: OutputFile::Index,
            };
            render_constructors(&mut renderer);
            render_source_functions(&mut renderer)?;
            render_foreign_declarations(&mut renderer);
            render_lazy_initializers(&mut renderer)?;
            let initializer_cycle =
                render_value_declarations(&mut renderer, &self.value_declarations)?;
            render_exports(&mut renderer);
            initializer_cycle
        };
        writer.prepend(|writer| {
            let mut renderer = ModuleRenderer {
                generator: &self,
                tree: &mut tree,
                writer,
                file: OutputFile::Index,
            };
            render_imports(&mut renderer);
        });
        let stylex_theme_source = if let Some(theme) = &self.stylex_theme {
            let program_text = ProgramText::new();
            let mut tree = Tree::new(&allocator, ProgramText::clone(&program_text));
            let mut writer = Writer::new(&allocator, program_text);
            let mut renderer = ModuleRenderer {
                generator: &self,
                tree: &mut tree,
                writer: &mut writer,
                file: OutputFile::StyleXTheme(theme),
            };
            render_imports(&mut renderer);
            let initializer_cycle =
                render_value_declarations(&mut renderer, &self.value_declarations)?;
            debug_assert!(
                initializer_cycle.is_empty(),
                "invariant violated: statically evaluable StyleX theme values form a cycle"
            );
            render_exports(&mut renderer);
            Some(writer.finish())
        } else {
            None
        };

        let dependencies = self.module.dependencies.iter().map(|dependency| dependency.file_id);
        let dependencies = dependencies.collect_vec();
        let diagnostics = if initializer_cycle.is_empty() {
            Vec::new()
        } else {
            vec![ModuleDiagnostic::InitializerCycle { declarations: initializer_cycle }]
        };
        let requires_runtime = self.requires_runtime.get();
        let foreign_kind = self.foreign_import.as_ref().map(|foreign_import| foreign_import.kind);
        let (index_source, index_mappings) = writer.finish_with_mappings();
        let files =
            ModuleFiles::new(index_source, index_mappings, stylex_theme_source, foreign_kind);
        Ok(Module::new(
            self.module.file_id,
            self.module.name.to_string(),
            dependencies,
            diagnostics,
            requires_runtime,
            files,
        ))
    }

    pub(super) fn renderer<'a, 't>(
        &'a self,
        tree: &'a mut Tree<'t>,
        writer: &'a mut Writer<'t>,
        context: &'a mut FunctionContext,
    ) -> FunctionRenderer<'a, 'm, 't> {
        FunctionRenderer { generator: self, tree, writer, context }
    }
}

fn render_imports(renderer: &mut ModuleRenderer<'_, '_, '_>) {
    let ModuleRenderer { generator, tree, writer, file } = renderer;
    if let OutputFile::StyleXTheme(theme) = file {
        render_named_imports(generator, tree, writer, theme.imports.iter().copied());
        render_stylex_import(generator, tree, writer);
        return;
    }

    if generator.requires_runtime.get() {
        let path = format!("../{}", runtime_filename());
        writer.import_namespace(&generator.runtime_namespace, &path);
    }

    let rendered_module_namespaces = generator.rendered_module_namespaces.borrow();
    let dependencies = &generator.module.dependencies;
    let original = dependencies.iter().filter(|dependency| dependency.runtime);
    let added = dependencies.iter().filter(|dependency| {
        !dependency.runtime && rendered_module_namespaces.contains(&dependency.file_id)
    });
    for dependency in original.chain(added) {
        let _origin = tree.enter_origin(dependency.import.map(Origin::Import));
        let path = format!("../{}", module_filename(&dependency.module_name));
        if rendered_module_namespaces.contains(&dependency.file_id) {
            let namespace = generator
                .external_module_namespaces
                .get(&dependency.file_id)
                .expect("invariant violated: external JavaScript global has no module namespace");
            writer.import_namespace(namespace, &path);
        } else if !generator.external_named_imports.iter().any(|(&id, binding)| {
            global_file(id) == dependency.file_id
                && binding.foreign.is_none()
                && !generator.module.stylex_theme_imports.contains(&id)
        }) {
            writer.import_named(&[], &path);
        }
    }
    render_named_imports(generator, tree, writer, generator.external_named_imports.keys().copied());
    if let Some(theme) = &generator.stylex_theme {
        let definitions = generator
            .module
            .declarations
            .iter()
            .filter(|declaration| theme.definitions.contains(&declaration.global.id))
            .collect_vec();
        let first_definition = definitions.first().and_then(|declaration| declaration.origin);
        let _origin = tree.enter_origin(first_definition);
        let bindings = definitions.iter().map(|declaration| {
            let local = generator.global_name(declaration.global.id);
            (declaration.global.item_name.as_str(), local)
        });
        let bindings = bindings.collect_vec();
        writer.import_named(&bindings, &format!("./{STYLEX_THEME_FILENAME}"));
    }
    render_stylex_import(generator, tree, writer);
    if let Some(foreign_import) = &generator.foreign_import {
        let first_foreign_declaration = generator
            .module
            .declarations
            .iter()
            .find(|declaration| matches!(declaration.kind, DeclarationKind::Foreign { .. }))
            .and_then(|declaration| declaration.origin);
        let _origin = tree.enter_origin(first_foreign_declaration);
        let path = format!("./{}", foreign_filename(foreign_import.kind));
        writer.import_namespace(&foreign_import.namespace, &path);
    }
}

fn render_stylex_import(generator: &Generator<'_>, tree: &mut Tree<'_>, writer: &mut Writer<'_>) {
    let Some(namespace) = &generator.stylex_namespace else {
        return;
    };
    let _origin = tree.enter_origin(generator.module.stylex_import.map(Origin::Import));
    writer.import_namespace(namespace, "@stylexjs/stylex");
}

/// StyleX resolves an imported theme value only when the import names the defining module's
/// theme file. Other values are imported from the module itself, which re-exports its theme.
fn render_named_imports(
    generator: &Generator<'_>,
    tree: &mut Tree<'_>,
    writer: &mut Writer<'_>,
    globals: impl Iterator<Item = GlobalId>,
) {
    let mut groups = FxHashMap::<_, Vec<_>>::default();
    for global in globals {
        let binding = generator
            .external_named_imports
            .get(&global)
            .expect("invariant violated: external value has no named import");
        let theme = generator.module.stylex_theme_imports.contains(&global);
        let group = groups.entry((global_file(global), theme, binding.foreign)).or_default();
        if binding.foreign.is_none() || binding.rendered.get() {
            group.push((binding.exported_name.as_str(), binding.local_binding_name.as_str()));
        }
    }
    let mut groups = groups.into_iter().collect_vec();
    groups.sort_by_key(|&((file_id, theme, foreign), _)| {
        (generator.module_dependency(file_id).module_name.as_str(), theme, foreign)
    });
    for ((file_id, theme, foreign), mut bindings) in groups {
        let dependency = generator.module_dependency(file_id);
        let _origin = tree.enter_origin(dependency.import.map(Origin::Import));
        let filename = if let Some(kind) = foreign {
            foreign_module_filename(&dependency.module_name, kind)
        } else if theme {
            stylex_theme_module_filename(&dependency.module_name)
        } else {
            module_filename(&dependency.module_name)
        };
        bindings.sort_unstable();
        writer.import_named(&bindings, &format!("../{filename}"));
    }
}

fn sorted_value_declarations<'m>(
    module: &'m FunctionalModule,
    lazy: &FxHashSet<GlobalId>,
    direct_instances: &FxHashSet<GlobalId>,
) -> Vec<(&'m Declaration, bool)> {
    let values = module
        .declarations
        .iter()
        .filter(|declaration| matches!(declaration.kind, DeclarationKind::Value(_)));
    let mut values = values.collect_vec();
    // An ordinary initializer can call a source function whose body uses generated evidence.
    // Prefer generated declarations whenever explicit dependencies leave their order unconstrained.
    values.sort_by_key(|declaration| !matches!(declaration.global.id, GlobalId::Generated(_, _)));
    let positions = values
        .iter()
        .enumerate()
        .map(|(position, declaration)| (declaration.global.id, position))
        .collect::<FxHashMap<_, _>>();
    let mut dependencies = vec![Vec::new(); values.len()];
    let mut lexical_dependencies = vec![Vec::new(); values.len()];
    let mut referenced_helpers = FxHashSet::default();
    let mut traversal = GlobalTraversal::default();
    let entries = izip!(&values, &mut dependencies, &mut lexical_dependencies);
    for (declaration, strict, lexical) in entries {
        let DeclarationKind::Value(expression) = declaration.kind else {
            unreachable!("invariant violated: expected value declaration")
        };
        let source_is_lazy = lazy.contains(&declaration.global.id);
        traversal.visit(module, expression, false, |global| {
            let Some(&dependency) = positions.get(&global.id) else {
                return;
            };
            if !source_is_lazy || !lazy.contains(&global.id) {
                strict.push(dependency);
            }
        });
        strict.sort_unstable();
        strict.dedup();

        traversal.visit(module, expression, true, |global| {
            if let Some(&dependency) = positions.get(&global.id) {
                lexical.push(dependency);
                if matches!(global.id, GlobalId::Generated(..)) {
                    referenced_helpers.insert(global.id);
                }
            }
        });
        lexical.sort_unstable();
        lexical.dedup();
    }

    let cyclic = cyclic_initializers(&dependencies);
    let ordered = initializer_postorder(&dependencies);
    let mut strict_positions = vec![0; values.len()];
    for (rank, &position) in ordered.iter().enumerate() {
        let Some(slot) = strict_positions.get_mut(position) else {
            unreachable!("invariant violated: postorder must refer to a value")
        };
        *slot = rank;
    }

    // A hoisted function can read another group's values when an initializer calls it.
    // Order lexical groups first, but preserve strict order within each group: delayed
    // references establish group membership, not proof of an eager initializer cycle.
    let mut components = initializer_components(&lexical_dependencies);
    for component in &mut components {
        component.sort_unstable_by_key(|&position| {
            let Some((value, &rank)) = values.get(position).zip(strict_positions.get(position))
            else {
                unreachable!("invariant violated: component must refer to a ranked value")
            };
            let direct = direct_instances.contains(&value.global.id);
            (!direct, rank)
        });
    }

    let declarations = components.into_iter().flatten().filter_map(|position| {
        let Some((&value, &cyclic)) = values.get(position).zip(cyclic.get(position)) else {
            unreachable!("invariant violated: component must refer to a value")
        };
        let id = value.global.id;
        if matches!(id, GlobalId::Generated(..))
            && !value.exported
            && !referenced_helpers.contains(&id)
            && let DeclarationKind::Value(root) = value.kind
            && let ExpressionKind::Global { global } = &module.storage[root].kind
            && let Some(&target) = positions.get(&global.id)
            && let Some(function) = values.get(target)
            && let DeclarationKind::Value(body) = function.kind
            && is_abstraction(&module.storage[body].kind)
        {
            return None;
        }
        Some((value, cyclic))
    });
    declarations.collect_vec()
}

fn render_exports(renderer: &mut ModuleRenderer<'_, '_, '_>) {
    let ModuleRenderer { generator, tree, writer, file } = renderer;
    for declaration in generator.module.declarations.iter() {
        if !file.exports(generator, declaration)
            || file.declaration_is_inline_exported(generator, declaration)
        {
            continue;
        }
        let _origin = tree.enter_origin(declaration.origin);
        let local = generator.global_name(declaration.global.id);
        writer.export(local, &declaration.global.item_name);
    }
    if let OutputFile::Index = file {
        if let Some(theme) = &generator.stylex_theme {
            let definitions = generator
                .module
                .declarations
                .iter()
                .filter(|declaration| theme.definitions.contains(&declaration.global.id))
                .map(|declaration| declaration.global.item_name.to_string());
            writer.export_from(definitions.collect_vec(), &format!("./{STYLEX_THEME_FILENAME}"));
        }
        for exports in generator.module.surface.indirect.iter() {
            let specifiers = exports.globals.iter().map(|global| global.item_name.to_string());
            let dependency = generator.module_dependency(exports.file_id);
            let path = format!("../{}", module_filename(&dependency.module_name));
            writer.export_from(specifiers.collect_vec(), &path);
        }
    }
}

impl OutputFile<'_> {
    /// Whether this file renders the declaration, if it is a value: a module's theme definitions
    /// render only in its theme file, which renders nothing else except the values they read.
    pub(super) fn renders_value(
        self,
        generator: &Generator<'_>,
        declaration: &Declaration,
    ) -> bool {
        let id = declaration.global.id;
        match self {
            OutputFile::Index => {
                generator.stylex_theme.as_ref().is_none_or(|theme| !theme.definitions.contains(&id))
            }
            OutputFile::StyleXTheme(theme) => theme.declarations.contains(&id),
        }
    }

    /// A theme file exports only the theme definitions; the values they read stay private to it,
    /// while the module's own file re-exports the definitions.
    fn exports(self, generator: &Generator<'_>, declaration: &Declaration) -> bool {
        match self {
            OutputFile::StyleXTheme(theme) => theme.definitions.contains(&declaration.global.id),
            OutputFile::Index => declaration.exported && self.renders_value(generator, declaration),
        }
    }

    pub(super) fn declaration_is_inline_exported(
        self,
        generator: &Generator<'_>,
        declaration: &Declaration,
    ) -> bool {
        let local = generator.global_name(declaration.global.id);
        self.exports(generator, declaration) && local == declaration.global.item_name
    }
}
