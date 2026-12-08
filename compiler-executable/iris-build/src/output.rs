use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io, process};

use files::FileId;
use prim_constants::MODULE_MAP;
use rayon::prelude::*;
use serde::Serialize;
use smol_str::SmolStr;
use thiserror::Error;
use url::Url;

use super::compile::ProjectCompilation;
use super::ownership::{SourceOwner, SourcePackage};

const METADATA_VERSION: u32 = 1;
const METADATA_FILENAME: &str = "metadata.json";
const PACKAGE_FILENAME: &str = "package.json";
const PACKAGE_SOURCE: &str = "{\"type\":\"module\"}\n";

#[derive(Debug, Error)]
pub enum OutputError {
    #[error("failed to write {}: {source}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to serialize {}: {source}", path.display())]
    Serialize {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("no unique foreign file for module {module}")]
    UnavailableForeignModule { module: String },
}

#[derive(Serialize)]
struct ModuleMetadata<'a> {
    version: u32,
    iris: &'a str,
    package: &'a str,
    editable: bool,
    source: PathBuf,
    foreign: Option<String>,
}

pub(crate) struct BuildOutput {
    directory: PathBuf,
    iris: String,
}

pub(crate) struct GeneratedModule {
    pub(crate) javascript: Arc<javascript::Module>,
    pub(crate) source_map: javascript::SourceMap,
}

#[derive(Default)]
pub(crate) struct PublishedOutput {
    modules: HashMap<SmolStr, PublishedModule>,
    builtins: Vec<FileId>,
    changed_inputs: HashSet<FileId>,
    pub(crate) plan: Option<super::compile::RebuildPlan>,
    sources: usize,
    runtime: bool,
    complete: bool,
}

pub(crate) struct PublishedModule {
    generated: GeneratedModule,
    foreign: Option<Arc<str>>,
    metadata: bool,
}

impl PublishedModule {
    fn new(compilation: &ProjectCompilation, generated: GeneratedModule) -> PublishedModule {
        let module = &generated.javascript;
        let foreign = module
            .files()
            .foreign_kind()
            .and_then(|_| compilation.source_foreign_content(module.file_id()));
        let metadata =
            matches!(compilation.source_metadata(module.file_id()), Some(SourceOwner::Package(_)));
        PublishedModule { generated, foreign, metadata }
    }

    fn matches(&self, other: &PublishedModule) -> bool {
        Arc::ptr_eq(&self.generated.javascript, &other.generated.javascript)
            && self.generated.source_map == other.generated.source_map
            && self.foreign == other.foreign
            && self.metadata == other.metadata
    }

    fn retire(&self, directory: &Path, next: Option<&PublishedModule>) -> Result<(), OutputError> {
        let module = &self.generated.javascript;
        let name = module.name();
        let next_files = next.map(|module| module.generated.javascript.files());
        if let Some(kind) = module.files().foreign_kind()
            && next_files.and_then(javascript::ModuleFiles::foreign_kind) != Some(kind)
        {
            remove_file(directory.join(javascript::foreign_module_filename(name, kind)))?;
        }
        if module.files().stylex_theme_source().is_some()
            && next_files.and_then(javascript::ModuleFiles::stylex_theme_source).is_none()
        {
            remove_file(directory.join(javascript::stylex_theme_module_filename(name)))?;
        }
        if self.metadata && !next.is_some_and(|next| next.metadata) {
            remove_file(directory.join(name).join(METADATA_FILENAME))?;
        }
        if next.is_none() {
            remove_file(directory.join(module.filename()))?;
            remove_file(directory.join(javascript::source_map_module_filename(name)))?;
            let path = directory.join(name);
            match fs::remove_dir(&path) {
                Ok(()) => {}
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
                    ) => {}
                Err(source) => return Err(OutputError::Write { path, source }),
            }
        }
        Ok(())
    }
}

fn remove_file(path: PathBuf) -> Result<(), OutputError> {
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(OutputError::Write { path, source }),
    }
}

