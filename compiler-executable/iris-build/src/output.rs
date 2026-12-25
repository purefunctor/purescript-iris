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
use super::record;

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
    digests: bool,
}

pub(crate) type WrittenFile = (PathBuf, Option<record::ContentDigest>);

pub(crate) struct GeneratedModule {
    pub(crate) javascript: Arc<javascript::Module>,
    pub(crate) source_map: javascript::SourceMap,
}

impl BuildOutput {
    pub(crate) fn new(directory: PathBuf, iris: String) -> BuildOutput {
        BuildOutput { directory, iris, digests: false }
    }

    pub(crate) fn recorded(directory: PathBuf, iris: String) -> BuildOutput {
        BuildOutput { directory, iris, digests: true }
    }

    pub(crate) fn directory(&self) -> &Path {
        &self.directory
    }

    pub(crate) fn write(
        &self,
        compilation: &ProjectCompilation,
        modules: &[GeneratedModule],
    ) -> Result<Vec<WrittenFile>, OutputError> {
        record::invalidate(&self.directory).map_err(|source| OutputError::Write {
            path: PathBuf::clone(&self.directory),
            source,
        })?;
        let mut written = Vec::new();
        if modules.iter().any(|module| module.javascript.requires_runtime()) {
            let runtime = self.directory.join(javascript::runtime_filename());
            let source = javascript::runtime_source().as_bytes();
            written.push(write_if_changed(runtime, source, self.digests)?);
        }
        let package = self.directory.join(PACKAGE_FILENAME);
        written.push(write_if_changed(package, PACKAGE_SOURCE.as_bytes(), self.digests)?);
        let module_writes = modules.par_iter().map(|module| self.write_module(compilation, module));
        let module_writes = module_writes.collect::<Vec<_>>();
        for module_written in module_writes {
            written.extend(module_written?);
        }
        Ok(written)
    }

    fn write_module(
        &self,
        compilation: &ProjectCompilation,
        generated: &GeneratedModule,
    ) -> Result<Vec<WrittenFile>, OutputError> {
        let GeneratedModule { javascript: module, source_map } = generated;
        let name = module.name();
        let files = module.files();
        let source = source_path(compilation, module.file_id());
        let index = self.directory.join(module.filename());
        let comment = javascript::source_mapping_url_comment();
        let index_source = format!("{}{comment}", files.index_source());
        let index_source = index_source.as_bytes();
        let mut written =
            vec![write_if_changed(PathBuf::clone(&index), index_source, self.digests)?];
        let owner = compilation
            .source_metadata(module.file_id())
            .expect("invariant violated: a generated module has no source owner");
        let source_map_path = self.directory.join(javascript::source_map_module_filename(name));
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
        written.push(write_if_changed(source_map_path, source_map.as_bytes(), self.digests)?);
        if let Some(source) = files.stylex_theme_source() {
            let path = self.directory.join(javascript::stylex_theme_module_filename(name));
            written.push(write_if_changed(path, source.as_bytes(), self.digests)?);
        }
        if let Some(kind) = files.foreign_kind() {
            let path = self.directory.join(javascript::foreign_module_filename(name, kind));
            let foreign = compilation
                .source_foreign_content(module.file_id())
                .expect("invariant violated: generated module requires missing foreign content");
            written.push(write_if_changed(path, foreign.as_bytes(), self.digests)?);
        }
        let SourceOwner::Package(package) = owner else {
            return Ok(written);
        };
        let path = index.with_file_name(METADATA_FILENAME);
        let metadata = self.module_metadata(package, module, source);
        let mut content = serde_json::to_vec_pretty(&metadata)
            .map_err(|source| OutputError::Serialize { path: PathBuf::clone(&path), source })?;
        content.push(b'\n');
        written.push(replace_if_changed(path, &content, self.digests)?);
        Ok(written)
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

fn write_if_changed(
    path: PathBuf,
    content: &[u8],
    digests: bool,
) -> Result<WrittenFile, OutputError> {
    write_changed_with(path, content, digests, |path, content| fs::write(path, content))
}

fn replace_if_changed(
    path: PathBuf,
    content: &[u8],
    digests: bool,
) -> Result<WrittenFile, OutputError> {
    write_changed_with(path, content, digests, replace)
}

fn write_changed_with(
    path: PathBuf,
    content: &[u8],
    digests: bool,
    write: impl FnOnce(&Path, &[u8]) -> io::Result<()>,
) -> Result<WrittenFile, OutputError> {
    let digest = digests.then(|| record::content_digest(content));
    let failure = |source| OutputError::Write { path: PathBuf::clone(&path), source };
    match fs::read(&path) {
        Ok(previous) if previous == content => return Ok((path, digest)),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let parent = path.parent().expect("invariant violated: an output file has no parent");
            fs::create_dir_all(parent).map_err(failure)?;
        }
        Err(error) => return Err(failure(error)),
    }
    write(&path, content).map_err(failure)?;
    Ok((path, digest))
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
