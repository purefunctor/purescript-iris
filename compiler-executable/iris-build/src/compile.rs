use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use std::{fs, io, iter};

use building::{
    DiskObservation, ForeignEvent, LifecycleEvent, QueryError, SourceEvent, SourceUnitKey,
};
use files::{FileId, ForeignSourceKind};
use iris_diagnostics::Severity;
use itertools::Itertools;
use rayon::prelude::*;
use smol_str::SmolStr;
use thiserror::Error;
use url::Url;

use super::compilation::{CompilationState, MaterializedPrim};
use super::events::{BuildEvent, BuildEventSink, BuildOutcome};
use super::output::{
    BuildOutput, GeneratedModule, OutputError, PublishedModule, PublishedOutput, StagedOutput,
};
use super::ownership::{SourceOwner, SourcePackage};
use super::packages::DiscoveredPackage;
use super::plan::{BuildPlan, BuildPlanError, PackageInput, SelectedSource};
use super::{modules, walk};

pub(crate) struct BuildConfig<'a> {
    pub root: PathBuf,
    pub output: BuildOutput,
    pub source_globs: Vec<PathBuf>,
    pub packages: Vec<DiscoveredPackage>,
    pub color: bool,
    pub diagnostics: bool,
    pub teardown: Teardown,
    pub events: &'a dyn BuildEventSink,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Teardown {
    Release,
    Forget,
}

