pub mod fixtures;
pub mod generated;

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::{fs, thread};

use building::QueryEngine;
use files::{FileId, Files, ForeignFiles, ForeignSourceKind};
use glob::glob;
use prim_constants::MODULE_MAP;
use tempfile::TempDir;
use url::Url;

use crate::fixtures::FixtureResult;

fn configure_materialized_prim(engine: &QueryEngine, files: &mut Files) -> TempDir {
    let directory = TempDir::new().expect("invariant violated: failed to create Prim directory");
    for (name, content) in MODULE_MAP {
        let path = directory.path().join(format!("{name}.purs"));
        fs::write(path, content).expect("invariant violated: failed to materialize Prim module");
    }
    configure_prim(engine, files, directory.path());
    directory
}

fn configure_prim(engine: &QueryEngine, files: &mut Files, directory: &Path) {
    for (name, content) in MODULE_MAP {
        let path = directory.join(format!("{name}.purs"));
        let uri = Url::from_file_path(path)
            .expect("invariant violated: failed to create Prim module file URL");
        let id = files.insert(uri.as_str(), *content);

        engine.set_content(id, *content);
        engine.insert_module_file(name, id);
    }
}

fn load_file(
    engine: &mut QueryEngine,
    files: &mut Files,
    foreign_files: &mut ForeignFiles,
    path: &Path,
    fixture_files: &HashSet<FileId>,
    replaceable: &HashSet<FileId>,
    replacements: &mut BTreeMap<String, String>,
) -> FixtureResult<FileId> {
    let url =
        Url::from_file_path(path).map_err(|()| std::io::Error::other("invalid source path"))?;
    let file = fs::read_to_string(path)?;
    let file = file.replace("\r\n", "\n");

    let uri = url.to_string();
    let id = files.insert(uri, file);
    let content = files.content(id);

    engine.set_content(id, content.clone());
    let Ok((parsed, _)) = engine.parsed(id) else {
        return Ok(id);
    };

    if let Some(name) = parsed.module_name(&content) {
        // A registry module may be replaced deliberately, while duplicate
        // fixture modules are left registered for the compiler to report.
        if let Some(previous) = engine.module_file(&name) {
            if replaceable.contains(&previous) && replacements.remove(name.as_str()).is_some() {
                engine.remove_module_file(&name, previous);
            } else if !fixture_files.contains(&previous) {
                let message = format!(
                    "duplicate module {name}: {} and {}; \
                     declare intentional registry replacements in replacements.json",
                    files.path(previous),
                    path.display(),
                );
                return Err(std::io::Error::other(message).into());
            }
        }
        engine.insert_module_file(&name, id);
    }

    for kind in ForeignSourceKind::ALL {
        let foreign_path = path.with_extension(kind.extension());
        if !foreign_path.is_file() {
            continue;
        }
        let foreign_url = Url::from_file_path(&foreign_path)
            .map_err(|()| std::io::Error::other("invalid foreign source path"))?;
        let foreign_content = fs::read_to_string(foreign_path)?;
        let foreign_content = foreign_content.replace("\r\n", "\n");
        let foreign_id = foreign_files.insert(kind, foreign_url.as_str(), foreign_content);
        engine.set_foreign_content(foreign_id, foreign_files.content(foreign_id));
        engine.set_foreign_file(id, foreign_id);
    }
    Ok(id)
}

fn load_folder(folder: &Path) -> FixtureResult<Vec<PathBuf>> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let packages = manifest.join(folder);
    let pattern = format!("{}/**/*.purs", glob::Pattern::escape(&packages.to_string_lossy()));
    Ok(glob(&pattern)?.collect::<Result<Vec<_>, _>>()?)
}

fn library_sources(folder: &Path) -> FixtureResult<Vec<PathBuf>> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let libraries_path = manifest.join(folder).join("libraries.json");
    let roots: Vec<PathBuf> = match fs::read(&libraries_path) {
        Ok(contents) => serde_json::from_slice(&contents)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let repository = manifest.join("..");
    let mut sources = Vec::new();
    for root in roots {
        let root = repository.join(&root);
        if !root.is_dir() {
            let message = format!("library root does not exist: {}", root.display());
            return Err(std::io::Error::other(message).into());
        }
        sources.extend(load_folder(&root)?);
    }
    Ok(sources)
}

pub struct LoadedFixture {
    pub engine: QueryEngine,
    pub files: Files,
    pub fixture_files: HashSet<FileId>,
    pub packages: Vec<(PathBuf, HashSet<FileId>)>,
    pub prim_directory: Option<TempDir>,
}

fn uses_registry_packages(folder: &Path) -> bool {
    folder.starts_with("fixtures/compiler/")
        || folder.starts_with("fixtures/native/")
        || folder.starts_with("fixtures/sourcemap/")
        || folder.starts_with("../library/")
}

