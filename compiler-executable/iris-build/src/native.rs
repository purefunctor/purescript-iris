use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{env, fs, io};

use building::QueryError;
use files::FileId;
use functional::ModuleError;
use functional::tree::Module;
use native::{ForeignConfiguration, ForeignSource, Platform, Provider, Toolchain};
use serde::Serialize;
use thiserror::Error;

use super::compile::ProjectCompilation;
use super::ownership::SourceOwner;
use super::packages::DiscoveredPackage;

#[derive(Debug, Error)]
pub enum NativeBuildError {
    #[error("the native backend supports only Linux and macOS")]
    UnsupportedPlatform,
    #[error("module {module} is not part of the build")]
    MissingModule { module: String },
    #[error("could not read {path}: {error}", path = path.display())]
    Manifest { path: PathBuf, error: io::Error },
    #[error("failed to write {path}: {error}", path = path.display())]
    WritePlan { path: PathBuf, error: io::Error },
    #[error(transparent)]
    Configuration(#[from] native::ConfigurationError),
    #[error("the native backend cannot compile {module}: {reason}")]
    Conversion { module: String, reason: String },
    #[error(transparent)]
    Native(#[from] native::NativeError),
    #[error(transparent)]
    Toolchain(#[from] native::ToolchainError),
    #[error(transparent)]
    Query(#[from] QueryError),
}

pub(crate) fn native_executable(output: &Path, entry: &str) -> PathBuf {
    output.join("native").join(format!("{entry}{}", env::consts::EXE_SUFFIX))
}

pub(crate) fn build_native(
    compilation: &ProjectCompilation,
    root: &Path,
    packages: &[DiscoveredPackage],
    output: &Path,
    entry: &str,
    emit_only: bool,
) -> Result<PathBuf, NativeBuildError> {
    let Some(platform) = Platform::host() else {
        return Err(NativeBuildError::UnsupportedPlatform);
    };

    let engine = compilation.snapshot();
    let Some(entry_file) = engine.module_file(entry) else {
        return Err(NativeBuildError::MissingModule { module: entry.to_string() });
    };

    let modules = functional_modules(compilation, entry_file)?;
    let configuration = foreign_configuration(compilation, root, packages, platform)?;
    let program = native::lower(&modules, entry_file, &configuration)?;
    let llvm = native::emit(&program);

    let directory = output.join("native").join(format!("{entry}.build"));
    let units = native::foreign_units(&program, &modules, &configuration);
    if emit_only {
        Toolchain::emit_sources(&llvm, &units, &directory)?;
        let mut foreign = Vec::new();
        for unit in &units {
            let provider = &configuration.entry(unit.module).unwrap().provider;
            let package = match provider {
                Provider::Bundled => None,
                Provider::Package { name, .. } => Some(name.as_str()),
            };
            let mut sources = Vec::new();
            for source in &unit.build.sources {
                match source {
                    ForeignSource::Bundled { name, .. } => {
                        sources.push(Path::new("foreign").join(name))
                    }
                    ForeignSource::File(path) if path.is_file() => sources.push(path.clone()),
                    ForeignSource::File(path) => {
                        return Err(native::ToolchainError::MissingSource {
                            module: unit.module.to_owned(),
                            path: path.clone(),
                        }
                        .into());
                    }
                }
            }
            foreign.push(ForeignPlan {
                package,
                header: native::foreign_header_name(unit.module),
                sources,
                compile: &unit.build.compile,
                pkg_config: &unit.build.pkg_config,
                link: &unit.build.link,
            });
        }
        let path = directory.join("build.json");
        let plan = NativePlan { entry, platform: env::consts::OS, foreign };
        let write = || -> io::Result<()> {
            let bytes = serde_json::to_vec_pretty(&plan)?;
            fs::write(&path, bytes)
        };
        write().map_err(|error| NativeBuildError::WritePlan { path: path.clone(), error })?;
        return Ok(path);
    }

    let executable = native_executable(output, entry);
    let compiler = env::var_os("IRIS_CLANG").unwrap_or_else(|| "clang".into());
    let toolchain = Toolchain { compiler, platform };
    toolchain.build_executable(&llvm, &units, &directory, &executable)?;
    Ok(executable)
}

#[derive(Serialize)]
struct NativePlan<'a> {
    entry: &'a str,
    platform: &'a str,
    foreign: Vec<ForeignPlan<'a>>,
}

#[derive(Serialize)]
struct ForeignPlan<'a> {
    package: Option<&'a str>,
    header: String,
    sources: Vec<PathBuf>,
    compile: &'a [String],
    pkg_config: &'a [String],
    link: &'a [String],
}

fn functional_modules(
    compilation: &ProjectCompilation,
    entry: FileId,
) -> Result<Vec<Arc<Module>>, NativeBuildError> {
    let engine = compilation.snapshot();
    let mut pending = vec![entry];
    let mut visited = HashSet::new();
    let mut modules = Vec::new();
    while let Some(file_id) = pending.pop() {
        if !visited.insert(file_id) {
            continue;
        }

        let module = match engine.functional(file_id)? {
            Ok(module) => module,
            Err(error) => {
                let module = module_name(compilation, file_id)?;
                let reason = match error {
                    ModuleError::SourceErrors { .. } => "it has errors".to_string(),
                    ModuleError::Unsupported { state, .. } => state.to_string(),
                };
                return Err(NativeBuildError::Conversion { module, reason });
            }
        };
        pending.extend(module.dependencies.iter().rev().map(|dependency| dependency.file_id));
        modules.push(module);
    }
    Ok(modules)
}

fn module_name(compilation: &ProjectCompilation, file_id: FileId) -> Result<String, QueryError> {
    let engine = compilation.snapshot();
    let content = engine.content(file_id)?;
    let (parsed, _) = engine.parsed(file_id)?;
    let name = parsed.module_name(&content).map(|name| name.to_string());
    Ok(name.unwrap_or_else(|| "an unnamed module".to_string()))
}

fn foreign_configuration(
    compilation: &ProjectCompilation,
    root: &Path,
    packages: &[DiscoveredPackage],
    platform: Platform,
) -> Result<ForeignConfiguration, NativeBuildError> {
    let engine = compilation.snapshot();
    let mut configuration = ForeignConfiguration::bundled(platform);
    for package in packages {
        let Some(package_root) = package.roots.first() else {
            continue;
        };

        let package_root = root.join(package_root);
        let path = package_root.join("iris.toml");
        let manifest = match fs::read_to_string(&path) {
            Ok(manifest) => manifest,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(NativeBuildError::Manifest { path, error }),
        };

        let defines = |module: &str| {
            let owner =
                engine.module_file(module).and_then(|file| compilation.source_metadata(file));
            matches!(owner, Some(SourceOwner::Package(owner)) if owner.name == package.name)
        };
        configuration.add_package(&package.name, &package_root, &manifest, defines)?;
    }
    Ok(configuration)
}
