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

use super::ProjectFailure;
use crate::{DiscoveredPackages, Workspace, discover_packages};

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
    digest: [u8; 32],
    lock: RegistryLock,
}

pub(super) fn prepare_packages(
    workspace: &Workspace,
    directory: &Path,
    quiet: bool,
) -> Result<DiscoveredPackages, ProjectFailure> {
    let spago = SpagoCommand::with_workspace_root(directory, &workspace.root)?;
    let selected = workspace.selected.as_deref();
    let command = spago.fetch_command(selected);
    let inputs = || FetchInputs::read(workspace, directory, Path::new(command.get_program()));
    let before = inputs();
    let cache = workspace.root.join(".spago");
    let receipt = cache.join("iris-fetch-v1");
    if let Some(before) = &before
        && regular_directory(&cache)
        && fs::symlink_metadata(&receipt).is_ok_and(|info| info.is_file() && info.len() == 32)
        && fs::read(&receipt).is_ok_and(|stored| stored == before.digest)
        && let (true, Ok(discovered)) = rayon::join(
            || before.lock.matches_installation(&cache.join("p")),
            || discover_packages(workspace),
        )
    {
        return Ok(discovered);
    }

    spago.fetch(selected, !quiet)?;
    let discovered = discover_packages(workspace)?;
    if let Some(before) = before
        && regular_directory(&cache)
        && before.lock.matches_installation(&cache.join("p"))
        && inputs().is_some_and(|after| after.digest == before.digest)
        && let Ok(mut file) = tempfile::NamedTempFile::new_in(cache)
        && file.write_all(&before.digest).is_ok()
    {
        let _ = file.persist(receipt);
    }
    Ok(discovered)
}

impl FetchInputs {
    fn read(workspace: &Workspace, directory: &Path, executable: &Path) -> Option<FetchInputs> {
        if directory != workspace.root {
            return None;
        }
        let config = iris_spago::read_manifest(&workspace.root.join(iris_spago::MANIFEST_FILE))
            .ok()?
            .workspace?;
        if !matches!(config.package_set, Some(iris_spago::SetAddress::Registry { .. }))
            || !config.extra_packages.is_empty()
        {
            return None;
        }
        let lock_path = workspace.root.join("spago.lock");
        if !fs::symlink_metadata(&lock_path).ok()?.is_file() {
            return None;
        }
        let bytes = fs::read(lock_path).ok()?;
        let lock = serde_json::from_slice(&bytes).ok()?;
        let mut digest = Sha256::new();
        let mut field = |bytes: &[u8]| {
            digest.update((bytes.len() as u64).to_le_bytes());
            digest.update(bytes);
        };
        field(&bytes);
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
        Some(FetchInputs { digest: digest.finalize().into(), lock })
    }
}

impl RegistryLock {
    fn matches_installation(&self, installed: &Path) -> bool {
        let Some(archives) = registry_archives() else { return false };
        regular_directory(installed)
            && self.packages.par_iter().all(|(name, package)| {
                let RegistryPackage::Registry { version, integrity } = package;
                if Path::new(name).file_name() != Some(name.as_ref())
                    || Path::new(version).file_name() != Some(version.as_ref())
                {
                    return false;
                }
                let archive = archives.join(name).join(format!("{version}.tar.gz"));
                let package = installed.join(format!("{name}-{version}"));
                verify_archive(&archive, integrity, &package).is_some()
            })
    }
}

fn verify_archive(archive: &Path, integrity: &str, package: &Path) -> Option<()> {
    if !regular_directory(package) || !fs::metadata(archive).ok()?.is_file() {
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
        files.insert(entry.path().strip_prefix(parent).ok()?.to_path_buf());
    }
    let mut contents = [0; 8192];
    let mut expected = [0; 8192];
    let decoder = GzDecoder::new(bytes.as_slice());
    let mut archive = tar::Archive::new(BufReader::with_capacity(65536, decoder));
    for entry in archive.entries().ok()? {
        let mut entry = entry.ok()?;
        let path = parent.join(files.take(entry.path().ok()?.as_ref())?);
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
