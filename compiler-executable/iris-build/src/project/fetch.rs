use std::borrow::Borrow;
use std::collections::{BTreeMap, HashSet};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::bufread::GzDecoder;
use iris_spago::SpagoCommand;
use rayon::prelude::*;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use super::{PreparedProject, ProjectFailure};
use crate::{Workspace, discover_packages};

#[derive(Deserialize)]
struct RegistryLock {
    packages: BTreeMap<String, RegistryPackage>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum RegistryPackage {
    Registry { version: String, integrity: String },
}

struct FetchInputs {
    bytes: Vec<u8>,
    lock: RegistryLock,
}

pub(super) fn prepare<W: Borrow<Workspace> + Send>(
    directory: &Path,
    quiet: bool,
    discover: impl FnOnce() -> Result<(W, PathBuf), ProjectFailure> + Send,
) -> Result<PreparedProject, ProjectFailure> {
    let inputs = FetchInputs::read(directory);
    let cache = directory.join(".spago");
    let receipt = cache.join("iris-fetch-v1");
    let stored = inputs.as_ref().and_then(|_| {
        if !regular_directory(&cache)
            || !fs::symlink_metadata(&receipt).is_ok_and(|info| info.is_file() && info.len() == 32)
        {
            return None;
        }
        <[u8; 32]>::try_from(fs::read(&receipt).ok()?).ok()
    });
    let (request, verified) = rayon::join(
        || -> Result<_, ProjectFailure> {
            let (owner, output) = discover()?;
            let workspace = owner.borrow();
            let spago = SpagoCommand::with_workspace_root(directory, &workspace.root)?;
            let command = spago.fetch_command(workspace.selected.as_deref());
            let before = inputs.as_ref().and_then(|inputs| {
                inputs.digest(workspace, directory, Path::new(command.get_program()))
            });
            let packages = if before.is_some() && before == stored {
                discover_packages(workspace).ok()
            } else {
                None
            };
            Ok((owner, output, spago, command, before, packages))
        },
        || {
            stored.is_some()
                && inputs
                    .as_ref()
                    .is_some_and(|inputs| inputs.lock.matches_installation(&cache.join("p")))
        },
    );
    let (owner, output, spago, command, before, packages) = request?;
    let workspace = owner.borrow();
    let discovered = if let Some(packages) = packages.filter(|_| verified) {
        packages
    } else {
        spago.fetch(workspace.selected.as_deref(), !quiet)?;
        let packages = discover_packages(workspace)?;
        if let Some(before) = before
            && let Some(inputs) = inputs
            && regular_directory(&cache)
            && inputs.lock.matches_installation(&cache.join("p"))
            && FetchInputs::read(directory).and_then(|after| {
                after.digest(workspace, directory, Path::new(command.get_program()))
            }) == Some(before)
            && let Ok(mut file) = tempfile::NamedTempFile::new_in(cache)
            && file.write_all(&before).is_ok()
        {
            let _ = file.persist(receipt);
        }
        packages
    };
    Ok(PreparedProject {
        root: workspace.root.clone(),
        output,
        source_globs: discovered.source_globs,
        packages: discovered.packages,
    })
}

impl FetchInputs {
    fn read(directory: &Path) -> Option<FetchInputs> {
        let manifest = directory.join(iris_spago::MANIFEST_FILE);
        if !fs::symlink_metadata(&manifest).ok()?.is_file() {
            return None;
        }
        let config = iris_spago::read_manifest(&manifest).ok()?.workspace?;
        if !matches!(config.package_set, Some(iris_spago::SetAddress::Registry { .. }))
            || !config.extra_packages.is_empty()
        {
            return None;
        }
        let lock_path = directory.join("spago.lock");
        if !fs::symlink_metadata(&lock_path).ok()?.is_file() {
            return None;
        }
        let bytes = fs::read(lock_path).ok()?;
        let lock = serde_json::from_slice(&bytes).ok()?;
        Some(FetchInputs { bytes, lock })
    }