impl PublishedOutput {
    pub(crate) fn changed_javascript(
        &self,
        compilation: &ProjectCompilation,
    ) -> Result<bool, building::QueryError> {
        if self.complete {
            for &id in &self.changed_inputs {
                if compilation.source_metadata(id).is_some()
                    && let Ok(module) = compilation.query_engine().javascript(id)?
                    && !self
                        .modules
                        .get(module.name())
                        .is_some_and(|old| Arc::ptr_eq(&old.generated.javascript, &module))
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    pub(crate) fn is_unchanged(&self, module: &Arc<javascript::Module>) -> bool {
        !self.changed_inputs.contains(&module.file_id())
            && self
                .modules
                .get(module.name())
                .is_some_and(|previous| Arc::ptr_eq(&previous.generated.javascript, module))
    }

    pub(crate) fn observe(&mut self, change: Option<&building::LifecycleChange>) {
        if let Some(change) = change {
            self.changed_inputs.extend(change.changed_sources());
        } else {
            self.complete = false;
        }
    }

    pub(crate) fn select(
        &self,
        compilation: &ProjectCompilation,
        source_count: usize,
        mut modules: Vec<Option<Arc<javascript::Module>>>,
    ) -> Result<Option<Vec<PublishedModule>>, building::QueryError> {
        if !self.complete || self.sources != source_count {
            return Ok(None);
        }
        let engine = compilation.snapshot();
        for &id in &self.builtins {
            modules.push(engine.javascript(id)?.ok());
        }
        let mut selected = Vec::new();
        for module in modules {
            let Some(module) = module else { return Ok(None) };
            let Some(published) = self.modules.get(module.name()) else { return Ok(None) };
            let previous = &published.generated.javascript;
            if Arc::ptr_eq(previous, &module) {
                if !self.changed_inputs.contains(&module.file_id()) {
                    continue;
                }
            } else if previous.file_id() != module.file_id()
                || previous.dependencies() != module.dependencies()
                || previous.requires_runtime() != module.requires_runtime()
                || previous.files().foreign_kind() != module.files().foreign_kind()
                || previous.files().stylex_theme_source().is_some()
                    != module.files().stylex_theme_source().is_some()
            {
                return Ok(None);
            }
            selected.push((module, published));
        }
        let changed = selected.into_par_iter().map_init(
            || engine.snapshot(),
            |engine, (javascript, previous)| {
                let source_map = engine
                    .source_map(javascript.file_id())?
                    .expect("invariant violated: a generated module has no source map");
                let module =
                    PublishedModule::new(compilation, GeneratedModule { javascript, source_map });
                Ok::<_, building::QueryError>((!previous.matches(&module)).then_some(module))
            },
        );
        let changed = changed.filter_map(Result::transpose).collect::<Result<Vec<_>, _>>()?;
        Ok(Some(changed))
    }

    pub(crate) fn update(
        &mut self,
        output: &BuildOutput,
        compilation: &ProjectCompilation,
        modules: Vec<PublishedModule>,
    ) -> Result<(), OutputError> {
        self.complete = false;
        modules.par_iter().try_for_each(|module| {
            output.write_module(compilation, &module.generated, false, output.directory())
        })?;
        for module in modules {
            self.modules.insert(SmolStr::new(module.generated.javascript.name()), module);
        }
        self.changed_inputs.clear();
        self.complete = true;
        Ok(())
    }

    pub(crate) fn publish(
        &mut self,
        output: &BuildOutput,
        compilation: &ProjectCompilation,
        modules: Vec<GeneratedModule>,
    ) -> Result<(), OutputError> {
        let runtime = modules.iter().any(|module| module.javascript.requires_runtime());
        let next = modules.into_iter().map(|generated| {
            let name = SmolStr::new(generated.javascript.name());
            (name, PublishedModule::new(compilation, generated))
        });
        let next = next.collect::<HashMap<_, _>>();
        let complete = std::mem::take(&mut self.complete);
        let directory = output.directory();
        if self.runtime && !runtime {
            remove_file(directory.join(javascript::runtime_filename()))?;
        }
        for (name, previous) in &self.modules {
            let current = next.get(name);
            if !current.is_some_and(|current| {
                Arc::ptr_eq(&previous.generated.javascript, &current.generated.javascript)
            }) {
                previous.retire(directory, current)?;
            }
        }
        let previous = std::mem::replace(&mut self.modules, next);
        let write_root = !complete || self.runtime != runtime;
        self.runtime = runtime;
        let fresh = !complete && fs::create_dir(directory).is_ok();
        if write_root {
            output.write_root_files(directory, runtime, fresh)?;
        }
        let changed = self.modules.iter().filter(|(name, module)| {
            !complete || !previous.get(*name).is_some_and(|old| old.matches(module))
        });
        let changed = changed.map(|(_, module)| &module.generated).collect::<Vec<_>>();
        changed
            .par_iter()
            .try_for_each(|module| output.write_module(compilation, module, fresh, directory))?;
        self.builtins = self
            .modules
            .values()
            .filter(|m| !m.metadata)
            .map(|m| m.generated.javascript.file_id())
            .collect();
        self.sources = compilation.source_ids().count();
        if rayon::current_num_threads() > 1 {
            self.plan = super::compile::RebuildPlan::new(compilation).ok();
        }
        self.changed_inputs.clear();
        self.complete = true;
        Ok(())
    }

    #[cfg(debug_assertions)]
    pub(crate) fn check_selection(
        &self,
        compilation: &ProjectCompilation,
        modules: Vec<GeneratedModule>,
        changed: &[PublishedModule],
    ) {
        debug_assert_eq!(modules.len(), self.modules.len());
        let mut selected = changed
            .iter()
            .map(|module| (module.generated.javascript.name(), module))
            .collect::<HashMap<_, _>>();
        for generated in modules {
            let name = generated.javascript.name();
            let previous = &self.modules[name];
            let selected = selected.remove(name);
            let actual = PublishedModule::new(compilation, generated);
            debug_assert_eq!(selected.is_some(), !previous.matches(&actual));
            debug_assert!(selected.unwrap_or(previous).matches(&actual));
        }
        debug_assert!(selected.is_empty());
    }
}

pub(crate) struct StagedOutput<'a> {
    output: &'a BuildOutput,
    _temporary: tempfile::TempDir,
    directory: PathBuf,
    written: parking_lot::Mutex<Vec<GeneratedModule>>,
}

impl StagedOutput<'_> {
    pub(crate) fn write(&self, compilation: &ProjectCompilation, module: GeneratedModule) {
        if self.output.write_module(compilation, &module, true, &self.directory).is_ok() {
            self.written.lock().push(module);
        }
    }

    pub(crate) fn take_written(&mut self) -> Vec<GeneratedModule> {
        std::mem::take(self.written.get_mut())
    }

    pub(crate) fn publish(
        self,
        compilation: &ProjectCompilation,
        modules: &[GeneratedModule],
        staged: usize,
    ) -> bool {
        let missing = modules[staged..].par_iter();
        self.output.write_root(&self.directory, modules, true).is_ok()
            && missing
                .map(|module| self.output.write_module(compilation, module, true, &self.directory))
                .all(|result| result.is_ok())
            && !self.output.directory.exists()
            && fs::rename(&self.directory, &self.output.directory).is_ok()
    }
}

impl BuildOutput {
    pub(crate) fn new(directory: PathBuf, iris: String) -> BuildOutput {
        BuildOutput { directory, iris }
    }