#[derive(Default)]
struct Registry {
    engine: QueryEngine,
    files: Files,
    foreign_files: ForeignFiles,
    registry_files: HashSet<FileId>,
    packages: Vec<(PathBuf, HashSet<FileId>)>,
}

impl Registry {
    fn load() -> FixtureResult<Registry> {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let sources = tests_support::prepared_sources(
            manifest.join("packages.json"),
            manifest.join("../target/integration-packages"),
        )
        .map_err(|error| {
            std::io::Error::other(format!(
                "{error:#}; run `just integration-prepare` before running integration tests"
            ))
        })?;

        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        let mut foreign_files = ForeignFiles::default();
        configure_prim(&engine, &mut files, &manifest.join("../target/integration-prim"));

        let mut registry_files = HashSet::new();
        let mut packages = Vec::new();
        for package in sources {
            let mut files_of_package = HashSet::new();
            for path in load_folder(&package.join("src"))? {
                let id = load_file(
                    &mut engine,
                    &mut files,
                    &mut foreign_files,
                    &path,
                    &HashSet::new(),
                    &HashSet::new(),
                    &mut BTreeMap::new(),
                )?;
                registry_files.insert(id);
                files_of_package.insert(id);
            }
            packages.push((package, files_of_package));
        }
        Ok(Registry { engine, files, foreign_files, registry_files, packages })
    }

    fn fork(&self) -> Registry {
        Registry {
            engine: self.engine.fork(),
            files: self.files.clone(),
            foreign_files: self.foreign_files.clone(),
            registry_files: self.registry_files.clone(),
            packages: self.packages.clone(),
        }
    }

    fn compile(&self) {
        let ids = self.registry_files.iter().copied().collect::<Vec<_>>();
        let threads = thread::available_parallelism().map_or(1, |threads| threads.get());
        thread::scope(|scope| {
            let workers = (0..threads).map(|worker| {
                let engine = self.engine.snapshot();
                let ids = ids.iter().skip(worker).step_by(threads);
                scope.spawn(move || {
                    for &id in ids {
                        let _ = engine.javascript(id);
                        let _ = engine.unoptimized_javascript(id);
                    }
                })
            });
            for worker in workers.collect::<Vec<_>>() {
                let _ = worker.join();
            }
        });
    }
}

fn runs_one_fixture() -> bool {
    std::env::var("NEXTEST_EXECUTION_MODE").as_deref() == Ok("process-per-test")
}

fn shared_registry() -> FixtureResult<&'static Registry> {
    static REGISTRY: LazyLock<Result<Registry, String>> = LazyLock::new(|| {
        let registry = Registry::load().map_err(|error| error.to_string())?;
        if !runs_one_fixture() {
            registry.compile();
        }
        Ok(registry)
    });
    REGISTRY.as_ref().map_err(|error| std::io::Error::other(error.as_str()).into())
}

pub fn load_fixture(folder: &Path) -> FixtureResult<LoadedFixture> {
    let (registry, prim_directory) = if uses_registry_packages(folder) {
        (shared_registry()?.fork(), None)
    } else {
        let mut registry = Registry::default();
        let directory = configure_materialized_prim(&registry.engine, &mut registry.files);
        (registry, Some(directory))
    };
    let Registry { mut engine, mut files, mut foreign_files, registry_files, packages } = registry;

    let replacements_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(folder).join("replacements.json");
    let mut replacements: BTreeMap<String, String> = match fs::read(&replacements_path) {
        Ok(contents) => serde_json::from_slice(&contents)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
        Err(error) => return Err(error.into()),
    };
    if replacements.values().any(|reason| reason.trim().is_empty()) {
        return Err(std::io::Error::other("module replacements require a reason").into());
    }
    let mut library_files = HashSet::new();
    for path in library_sources(folder)? {
        let id = load_file(
            &mut engine,
            &mut files,
            &mut foreign_files,
            &path,
            &HashSet::new(),
            &HashSet::new(),
            &mut BTreeMap::new(),
        )?;
        library_files.insert(id);
    }
    let mut fixture_files = HashSet::new();
    for path in load_folder(folder)? {
        let id = load_file(
            &mut engine,
            &mut files,
            &mut foreign_files,
            &path,
            &fixture_files,
            &registry_files,
            &mut replacements,
        )?;
        fixture_files.insert(id);
    }
    if !replacements.is_empty() {
        return Err(std::io::Error::other(format!(
            "unused module replacements in {}: {:?}",
            replacements_path.display(),
            replacements.keys(),
        ))
        .into());
    }
    fixtures::check_source_errors(&engine, &files, &library_files)?;
    Ok(LoadedFixture { engine, files, fixture_files, packages, prim_directory })
}