#[derive(Debug, Error)]
pub enum CompileError {
    #[error("compilation failed")]
    Diagnostics { reported: bool },
    #[error("failed to convert path to a file URL: {0}")]
    InvalidPath(PathBuf),
    #[error("no input files found")]
    NoInputs,
    #[error(transparent)]
    BuildPlan(#[from] BuildPlanError),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Output(#[from] OutputError),
    #[error(transparent)]
    Query(#[from] QueryError),
    #[error(transparent)]
    Walk(#[from] walk::Error),
}

pub(crate) type ProjectCompilation = CompilationState<(), SourceOwner>;

pub(crate) enum Compiled {
    NoInputs,
    Diagnostics,
    Changed(Vec<PublishedModule>),
    Succeeded(Vec<GeneratedModule>),
}

pub struct InitialBuildConfig<'a, Metadata, SourceMetadata> {
    pub root: &'a Path,
    pub source_globs: &'a [PathBuf],
    pub excluded: &'a [PathBuf],
    pub packages: Vec<PackageInput>,
    pub prim_metadata: Metadata,
    pub source_metadata: SourceMetadata,
    pub events: &'a dyn BuildEventSink,
}

pub struct InitialBuild<Version, Metadata> {
    compilation: CompilationState<Version, Metadata>,
    source_paths: BTreeSet<PathBuf>,
    report: InitialBuildReport,
}

pub(crate) struct InitialBuildReport {
    sources: Vec<FileId>,
    diagnostics: Vec<iris_diagnostics::DiagnosticCollection>,
    has_errors: bool,
    no_inputs: bool,
    failure: Option<CompileError>,
    duration: std::time::Duration,
}

pub(crate) struct InitialBuildParts<Version, Metadata> {
    pub compilation: CompilationState<Version, Metadata>,
    pub source_paths: BTreeSet<PathBuf>,
    pub report: InitialBuildReport,
}

impl<Version, Metadata> InitialBuild<Version, Metadata> {
    pub fn compilation(&self) -> &CompilationState<Version, Metadata> {
        &self.compilation
    }

    pub fn sources(&self) -> &[FileId] {
        &self.report.sources
    }

    pub fn has_errors(&self) -> bool {
        self.report.has_errors
    }

    pub fn duration(&self) -> std::time::Duration {
        self.report.duration
    }

    pub fn into_compilation(self) -> CompilationState<Version, Metadata> {
        self.compilation
    }

    pub(crate) fn into_parts(self) -> InitialBuildParts<Version, Metadata> {
        InitialBuildParts {
            compilation: self.compilation,
            source_paths: self.source_paths,
            report: self.report,
        }
    }
}

pub fn build_initial<Version, Metadata, SourceMetadata>(
    config: InitialBuildConfig<'_, Metadata, SourceMetadata>,
) -> Result<InitialBuild<Version, Metadata>, CompileError>
where
    Version: Clone + Ord,
    Metadata: Clone,
    SourceMetadata: for<'path> Fn(&'path Path) -> Metadata,
{
    build_initial_with(config, None, |compilation, plan, sources, events| {
        modules::execute(compilation.query_engine(), plan, sources, events, &|_, _| {})
    })
}

fn build_initial_with<Version, Metadata, SourceMetadata>(
    config: InitialBuildConfig<'_, Metadata, SourceMetadata>,
    selected_paths: Option<Vec<PathBuf>>,
    execute: impl FnOnce(
        &CompilationState<Version, Metadata>,
        &BuildPlan,
        &HashMap<PathBuf, FileId>,
        &dyn BuildEventSink,
    ) -> Result<(), CompileError>,
) -> Result<InitialBuild<Version, Metadata>, CompileError>
where
    Version: Clone + Ord,
    Metadata: Clone,
    SourceMetadata: for<'path> Fn(&'path Path) -> Metadata,
{
    let InitialBuildConfig {
        root,
        source_globs,
        excluded,
        packages,
        prim_metadata,
        source_metadata,
        events,
    } = config;
    let started = Instant::now();
    let selected_paths = match selected_paths {
        Some(paths) => paths,
        None => walk::walk_filtered(root, source_globs, excluded)?.files,
    };
    let selected_sources = selected_paths.into_par_iter().map(|path| {
        let identity = dunce::canonicalize(&path)?;
        Ok::<_, io::Error>(SelectedSource { path, identity })
    });
    let selected_sources = selected_sources.collect::<Result<Vec<_>, _>>()?;
    let selected_identities = selected_sources
        .iter()
        .map(|selected| (selected.path.as_os_str(), &selected.identity))
        .collect::<HashMap<_, _>>();
    let package_inputs = packages.into_par_iter().map(|package| {
        let source_identities = package.source_identities.into_par_iter().map(|path| {
            match selected_identities.get(path.as_os_str()) {
                Some(&identity) => {
                    debug_assert_eq!(&dunce::canonicalize(&path)?, identity);
                    Ok(PathBuf::clone(identity))
                }
                None => dunce::canonicalize(path),
            }
        });
        let source_identities = source_identities.collect::<Result<Vec<_>, _>>()?;
        Ok::<_, io::Error>(PackageInput { source_identities, ..package })
    });
    let package_inputs = package_inputs.collect::<Result<Vec<_>, _>>()?;
    let plan = BuildPlan::new(selected_sources, package_inputs)?;
    events.send(BuildEvent::PlanReady { package_count: plan.package_count() });

    let prim = MaterializedPrim::new()?;
    let mut compilation = CompilationState::new(prim, prim_metadata);
    let planned_source_paths =
        plan.packages().flat_map(|package| package.source_paths.iter()).cloned();
    let source_paths = planned_source_paths.collect::<BTreeSet<_>>();
    let source_units = source_paths.par_iter().map(|path| read_source_unit(path));
    let source_units = source_units.collect::<Result<Vec<_>, _>>()?;
    let mut observations = Vec::new();
    for (path, source_unit) in source_paths.iter().zip(&source_units) {
        let metadata = source_metadata(path);
        observations.extend(source_unit.observations(metadata));
    }
    compilation.observe_all(observations);
    let sources = source_paths.iter().zip(&source_units).map(|(path, source_unit)| {
        let file_id = compilation
            .source_id(source_unit.unit.source())
            .expect("invariant violated: loaded source has no lifecycle identity");
        (PathBuf::clone(path), file_id)
    });
    let sources = sources.collect::<HashMap<_, _>>();

    let execution = execute(&compilation, &plan, &sources, events);

    let duration = started.elapsed();
    events.send(BuildEvent::Finalizing { duration });
    let sources = sources.into_values().collect_vec();
    let no_inputs = sources.is_empty();
    let (diagnostics, has_errors, failure) = match execution {
        Ok(()) => match collect_diagnostics(&compilation, &sources) {
            Ok((diagnostics, has_errors)) => (diagnostics, has_errors, None),
            Err(error) => (Vec::new(), true, Some(error)),
        },
        Err(error) => (Vec::new(), true, Some(error)),
    };
    let report =
        InitialBuildReport { sources, diagnostics, has_errors, no_inputs, failure, duration };
    Ok(InitialBuild { compilation, source_paths, report })
}

