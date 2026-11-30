use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io, process};

use files::FileId;
use prim_constants::MODULE_MAP;
use rayon::prelude::*;
use serde::Serialize;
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
        if modules.iter().any(|module| module.javascript.requires_runtime()) {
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