    fn digest(
        &self,
        workspace: &Workspace,
        directory: &Path,
        executable: &Path,
    ) -> Option<[u8; 32]> {
        if dunce::canonicalize(directory).ok()? != workspace.root {
            return None;
        }
        let mut digest = Sha256::new();
        let mut field = |bytes: &[u8]| {
            digest.update((bytes.len() as u64).to_le_bytes());
            digest.update(bytes);
        };
        field(&self.bytes);
        field(iris_spago::COMPILER_VERSION.as_bytes());
        field(workspace.root.as_os_str().as_encoded_bytes());
        field(workspace.selected.as_deref().unwrap_or_default().as_bytes());
        let executable = if executable.is_absolute() {
            executable.to_path_buf()
        } else if executable.components().count() == 1 {
            env::split_paths(&env::var_os("PATH")?)
                .map(|dir| dir.join(executable))
                .find(|path| path.is_file())?
        } else {
            directory.join(executable)
        };
        let executable = dunce::canonicalize(executable).ok()?;
        let metadata = fs::metadata(&executable).ok()?;
        if !metadata.is_file() {
            return None;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = metadata.permissions().mode();
            if mode & 0o111 == 0 {
                return None;
            }
            field(&mode.to_le_bytes());
        }
        field(executable.as_os_str().as_encoded_bytes());
        field(&Sha256::digest(fs::read(executable).ok()?));
        let entries = WalkDir::new(&workspace.root).sort_by_file_name().into_iter();
        for entry in entries.filter_entry(|entry| {
            entry.depth() == 0
                || !matches!(entry.file_name().to_str(), Some(".git" | ".spago" | "node_modules"))
        }) {
            let entry = entry.ok()?;
            if entry.file_type().is_symlink() {
                return None;
            }
            if matches!(entry.file_name().to_str(), Some(iris_spago::MANIFEST_FILE | ".gitignore"))
            {
                if !entry.file_type().is_file() {
                    return None;
                }
                field(entry.path().as_os_str().as_encoded_bytes());
                field(&fs::read(entry.path()).ok()?);
            }
        }
        for package in workspace.packages.values() {
            field(package.manifest.name.as_bytes());
            field(&[u8::from(package.has_tests)]);
        }
        Some(digest.finalize().into())
    }
}

impl RegistryLock {
    fn matches_installation(&self, installed: &Path) -> bool {
        let Some(archives) = registry_archives() else { return false };
        if !regular_directory(installed) {
            return false;
        }
        let mut packages = Vec::with_capacity(self.packages.len());
        for (name, package) in &self.packages {
            let RegistryPackage::Registry { version, integrity } = package;
            if Path::new(name).file_name() != Some(name.as_ref())
                || Path::new(version).file_name() != Some(version.as_ref())
            {
                return false;
            }
            let archive = archives.join(name).join(format!("{version}.tar.gz"));
            let Ok(metadata) = fs::metadata(&archive) else {
                return false;
            };
            if !metadata.is_file() {
                return false;
            }
            packages.push((
                std::cmp::Reverse(metadata.len()),
                archive,
                integrity,
                installed.join(format!("{name}-{version}")),
            ));
        }
        packages.sort_unstable_by_key(|package| package.0);
        packages.into_par_iter().with_max_len(1).all(|(_, archive, integrity, package)| {
            verify_archive(&archive, integrity, &package).is_some()
        })
    }
}

fn verify_archive(archive: &Path, integrity: &str, package: &Path) -> Option<()> {
    if !regular_directory(package) {
        return None;
    }
    let bytes = fs::read(archive).ok()?;
    if STANDARD.encode(Sha256::digest(&bytes)) != integrity.strip_prefix("sha256-")? {
        return None;
    }
    let parent = package.parent()?;
    let mut files = HashSet::new();
    for entry in WalkDir::new(package).follow_root_links(false) {
        let entry = entry.ok()?;
        if !entry.file_type().is_file() && !entry.file_type().is_dir() {
            return None;
        }
        files.insert(entry.path().strip_prefix(parent).ok()?.as_os_str().to_owned());
    }
    let mut contents = [0; 8192];
    let mut expected = [0; 8192];
    let decoder = GzDecoder::new(bytes.as_slice());
    let mut archive = tar::Archive::new(BufReader::with_capacity(65536, decoder));
    for entry in archive.entries().ok()? {
        let mut entry = entry.ok()?;
        let name = entry.path().ok()?;
        let spelling = name.components().as_path();
        let matched = files.take(spelling.as_os_str()).or_else(|| {
            let normalized: PathBuf = name.components().collect();
            (normalized == name).then(|| files.take(normalized.as_os_str())).flatten()
        })?;
        let path = parent.join(matched);
        let kind = entry.header().entry_type();
        let installed = fs::symlink_metadata(&path).ok()?;
        if kind.is_dir() && installed.is_dir() {
            continue;
        }
        if !kind.is_file() || !installed.is_file() || entry.size() != installed.len() {
            return None;
        }
        let mut installed = fs::File::open(path).ok()?;
        let mut remaining = entry.size();
        while remaining != 0 {
            let count = remaining.min(contents.len() as u64) as usize;
            installed.read_exact(&mut contents[..count]).ok()?;
            entry.read_exact(&mut expected[..count]).ok()?;
            if contents[..count] != expected[..count] {
                return None;
            }
            remaining -= count as u64;
        }
        if installed.read(&mut contents[..1]).ok()? != 0 {
            return None;
        }
    }
    files.is_empty().then_some(())
}

fn regular_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|info| info.is_dir())
}

fn registry_archives() -> Option<PathBuf> {
    let cache = if cfg!(target_os = "macos") {
        env::home_dir()?.join("Library/Caches/spago-nodejs")
    } else if cfg!(windows) {
        PathBuf::from(env::var_os("LOCALAPPDATA")?).join("spago-nodejs/Cache")
    } else {
        let base = env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| Some(env::home_dir()?.join(".cache")))?;
        base.join("spago-nodejs")
    };
    Some(cache.join("packages"))
}