pub(crate) fn build_initial_packages(
    root: &Path,
    source_globs: &[PathBuf],
    output: &Path,
    packages: &[DiscoveredPackage],
    events: &dyn BuildEventSink,
    staged: Option<&StagedOutput<'_>>,
    selected_paths: Option<Vec<PathBuf>>,
) -> Result<InitialBuild<(), SourceOwner>, CompileError> {
    let owners = packages
        .iter()
        .flat_map(|package| package.files.iter().map(move |file| (file.as_path(), package)))
        .collect::<HashMap<_, _>>();
    let inputs = packages.iter().map(|package| PackageInput {
        name: SmolStr::clone(&package.name),
        source_identities: Vec::clone(&package.files),
    });
    let excluded = [output.to_path_buf()];
    let config = InitialBuildConfig {
        root,
        source_globs,
        excluded: &excluded,
        packages: inputs.collect(),
        prim_metadata: SourceOwner::Builtin,
        source_metadata: |path: &Path| {
            let package = owners.get(path);
            let package = package.expect("invariant violated: a planned source was not discovered");
            SourceOwner::Package(SourcePackage::new(package))
        },
        events,
    };
    build_initial_with(config, selected_paths, |compilation, plan, sources, events| {
        let generated = |engine: &building::QueryEngine, javascript: Arc<javascript::Module>| {
            if let Some(staged) = staged
                && let Ok(Ok(source_map)) = engine.source_map(javascript.file_id())
            {
                staged.write(compilation, GeneratedModule { javascript, source_map });
            }
        };
        modules::execute(compilation.query_engine(), plan, sources, events, &generated)
    })
}

pub(crate) fn build(config: BuildConfig<'_>) -> Result<BTreeSet<String>, CompileError> {
    let started = Instant::now();
    let BuildConfig { root, output, source_globs, packages, color, diagnostics, teardown, events } =
        config;
    let directory = output.directory();
    let fresh =
        fs::symlink_metadata(directory).is_err_and(|error| error.kind() == io::ErrorKind::NotFound);
    let selected_paths = directory
        .to_str()
        .filter(|path| fresh && !path.chars().any(walk::glob_syntax_character))
        .map(|_| {
            packages
                .iter()
                .flat_map(|package| package.files.iter().cloned())
                .sorted_unstable()
                .dedup()
                .collect()
        });
    let staged = if fresh { output.stage() } else { None };
    let initial = build_initial_packages(
        &root,
        &source_globs,
        directory,
        &packages,
        events,
        staged.as_ref(),
        selected_paths,
    )?;
    let InitialBuildParts { compilation, source_paths: _, mut report } = initial.into_parts();
    let finished =
        Finish { started, root: &root, output: &output, staged, color, diagnostics, events };
    let built = finish_build(&compilation, &mut report, finished);
    if teardown == Teardown::Forget {
        compilation.forget();
    }
    built
}

struct Finish<'a> {
    started: Instant,
    root: &'a Path,
    output: &'a BuildOutput,
    staged: Option<StagedOutput<'a>>,
    color: bool,
    diagnostics: bool,
    events: &'a dyn BuildEventSink,
}

fn finish_build(
    compilation: &ProjectCompilation,
    report: &mut InitialBuildReport,
    finish: Finish<'_>,
) -> Result<BTreeSet<String>, CompileError> {
    let Finish { started, root, output, mut staged, color, diagnostics, events } = finish;
    if report.no_inputs {
        return Err(CompileError::NoInputs);
    }
    if let Some(error) = report.failure.take() {
        return Err(error);
    }
    let has_errors = report.has_errors;
    let compiled = if has_errors {
        None
    } else {
        let written = staged.as_mut().map(StagedOutput::take_written).unwrap_or_default();
        let count = written.len();
        let modules = collect_modules(compilation, &report.sources, written)?;
        if !staged.is_some_and(|staged| staged.publish(compilation, &modules, count)) {
            output.write(compilation, &modules)?;
        }
        Some(modules.iter().map(|module| module.javascript.name().to_owned()).collect())
    };
    let outcome = if has_errors { BuildOutcome::Diagnostics } else { BuildOutcome::Succeeded };
    events.send(BuildEvent::Finished { duration: started.elapsed(), outcome });
    if diagnostics {
        report_diagnostics(compilation, std::mem::take(&mut report.diagnostics), root, color);
    }
    compiled.ok_or(CompileError::Diagnostics { reported: diagnostics })
}

pub(crate) struct RebuildPlan {
    graph: super::schedule::TaskGraph,
    sources: Vec<FileId>,
}

impl RebuildPlan {
    pub(crate) fn new(compilation: &ProjectCompilation) -> Result<RebuildPlan, QueryError> {
        let sources = compilation.source_ids().collect_vec();
        let inputs = sources.par_iter().map_init(
            || compilation.snapshot(),
            |engine, &id| {
                let indexed = engine.indexed(id)?;
                let imports = indexed
                    .imports
                    .values()
                    .filter_map(|import| engine.module_file(import.name.as_deref()?));
                Ok::<_, QueryError>((engine.content(id)?.len() as u64, imports.collect_vec()))
            },
        );
        let inputs = inputs.collect::<Result<Vec<_>, _>>()?;
        let mut graph = super::schedule::TaskGraph::default();
        let tasks = sources.iter().zip(&inputs).map(|(&id, (cost, _))| (id, graph.add_task(*cost)));
        let tasks = tasks.collect::<HashMap<_, _>>();
        for (id, (_, imports)) in sources.iter().zip(inputs) {
            for dependency in imports.iter().filter_map(|import| tasks.get(import)) {
                graph.add_dependency(tasks[id], *dependency);
            }
        }
        Ok(RebuildPlan { graph, sources })
    }
}

