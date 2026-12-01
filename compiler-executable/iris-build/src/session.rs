use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io};

use building::{
    DiskObservation, LifecycleChange, QueryEngine, QueryError, ReloadFailure, SourceUnitKey,
};
use files::{FileId, ForeignSourceKind};
use itertools::Itertools;
use prim_constants::MODULE_MAP;
use thiserror::Error;
use url::Url;

use super::compile::{self, CompileError, Compiled, InitialBuildReport, ProjectCompilation};
use super::output::{BuildOutput, OutputError, PublishedOutput};
use super::ownership::{SourceOwner, SourceOwnership, SourcePackage};
use super::packages::PackagesError;
use super::project::InitializedProject;
use super::walk;

pub struct BuildSessionConfig {
    pub color: bool,
    pub diagnostics: bool,
    pub version: String,
}

#[derive(Debug, Eq, PartialEq)]
pub struct InputChange {
    pub source_path: PathBuf,
    pub module_name: Option<String>,
}

#[derive(Debug, Default, Eq, PartialEq)]
pub struct InputChanges {
    pub inputs: Vec<InputChange>,
    pub warnings: Vec<String>,
}

impl InputChanges {
    pub fn is_empty(&self) -> bool {
        self.inputs.is_empty()
    }
}

/// A read-only view of a [`BuildSession`]'s query engine.
///
/// The engine is a snapshot: a change to the session's inputs waits until it is dropped.
pub struct SessionSnapshot {
    pub engine: QueryEngine,
    /// Every source file the engine knows, including the built-in Prim modules.
    pub files: Arc<BTreeMap<FileId, SourceFile>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFile {
    pub path: PathBuf,
    pub kind: SourceKind,
    pub editable: bool,
}

/// Where a source file comes from, as the language server's `SourceMetadata` distinguishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    /// A built-in Prim module, materialized in a temporary directory so that it can be read.
    Builtin,
    /// A source file of the project or of one of its dependencies.
    Project,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RebuildOutcome {
    Succeeded,
    Diagnostics,
    NoInputs,
}

pub struct RebuildDraft {
    compiled: Result<Compiled, CompileError>,
    diagnostics: Vec<iris_diagnostics::DiagnosticCollection>,
}

#[derive(Debug, Error)]
enum SessionFailure {
    #[error(transparent)]
    Compile(#[from] CompileError),
    #[error("failed to convert path to a file URL: {0}")]
    InvalidPath(PathBuf),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Output(#[from] OutputError),
    #[error(transparent)]
    Packages(#[from] PackagesError),
    #[error(transparent)]
    Query(#[from] QueryError),
    #[error("invalid package source glob: {0}")]
    SourceGlob(#[from] globset::Error),
    #[error(transparent)]
    Walk(#[from] walk::Error),
}

#[derive(Debug, Error)]
#[error(transparent)]
pub struct SessionError(SessionFailure);

pub struct BuildSession {
    root: PathBuf,
    output: BuildOutput,
    published: PublishedOutput,
    inputs: Vec<PathBuf>,
    source_roots: Vec<PathBuf>,
    ownership: SourceOwnership,
    source_paths: BTreeSet<PathBuf>,
    compilation: ProjectCompilation,
    files: Arc<BTreeMap<FileId, SourceFile>>,
    initial_report: Option<InitialBuildReport>,
    initial_inputs: Vec<InputChange>,
    color: bool,
    diagnostics: bool,
}

impl BuildSession {
    pub fn new(
        project: InitializedProject,
        config: BuildSessionConfig,
    ) -> Result<BuildSession, SessionError> {
        BuildSession::create(project, config).map_err(SessionError)
    }

    fn create(
        initialized: InitializedProject,
        config: BuildSessionConfig,
    ) -> Result<BuildSession, SessionFailure> {
        let project = initialized.project;
        let ownership = SourceOwnership::new(&project.root, &project.packages)?;
        let walked = walk::walk_filtered(&project.root, &project.source_globs, [&project.output])?;
        let source_roots = walked.roots.into_iter().collect_vec();
        let initial = initialized.build.into_parts();
        let initial_inputs = initial.source_paths.iter().map(|path| {
            let source_path = PathBuf::clone(path);
            let unit = source_unit(path)?;
            let module_name = initial.compilation.module_name(unit.source())?;
            Ok::<_, SessionFailure>(InputChange { source_path, module_name })
        });
        let initial_inputs = initial_inputs.process_results(|inputs| inputs.collect_vec())?;
        let files = Arc::new(source_files(&initial.compilation)?);
        Ok(BuildSession {
            root: project.root,
            output: BuildOutput::new(project.output, config.version),
            published: PublishedOutput::default(),
            inputs: project.source_globs,
            source_roots,
            ownership,
            source_paths: initial.source_paths,
            compilation: initial.compilation,
            files,
            initial_report: Some(initial.report),
            initial_inputs,
            color: config.color,
            diagnostics: config.diagnostics,
        })
    }

    pub fn source_roots(&self) -> &[PathBuf] {
        &self.source_roots
    }

    pub fn root_directory(&self) -> &Path {
        &self.root
    }

    pub fn take_initial_inputs(&mut self) -> Vec<InputChange> {
        std::mem::take(&mut self.initial_inputs)
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        debug_assert_eq!(Some(self.files.as_ref()), source_files(&self.compilation).as_ref().ok());
        SessionSnapshot { engine: self.compilation.snapshot(), files: Arc::clone(&self.files) }
    }

    pub fn synchronize_paths(&mut self, paths: &[PathBuf]) -> Result<InputChanges, SessionError> {
        let change = self.synchronize(paths);
        self.finish_change(change).map_err(SessionError)
    }

    pub fn rescan(&mut self) -> Result<InputChanges, SessionError> {
        let change = self.rescan_inputs();
        self.finish_change(change).map_err(SessionError)
    }

    fn finish_change(
        &mut self,
        change: Result<SessionChange, SessionFailure>,
    ) -> Result<InputChanges, SessionFailure> {
        self.published.observe(change.as_ref().ok().map(|change| &change.lifecycle));
        let change = change?;
        if !change.inputs.is_empty() {
            self.initial_report = None;
        }
        Ok(change.into_public())
    }

    pub fn rebuild(&mut self) -> Result<RebuildOutcome, SessionError> {
        let draft = self.prepare_rebuild();
        self.commit_rebuild(draft)
    }

    fn synchronize(&mut self, paths: &[PathBuf]) -> Result<SessionChange, SessionFailure> {
        let mut source_paths = BTreeMap::new();
        let mut foreign_paths = BTreeSet::new();
        for path in paths {
            if path.starts_with(self.output.directory()) {
                continue;
            }
            match path.extension().and_then(|extension| extension.to_str()) {
                Some("purs") if self.source_paths.contains(path) || path.exists() => {
                    if let Some(package) = self.source_package(path)? {
                        source_paths.insert(PathBuf::clone(path), package);
                    }
                }
                Some("js" | "jsx") => {
                    let source_path = path.with_extension("purs");
                    if self.source_paths.contains(&source_path) {
                        foreign_paths.insert(source_path);
                    }
                }
                _ => {}
            }
        }

        let mut change = SessionChange::default();
        for (path, package) in source_paths {
            change.combine(observe_source_unit(
                &mut self.compilation,
                &mut self.files,
                &path,
                package,
            )?);
            if path.exists() {
                self.source_paths.insert(path);
            } else {
                self.source_paths.remove(&path);
            }
        }
        for source_path in foreign_paths {
            change.combine(observe_foreign(&mut self.compilation, &source_path)?);
        }
        Ok(change)
    }

    fn rescan_inputs(&mut self) -> Result<SessionChange, SessionFailure> {
        let walked = walk::walk_filtered(&self.root, &self.inputs, [self.output.directory()])?;
        let current_paths = walked.files.into_iter().collect::<BTreeSet<_>>();
        let mut affected_sources = Vec::new();
        for path in self.source_paths.union(&current_paths) {
            if let Some(package) = self.source_package(path)? {
                affected_sources.push((PathBuf::clone(path), package));
            }
        }

        let mut change = SessionChange::default();
        for (path, package) in affected_sources {
            change.combine(observe_source_unit(
                &mut self.compilation,
                &mut self.files,
                &path,
                package,
            )?);
        }
        self.source_paths = current_paths;
        Ok(change)
    }

    fn source_package(&self, path: &Path) -> Result<Option<SourcePackage>, SessionFailure> {
        let unit = source_unit(path)?;
        let file_id = self.compilation.source_id(unit.source());
        let recorded = file_id.and_then(|file_id| self.compilation.source_metadata(file_id));
        match recorded {
            Some(SourceOwner::Package(package)) => Ok(Some(SourcePackage::clone(package))),
            Some(SourceOwner::Builtin) => Ok(None),
            None => Ok(self.ownership.owner(path)?.cloned()),
        }
    }

    pub fn prepare_rebuild(&mut self) -> RebuildDraft {
        let mut diagnostics = Vec::new();
        let compiled = if let Some(mut report) = self.initial_report.take() {
            compile::finish_initial(&self.compilation, &mut report, &mut diagnostics)
        } else if self.compilation.source_ids().next().is_none() {
            Ok(Compiled::NoInputs)
        } else {
            compile::rebuild(&self.compilation, &self.published, &mut diagnostics)
        };
        RebuildDraft { compiled, diagnostics }
    }

    pub fn commit_rebuild(&mut self, draft: RebuildDraft) -> Result<RebuildOutcome, SessionError> {
        if self.diagnostics {
            compile::report_diagnostics(
                &self.compilation,
                draft.diagnostics,
                &self.root,
                self.color,
            );
        }
        self.publish_rebuild(draft.compiled).map_err(SessionError)
    }

    fn publish_rebuild(
        &mut self,
        compiled: Result<Compiled, CompileError>,
    ) -> Result<RebuildOutcome, SessionFailure> {
        let compiled = compiled?;
        match compiled {
            Compiled::Changed(modules) => {
                self.published.update(&self.output, &self.compilation, modules)?;
                Ok(RebuildOutcome::Succeeded)
            }
            Compiled::Succeeded(modules) => {
                self.published.publish(&self.output, &self.compilation, modules)?;
                Ok(RebuildOutcome::Succeeded)
            }
            Compiled::Diagnostics => Ok(RebuildOutcome::Diagnostics),
            Compiled::NoInputs => Ok(RebuildOutcome::NoInputs),
        }
    }
}

#[derive(Default)]
struct SessionChange {
    lifecycle: LifecycleChange,
    inputs: Vec<InputChange>,
}

impl SessionChange {
    fn combine(&mut self, other: SessionChange) {
        self.lifecycle.combine(other.lifecycle);
        self.inputs.extend(other.inputs);
    }

    fn into_public(self) -> InputChanges {
        let warnings = self.lifecycle.warnings().iter().map(|warning| warning.to_string());
        let warnings = warnings.collect_vec();
        InputChanges { inputs: self.inputs, warnings }
    }
}

fn observe_source_unit(
    compilation: &mut ProjectCompilation,
    files: &mut Arc<BTreeMap<FileId, SourceFile>>,
    source_path: &Path,
    package: SourcePackage,
) -> Result<SessionChange, SessionFailure> {
    let unit = source_unit(source_path)?;
    let previous_source = compilation.source_content(unit.source())?;
    let previous_foreign =
        ForeignSourceKind::ALL.map(|kind| compilation.foreign_content(unit.foreign_for(kind)));
    let previous_name = compilation.module_name(unit.source())?;

    let source = observe_disk(source_path);
    let mut lifecycle = compilation.observe_source(
        SourceUnitKey::clone(&unit),
        source,
        SourceOwner::Package(package),
    );
    if previous_source.is_none() {
        for file_id in lifecycle.changed_sources() {
            let file = source_file(compilation, file_id, SourceKind::Project)?;
            Arc::make_mut(files).insert(file_id, file);
        }
    }
    for removed in lifecycle.removed_sources() {
        Arc::make_mut(files).remove(&removed.file_id);
    }
    for kind in ForeignSourceKind::ALL {
        let foreign = observe_disk(&source_path.with_extension(kind.extension()));
        lifecycle.combine(compilation.observe_foreign(SourceUnitKey::clone(&unit), kind, foreign));
    }

    let current_source = compilation.source_content(unit.source())?;
    let current_foreign =
        ForeignSourceKind::ALL.map(|kind| compilation.foreign_content(unit.foreign_for(kind)));
    let mut inputs = Vec::new();
    if previous_source != current_source || previous_foreign != current_foreign {
        let module_name = compilation.module_name(unit.source())?.or(previous_name);
        inputs.push(InputChange { source_path: source_path.to_path_buf(), module_name });
    }
    Ok(SessionChange { lifecycle, inputs })
}

fn observe_foreign(
    compilation: &mut ProjectCompilation,
    source_path: &Path,
) -> Result<SessionChange, SessionFailure> {
    let unit = source_unit(source_path)?;
    let previous_foreign =
        ForeignSourceKind::ALL.map(|kind| compilation.foreign_content(unit.foreign_for(kind)));
    let mut lifecycle = LifecycleChange::default();
    for kind in ForeignSourceKind::ALL {
        let foreign = observe_disk(&source_path.with_extension(kind.extension()));
        lifecycle.combine(compilation.observe_foreign(SourceUnitKey::clone(&unit), kind, foreign));
    }
    let current_foreign =
        ForeignSourceKind::ALL.map(|kind| compilation.foreign_content(unit.foreign_for(kind)));
    let mut inputs = Vec::new();
    if previous_foreign != current_foreign {
        let module_name = compilation.module_name(unit.source())?;
        inputs.push(InputChange { source_path: source_path.to_path_buf(), module_name });
    }
    Ok(SessionChange { lifecycle, inputs })
}

fn source_unit(source_path: &Path) -> Result<SourceUnitKey, SessionFailure> {
    let source_url = Url::from_file_path(source_path)
        .map_err(|_| SessionFailure::InvalidPath(source_path.to_path_buf()))?;
    let foreign_path = source_path.with_extension("js");
    let foreign_url = Url::from_file_path(&foreign_path)
        .map_err(|_| SessionFailure::InvalidPath(PathBuf::clone(&foreign_path)))?;
    Ok(SourceUnitKey::new(source_url.as_str(), foreign_url.as_str()))
}

fn source_files(
    compilation: &ProjectCompilation,
) -> Result<BTreeMap<FileId, SourceFile>, SessionFailure> {
    let engine = compilation.query_engine();
    let builtin = MODULE_MAP.iter().filter_map(|(name, _)| engine.module_file(name));
    let builtin = builtin.map(|file_id| (file_id, SourceKind::Builtin));
    let project = compilation.source_ids().map(|file_id| (file_id, SourceKind::Project));
    let files = project
        .chain(builtin)
        .map(|(file_id, kind)| Ok((file_id, source_file(compilation, file_id, kind)?)));
    files.collect()
}

fn source_file(
    compilation: &ProjectCompilation,
    file_id: FileId,
    kind: SourceKind,
) -> Result<SourceFile, SessionFailure> {
    let locator = compilation
        .source_path(file_id)
        .expect("invariant violated: a source file has no lifecycle path");
    let path = Url::parse(&locator)
        .ok()
        .and_then(|url| url.to_file_path().ok())
        .ok_or_else(|| SessionFailure::InvalidPath(PathBuf::from(&*locator)))?;
    let editable = match compilation.source_metadata(file_id) {
        Some(SourceOwner::Package(package)) => package.editable,
        Some(SourceOwner::Builtin) | None => false,
    };
    Ok(SourceFile { path, kind, editable })
}

fn observe_disk(path: &Path) -> DiskObservation {
    match fs::read_to_string(path) {
        Ok(content) => DiskObservation::Found(content.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => DiskObservation::NotFound,
        Err(error) => DiskObservation::Failed(ReloadFailure::new(error.kind(), error.to_string())),
    }
}
