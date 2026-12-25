//! Spago workspace discovery for project builds.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;
use itertools::Itertools;
use thiserror::Error;
use walkdir::WalkDir;

use iris_spago::MANIFEST_FILE;

#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("no Spago workspace found from {0}")]
    MissingWorkspace(PathBuf),
    #[error("workspace package '{requested}' was not found; available packages: {available}")]
    UnknownPackage { requested: String, available: String },
    #[error("workspace contains no packages")]
    NoPackages,
    #[error("workspace package selection is ambiguous; use --package <NAME>")]
    AmbiguousPackage,
    #[error("duplicate workspace package name '{name}' in {first} and {second}")]
    DuplicatePackage { name: String, first: PathBuf, second: PathBuf },
    #[error("failed to read {path}: {source}")]
    ReadManifest {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to canonicalize working directory {path}: {source}")]
    CanonicalizeDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to parse {path}: {source}")]
    ParseManifest {
        path: PathBuf,
        #[source]
        source: yaml_serde::Error,
    },
    #[error(transparent)]
    Walk(#[from] ignore::Error),
    #[error(transparent)]
    Sources(#[from] walkdir::Error),
}

#[derive(Debug, Clone)]
pub struct WorkspacePackage {
    pub root: PathBuf,
    pub manifest: iris_spago::Package,
    pub has_tests: bool,
}

#[derive(Debug)]
pub struct Workspace {
    pub root: PathBuf,
    pub packages: BTreeMap<String, WorkspacePackage>,
    pub selected: Option<String>,
    /// Nested workspace roots excluded from package source walks.
    nested_workspaces: Vec<PathBuf>,
    pub(crate) directories: Vec<PathBuf>,
}

impl Workspace {
    pub fn discover(
        current_directory: &Path,
        requested_package: Option<&str>,
        output: Option<&Path>,
    ) -> Result<Workspace, WorkspaceError> {
        let current_directory = dunce::canonicalize(current_directory).map_err(|source| {
            WorkspaceError::CanonicalizeDirectory { path: current_directory.to_path_buf(), source }
        })?;
        let (root, inferred_package) = find_root(&current_directory)?;
        let output = output.map_or_else(|| default_output(&root), Path::to_path_buf);
        let (packages, nested_workspaces, directories) = discover_packages(&root, &output)?;
        if packages.is_empty() {
            return Err(WorkspaceError::NoPackages);
        }

        let selected = if let Some(requested) = requested_package {
            if !packages.contains_key(requested) {
                let available = packages.keys().cloned().collect_vec().join(", ");
                return Err(WorkspaceError::UnknownPackage {
                    requested: requested.to_owned(),
                    available,
                });
            }
            Some(requested.to_owned())
        } else if let Some(inferred) = inferred_package.filter(|name| packages.contains_key(name)) {
            Some(inferred)
        } else if packages.len() == 1 {
            packages.keys().next().cloned()
        } else {
            None
        };

        Ok(Workspace { root, packages, selected, nested_workspaces, directories })
    }

    /// Library and test sources of every workspace package, without fetching dependencies.
    pub fn source_files(&self) -> Result<Vec<PathBuf>, WorkspaceError> {
        let directories = self.packages.values().flat_map(|package| {
            iris_spago::package_source_directories().map(|directory| package.root.join(directory))
        });
        let mut files = BTreeSet::new();
        for directory in directories.filter(|directory| directory.is_dir()) {
            let entries = WalkDir::new(directory).follow_root_links(false).into_iter();
            let entries = entries.filter_entry(|entry| {
                !self.nested_workspaces.iter().any(|root| entry.path().starts_with(root))
            });
            for entry in entries {
                let entry = entry?;
                if entry.file_type().is_file()
                    && entry.file_name().as_encoded_bytes().ends_with(b".purs")
                {
                    files.insert(entry.into_path());
                }
            }
        }
        Ok(files.into_iter().collect())
    }

    pub fn require_selected(&self) -> Result<&WorkspacePackage, WorkspaceError> {
        let Some(name) = &self.selected else {
            return Err(WorkspaceError::AmbiguousPackage);
        };
        Ok(&self.packages[name])
    }
}

pub(crate) fn find_root(
    current_directory: &Path,
) -> Result<(PathBuf, Option<String>), WorkspaceError> {
    let mut inferred_package = None;
    for directory in current_directory.ancestors() {
        let path = directory.join(MANIFEST_FILE);
        if !path.is_file() {
            continue;
        }
        let manifest = read_manifest(&path)?;
        if manifest.workspace.is_some() {
            return Ok((directory.to_path_buf(), inferred_package));
        }
        if inferred_package.is_none()
            && let Some(package) = manifest.package
        {
            inferred_package = Some(package.name.into());
        }
    }
    Err(WorkspaceError::MissingWorkspace(current_directory.to_path_buf()))
}

pub(crate) fn default_output(root: &Path) -> PathBuf {
    let output = root.join("output");
    dunce::canonicalize(&output).unwrap_or_else(|_| dunce::simplified(&output).to_path_buf())
}

type DiscoveredWorkspace = (BTreeMap<String, WorkspacePackage>, Vec<PathBuf>, Vec<PathBuf>);

fn discover_packages(root: &Path, output: &Path) -> Result<DiscoveredWorkspace, WorkspaceError> {
    let mut builder = WalkBuilder::new(root);
    builder.hidden(false);
    builder.ignore(false);
    builder.require_git(false);
    builder.git_global(false);
    builder.git_exclude(false);
    builder.parents(false);
    let filter_root = root.to_path_buf();
    let filter_output = output.to_path_buf();
    builder
        .filter_entry(move |entry| !excluded_directory(entry.path(), &filter_root, &filter_output));
    let mut directories = Vec::new();
    let mut manifests = Vec::new();
    for entry in builder.build() {
        let entry = entry?;
        let Some(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            directories.push(entry.into_path());
        } else if file_type.is_file() && entry.file_name() == MANIFEST_FILE {
            manifests.push(entry.into_path());
        }
    }
    manifests.sort_by_key(|path| path.components().count());

    let mut nested_workspaces = Vec::new();
    let mut packages = BTreeMap::new();
    for path in manifests {
        let package_root =
            path.parent().expect("invariant violated: spago.yaml path has no parent");
        if package_root != root
            && nested_workspaces.iter().any(|nested: &PathBuf| package_root.starts_with(nested))
        {
            continue;
        }

        let manifest = read_manifest(&path)?;
        if package_root != root && manifest.workspace.is_some() {
            nested_workspaces.push(package_root.to_path_buf());
            continue;
        }
        let Some(package) = manifest.package else {
            continue;
        };
        let name = package.name.to_string();
        let workspace_package = WorkspacePackage {
            root: package_root.to_path_buf(),
            has_tests: package_root.join("test").is_dir(),
            manifest: package,
        };
        if let Some(previous) = packages.insert(String::clone(&name), workspace_package) {
            return Err(WorkspaceError::DuplicatePackage {
                name,
                first: previous.root,
                second: package_root.to_path_buf(),
            });
        }
    }
    Ok((packages, nested_workspaces, directories))
}

fn excluded_directory(path: &Path, root: &Path, output: &Path) -> bool {
    if path == root {
        return false;
    }
    if path == output {
        return true;
    }
    matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some(".git" | ".spago" | "node_modules")
    )
}

fn read_manifest(path: &Path) -> Result<iris_spago::Manifest, WorkspaceError> {
    iris_spago::read_manifest(path).map_err(|error| match error {
        iris_spago::ManifestError::Read { path, source } => {
            WorkspaceError::ReadManifest { path, source }
        }
        iris_spago::ManifestError::Parse { path, source } => {
            WorkspaceError::ParseManifest { path, source }
        }
    })
}
