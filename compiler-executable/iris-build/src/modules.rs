use std::collections::{HashMap, HashSet};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use building::QueryEngine;
use files::FileId;
use itertools::Itertools;
use prim_constants::MODULE_MAP;
use rayon::prelude::*;
use smol_str::SmolStr;

use super::compile::{BuildEvent, CompileError, Progress};
use super::plan::BuildPlan;
use super::schedule::{self, TaskGraph, TaskId};

const RESOLVE_COST_PER_SOURCE_BYTE: u64 = 1;
const CHECK_COST_PER_SOURCE_BYTE: u64 = 4;
const GENERATE_COST_PER_SOURCE_BYTE: u64 = 2;

enum ModuleTask {
    CheckedCore,
    FunctionalCore,
    Resolve(FileId),
    Check(FileId, Option<SmolStr>),
    Generate(FileId),
}

impl ModuleTask {
    fn execute(&self, engine: &QueryEngine) -> Result<(), CompileError> {
        let engine = engine.snapshot();
        match *self {
            ModuleTask::CheckedCore => {
                engine.checked_core()?;
            }
            ModuleTask::FunctionalCore => {
                engine.functional_core()?;
            }
            ModuleTask::Resolve(file_id) => {
                engine.resolved(file_id)?;
                engine.lowered(file_id)?;
                engine.grouped(file_id)?;
                engine.bracketed(file_id)?;
                engine.sectioned(file_id)?;
            }
            ModuleTask::Check(file_id, _) => {
                engine.checked(file_id)?;
            }
            ModuleTask::Generate(file_id) => {
                engine.foreign_validation(file_id)?;
                let _ = engine.javascript(file_id)?;
            }
        }
        Ok(())
    }
}

struct SurveyedModule {
    file_id: FileId,
    name: Option<SmolStr>,
    source_bytes: u64,
    imports: Vec<FileId>,
}

fn survey_module(engine: &QueryEngine, file_id: FileId) -> Result<SurveyedModule, CompileError> {
    let engine = engine.snapshot();
    let content = engine.content(file_id)?;
    let indexed = engine.indexed(file_id)?;
    let imports = indexed
        .imports
        .values()
        .filter_map(|import| engine.module_file(import.name.as_deref()?))
        .chain([engine.prim_id()])
        .collect_vec();
    Ok(SurveyedModule {
        file_id,
        name: indexed.name.clone(),
        source_bytes: content.len() as u64,
        imports,
    })
}

fn survey_modules(
    engine: &QueryEngine,
    file_ids: &[FileId],
) -> Result<Vec<SurveyedModule>, CompileError> {
    let surveyed = file_ids.par_iter().map(|&file_id| survey_module(engine, file_id));
    surveyed.collect()
}

#[derive(Clone, Copy)]
struct FrontendTasks {
    resolve: TaskId,
    check: TaskId,
}

#[derive(Default)]
struct ModuleTasks {
    graph: TaskGraph,
    tasks: Vec<ModuleTask>,
}