pub(crate) fn rebuild(
    compilation: &ProjectCompilation,
    published: &PublishedOutput,
    diagnostics: &mut Vec<iris_diagnostics::DiagnosticCollection>,
) -> Result<Compiled, CompileError> {
    let sources = compilation.source_ids().collect_vec();
    let rebuild_file = |engine: &building::QueryEngine, id| {
        let javascript = engine.javascript(id)?;
        let module = javascript.as_ref().ok().cloned();
        let collection = iris_diagnostics::collect_file_diagnostics(engine, id, javascript)?;
        let collection = (!collection.diagnostics().is_empty()).then_some(collection);
        if collection.is_none() && module.as_ref().is_some_and(|m| published.is_unchanged(m)) {
            return Ok(None);
        }
        Ok::<_, QueryError>(Some((id, collection, module)))
    };
    let results = if let Some(plan) = &published.plan
        && plan.sources == sources
        && published.changed_javascript(compilation)?
    {
        let results = parking_lot::Mutex::new(Vec::new());
        let buffered = &results;
        let sources = sources.as_slice();
        super::schedule::execute_prioritized(&plan.graph, &|| {
            let engine = compilation.snapshot();
            move |task| {
                let id = sources[task.index()];
                if let Some(result) = rebuild_file(&engine, id)? {
                    buffered.lock().push(result);
                }
                Ok::<_, QueryError>(())
            }
        })?;
        let mut results = results.into_inner();
        results.sort_unstable_by_key(|(id, _, _)| *id);
        results
    } else {
        let results = sources
            .par_iter()
            .map_init(|| compilation.snapshot(), |engine, &id| rebuild_file(engine, id));
        results.filter_map(Result::transpose).collect::<Result<Vec<_>, _>>()?
    };
    let mut modules = Vec::with_capacity(results.len());
    for (_, collection, module) in results {
        diagnostics.extend(collection);
        modules.push(module);
    }
    let has_errors = diagnostics
        .iter()
        .flat_map(iris_diagnostics::DiagnosticCollection::diagnostics)
        .any(|diagnostic| diagnostic.severity == Severity::Error);
    if has_errors {
        return Ok(Compiled::Diagnostics);
    }
    if let Some(changed) = published.select(compilation, sources.len(), modules)? {
        #[cfg(debug_assertions)]
        published.check_selection(
            compilation,
            collect_modules(compilation, &sources, Vec::new())?,
            &changed,
        );
        return Ok(Compiled::Changed(changed));
    }
    Ok(Compiled::Succeeded(collect_modules(compilation, &sources, Vec::new())?))
}

pub(crate) fn finish_initial(
    compilation: &ProjectCompilation,
    report: &mut InitialBuildReport,
    diagnostics: &mut Vec<iris_diagnostics::DiagnosticCollection>,
) -> Result<Compiled, CompileError> {
    if report.no_inputs {
        return Ok(Compiled::NoInputs);
    }
    if let Some(error) = report.failure.take() {
        return Err(error);
    }
    *diagnostics = std::mem::take(&mut report.diagnostics);
    if report.has_errors {
        return Ok(Compiled::Diagnostics);
    }
    Ok(Compiled::Succeeded(collect_modules(compilation, &report.sources, Vec::new())?))
}

struct SourceUnitRead {
    unit: SourceUnitKey,
    source: Arc<str>,
    foreign: Vec<(ForeignSourceKind, DiskObservation)>,
}

impl SourceUnitRead {
    fn observations<Version, Metadata>(
        &self,
        metadata: Metadata,
    ) -> Vec<LifecycleEvent<Version, Metadata>> {
        let disk = DiskObservation::Found(Arc::clone(&self.source));
        let source = LifecycleEvent::Source {
            unit: SourceUnitKey::clone(&self.unit),
            event: SourceEvent::DiskObserved { disk, metadata },
        };
        let foreign = self.foreign.iter().map(|(kind, disk)| LifecycleEvent::Foreign {
            unit: SourceUnitKey::clone(&self.unit),
            kind: *kind,
            event: ForeignEvent::DiskObserved { disk: DiskObservation::clone(disk) },
        });
        iter::once(source).chain(foreign).collect()
    }
}