    pub(crate) fn directory(&self) -> &Path {
        &self.directory
    }

    pub(crate) fn stage(&self) -> Option<StagedOutput<'_>> {
        if rayon::current_num_threads() == 1 {
            return None;
        }
        let mut builder = tempfile::Builder::new();
        builder.prefix(".iris-output-");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o700));
        }
        let temporary = builder.tempdir_in(self.directory.parent()?).ok()?;
        let directory = temporary.path().join("output");
        fs::create_dir(&directory).ok()?;
        Some(StagedOutput {
            output: self,
            _temporary: temporary,
            directory,
            written: Default::default(),
        })
    }

    pub(crate) fn write(
        &self,
        compilation: &ProjectCompilation,
        modules: &[GeneratedModule],
    ) -> Result<(), OutputError> {
        let fresh = fs::create_dir(&self.directory).is_ok();
        self.write_root(&self.directory, modules, fresh)?;
        let write_module = |module: &GeneratedModule| {
            self.write_module(compilation, module, fresh, &self.directory)
        };
        let module_writes = modules.par_iter().map(write_module).collect::<Vec<_>>();
        module_writes.into_iter().collect()
    }

    fn write_root(
        &self,
        directory: &Path,
        modules: &[GeneratedModule],
        fresh: bool,
    ) -> Result<(), OutputError> {
        self.write_root_files(
            directory,
            modules.iter().any(|module| module.javascript.requires_runtime()),
            fresh,
        )
    }

    fn write_root_files(
        &self,
        directory: &Path,
        runtime: bool,
        fresh: bool,
    ) -> Result<(), OutputError> {
        if runtime {
            let runtime = directory.join(javascript::runtime_filename());
            write_if_changed(&runtime, javascript::runtime_source().as_bytes(), fresh)?;
        }
        let package = directory.join(PACKAGE_FILENAME);
        write_if_changed(&package, PACKAGE_SOURCE.as_bytes(), fresh)
    }

    fn write_module(
        &self,
        compilation: &ProjectCompilation,
        generated: &GeneratedModule,
        fresh: bool,
        directory: &Path,
    ) -> Result<(), OutputError> {
        let GeneratedModule { javascript: module, source_map } = generated;
        let name = module.name();
        let files = module.files();
        let source = source_path(compilation, module.file_id());
        let index = directory.join(module.filename());
        if fresh {
            let parent = index.parent().expect("invariant violated: an output file has no parent");
            fs::create_dir_all(parent)
                .map_err(|source| OutputError::Write { path: index.clone(), source })?;
        }
        let comment = javascript::source_mapping_url_comment();
        let index_source = format!("{}{comment}", files.index_source());
        write_if_changed(&index, index_source.as_bytes(), fresh)?;
        let owner = compilation
            .source_metadata(module.file_id())
            .expect("invariant violated: a generated module has no source owner");
        let source_map_filename = javascript::source_map_module_filename(name);
        let source_map_path = self.directory.join(&source_map_filename);
        let source_map = match owner {
            SourceOwner::Builtin => {
                let builtin = MODULE_MAP.iter().find(|(builtin, _)| *builtin == name);
                let (_, content) = builtin.expect("invariant violated: a builtin has no source");
                source_map.to_json(&format!("{name}.purs"), Some(content))
            }
            SourceOwner::Package(_) => {
                source_map.to_json(&source_map_source_url(&source_map_path, &source), None)
            }
        };
        write_if_changed(&directory.join(source_map_filename), source_map.as_bytes(), fresh)?;
        if let Some(source) = files.stylex_theme_source() {
            let path = directory.join(javascript::stylex_theme_module_filename(name));
            write_if_changed(&path, source.as_bytes(), fresh)?;
        }
        if let Some(kind) = files.foreign_kind() {
            let path = directory.join(javascript::foreign_module_filename(name, kind));
            let foreign =
                compilation.source_foreign_content(module.file_id()).ok_or_else(|| {
                    OutputError::UnavailableForeignModule { module: name.to_string() }
                })?;
            write_if_changed(&path, foreign.as_bytes(), fresh)?;
        }
        let SourceOwner::Package(package) = owner else {
            return Ok(());
        };
        let path = index.with_file_name(METADATA_FILENAME);
        let metadata = self.module_metadata(package, module, source);
        let mut content = serde_json::to_vec_pretty(&metadata)
            .map_err(|source| OutputError::Serialize { path: PathBuf::clone(&path), source })?;
        content.push(b'\n');
        if directory == self.directory {
            write_changed_with(&path, &content, fresh, replace)
        } else {
            write_if_changed(&path, &content, true)
        }
    }

    fn module_metadata<'a>(
        &'a self,
        package: &'a SourcePackage,
        module: &javascript::Module,
        source: PathBuf,
    ) -> ModuleMetadata<'a> {
        ModuleMetadata {
            version: METADATA_VERSION,
            iris: &self.iris,
            package: &package.name,
            editable: package.editable,
            source,
            foreign: module.files().foreign_kind().map(javascript::foreign_filename),
        }
    }
}