impl ModuleTasks {
    fn new(engine: &QueryEngine, sources: &[FileId]) -> Result<ModuleTasks, CompileError> {
        let mut module_tasks = ModuleTasks::default();
        if sources.is_empty() {
            return Ok(module_tasks);
        }

        let surveyed_sources = survey_modules(engine, sources)?;
        let imported = surveyed_sources.iter().flat_map(|module| module.imports.iter().copied());
        let imported = imported.collect::<HashSet<_>>();
        let builtins = MODULE_MAP
            .iter()
            .filter_map(|(name, _)| engine.module_file(name))
            .filter(|builtin| imported.contains(builtin))
            .collect_vec();
        let surveyed_builtins = survey_modules(engine, &builtins)?;
        let mut surveyed = surveyed_builtins.into_iter().chain(surveyed_sources).collect_vec();
        let modules = surveyed.iter().enumerate().map(|(index, module)| (module.file_id, index));
        let modules = modules.collect::<HashMap<_, _>>();

        let checked_core = module_tasks.add(ModuleTask::CheckedCore, 0);
        let functional_core = module_tasks.add(ModuleTask::FunctionalCore, 0);
        module_tasks.graph.add_dependency(functional_core, checked_core);

        let frontend = surveyed.iter_mut().enumerate().map(|(index, module)| {
            let resolve_cost = module.source_bytes * RESOLVE_COST_PER_SOURCE_BYTE;
            let resolve = module_tasks.add(ModuleTask::Resolve(module.file_id), resolve_cost);
            let check_cost = module.source_bytes * CHECK_COST_PER_SOURCE_BYTE;
            let name = (index >= builtins.len())
                .then(|| module.name.take().unwrap_or_else(|| "<unknown>".into()));
            let check = module_tasks.add(ModuleTask::Check(module.file_id, name), check_cost);
            module_tasks.graph.add_continuation(resolve, check);
            module_tasks.graph.add_dependency(check, checked_core);
            FrontendTasks { resolve, check }
        });
        let frontend = frontend.collect_vec();

        for (module, tasks) in surveyed.iter().zip(&frontend) {
            let imports = module.imports.iter().filter_map(|import| modules.get(import));
            for import in imports {
                module_tasks.graph.add_dependency(tasks.resolve, frontend[*import].resolve);
                module_tasks.graph.add_dependency(tasks.check, frontend[*import].check);
            }
        }
        let (builtin_tasks, source_tasks) = frontend.split_at(builtins.len());
        for tasks in builtin_tasks {
            module_tasks.graph.add_dependency(checked_core, tasks.resolve);
        }
        for (module, tasks) in surveyed[builtins.len()..].iter().zip(source_tasks) {
            let generate_cost = module.source_bytes * GENERATE_COST_PER_SOURCE_BYTE;
            let generate = module_tasks.add(ModuleTask::Generate(module.file_id), generate_cost);
            module_tasks.graph.add_continuation(tasks.check, generate);
            module_tasks.graph.add_dependency(generate, functional_core);
        }

        Ok(module_tasks)
    }

    fn add(&mut self, task: ModuleTask, cost: u64) -> TaskId {
        self.tasks.push(task);
        self.graph.add_task(cost)
    }
}

pub(crate) fn execute(
    engine: &QueryEngine,
    plan: &BuildPlan,
    sources: &HashMap<PathBuf, FileId>,
    progress: Progress<'_>,
) -> Result<(), CompileError> {
    let mut source_ids = Vec::with_capacity(sources.len());
    let mut remaining = Vec::new();
    let mut owners = HashMap::new();
    for (index, package) in plan.packages().enumerate() {
        let files = package.source_paths.iter().map(|path| sources[path]);
        if matches!(progress, Progress::Packages(_)) {
            remaining.push((&package.name, AtomicUsize::new(files.len())));
            owners.extend(files.clone().map(|file| (file, index)));
        }
        source_ids.extend(files);
    }
    let module_tasks = ModuleTasks::new(engine, &source_ids)?;
    let started = AtomicUsize::new(0);
    let total = source_ids.len();
    schedule::execute_prioritized(&module_tasks.graph, &|task: TaskId| {
        let task = &module_tasks.tasks[task.index()];
        if let (Progress::Modules, ModuleTask::Check(_, Some(name))) = (progress, task) {
            let mut stderr = io::stderr().lock();
            let current = started.fetch_add(1, Ordering::Relaxed) + 1;
            let width = total.ilog10() as usize + 1;
            let _ = writeln!(stderr, "[{current:width$} of {total}] Compiling {name}");
        }
        task.execute(engine)?;
        if let (Progress::Packages(report), ModuleTask::Generate(file_id)) = (progress, task) {
            let (name, count) = &remaining[owners[file_id]];
            if count.fetch_sub(1, Ordering::Relaxed) == 1 {
                report(BuildEvent::PackageCompleted { package_name: SmolStr::clone(name) });
            }
        }
        Ok(())
    })
}