fn read_source_unit(path: &Path) -> Result<SourceUnitRead, CompileError> {
    let source_url =
        Url::from_file_path(path).map_err(|_| CompileError::InvalidPath(path.to_path_buf()))?;
    let foreign_path = path.with_extension("js");
    let foreign_url = Url::from_file_path(&foreign_path)
        .map_err(|_| CompileError::InvalidPath(PathBuf::clone(&foreign_path)))?;
    let unit = SourceUnitKey::new(source_url.as_str(), foreign_url.as_str());
    let source = fs::read_to_string(path)?.into();
    let foreign = ForeignSourceKind::ALL.into_iter().map(|kind| {
        let foreign_path = path.with_extension(kind.extension());
        let disk = match fs::read_to_string(&foreign_path) {
            Ok(content) => DiskObservation::Found(content.into()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => DiskObservation::NotFound,
            Err(error) => return Err(error),
        };
        Ok((kind, disk))
    });
    let foreign = foreign.collect::<Result<Vec<_>, _>>()?;
    Ok(SourceUnitRead { unit, source, foreign })
}

fn collect_diagnostics<Version, Metadata>(
    compilation: &CompilationState<Version, Metadata>,
    sources: &[FileId],
) -> Result<(Vec<iris_diagnostics::DiagnosticCollection>, bool), CompileError>
where
    Version: Clone + Ord,
    Metadata: Clone,
{
    let engine = compilation.query_engine();
    let diagnostics = sources.par_iter().map_init(
        || engine.snapshot(),
        |engine, &file_id| {
            let javascript = engine.javascript(file_id)?;
            iris_diagnostics::collect_file_diagnostics(engine, file_id, javascript)
        },
    );
    let diagnostics = diagnostics.filter(|result| {
        !result.as_ref().is_ok_and(|collection| collection.diagnostics().is_empty())
    });
    let diagnostics = diagnostics.collect::<Vec<_>>().into_iter().collect::<Result<Vec<_>, _>>()?;
    let has_errors = diagnostics
        .iter()
        .flat_map(iris_diagnostics::DiagnosticCollection::diagnostics)
        .any(|diagnostic| diagnostic.severity == Severity::Error);
    Ok((diagnostics, has_errors))
}

pub(crate) fn report_diagnostics(
    compilation: &ProjectCompilation,
    diagnostics: Vec<iris_diagnostics::DiagnosticCollection>,
    root: &Path,
    color: bool,
) {
    for collected in diagnostics {
        let source_path = compilation
            .source_path(collected.file_id)
            .expect("invariant violated: input source has no lifecycle path");
        let display_path = display_source_path(&source_path, root);
        let line_index = line_index::LineIndex::new(&collected.content);
        eprint!(
            "{}",
            iris_diagnostics::format_rich_with_path(
                collected.diagnostics(),
                &collected.content,
                &line_index,
                &display_path,
                color,
            )
        );
    }
}

fn display_source_path(source_path: &str, root: &Path) -> String {
    if let Some(file_path) = Url::parse(source_path).ok().and_then(|url| url.to_file_path().ok()) {
        file_path.strip_prefix(root).unwrap_or(&file_path).to_string_lossy().replace('\\', "/")
    } else {
        source_path.to_owned()
    }
}

fn collect_modules(
    compilation: &ProjectCompilation,
    sources: &[FileId],
    mut modules: Vec<GeneratedModule>,
) -> Result<Vec<GeneratedModule>, CompileError> {
    let mut pending = sources.to_vec();
    let mut visited = HashSet::new();
    for module in &modules {
        visited.insert(module.javascript.file_id());
        pending.extend(module.javascript.dependencies());
    }
    while !pending.is_empty() {
        let frontier = pending.drain(..).filter(|file_id| visited.insert(*file_id));
        let frontier = frontier.collect_vec();
        let generated = frontier.par_iter().map_init(
            || compilation.snapshot(),
            |engine, &file_id| generated_module(engine, file_id),
        );
        let generated = generated.collect::<Result<Vec<_>, _>>()?;
        for module in generated.into_iter().flatten() {
            pending.extend(module.javascript.dependencies().iter().copied());
            modules.push(module);
        }
    }
    Ok(modules)
}

fn generated_module(
    engine: &building::QueryEngine,
    file_id: FileId,
) -> Result<Option<GeneratedModule>, CompileError> {
    let Ok(javascript) = engine.javascript(file_id)? else {
        return Ok(None);
    };
    let source_map = engine
        .source_map(file_id)?
        .expect("invariant violated: a generated module has no source map");
    Ok(Some(GeneratedModule { javascript, source_map }))
}