fn source_path(compilation: &ProjectCompilation, file_id: FileId) -> PathBuf {
    let source = compilation.source_path(file_id).and_then(|locator| {
        let url = Url::parse(&locator).ok()?;
        url.to_file_path().ok()
    });
    source.expect("invariant violated: a generated module has no source path")
}

fn source_map_source_url(source_map: &Path, source: &Path) -> String {
    let source_url = Url::from_file_path(source)
        .expect("invariant violated: a generated module source path is not absolute");
    let same_volume = source_map.components().next() == source.components().next();
    let relative = Url::from_file_path(source_map)
        .ok()
        .filter(|_| same_volume)
        .and_then(|source_map_url| source_map_url.make_relative(&source_url));
    relative.unwrap_or_else(|| source_url.to_string())
}

fn write_if_changed(path: &Path, content: &[u8], fresh: bool) -> Result<(), OutputError> {
    write_changed_with(path, content, fresh, |path, content| fs::write(path, content))
}

fn write_changed_with(
    path: &Path,
    content: &[u8],
    fresh: bool,
    write: impl FnOnce(&Path, &[u8]) -> io::Result<()>,
) -> Result<(), OutputError> {
    let failure = |source| OutputError::Write { path: path.to_path_buf(), source };
    if fresh {
        return write(path, content).map_err(failure);
    }
    match fs::read(path) {
        Ok(previous) if previous == content => return Ok(()),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let parent = path.parent().expect("invariant violated: an output file has no parent");
            fs::create_dir_all(parent).map_err(failure)?;
        }
        Err(error) => return Err(failure(error)),
    }
    write(path, content).map_err(failure)
}

fn replace(path: &Path, content: &[u8]) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", process::id()));
    let temporary = PathBuf::from(temporary);
    let replaced = fs::write(&temporary, content).and_then(|()| fs::rename(&temporary, path));
    if replaced.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    replaced
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn source_map_sources_on_another_volume_are_absolute() {
        let source_map = Path::new(r"C:\project\output\Main\index.js.map");
        let source = Path::new(r"D:\project\src\Main.purs");
        let source_url = source_map_source_url(source_map, source);
        assert_eq!(source_url, "file:///D:/project/src/Main.purs");
    }
}
