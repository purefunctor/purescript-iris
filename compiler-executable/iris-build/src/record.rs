use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, io, process};

use files::ForeignSourceKind;
use rayon::prelude::*;
use sha2::{Digest as _, Sha256};
use smol_str::SmolStr;
use url::Url;

use super::compile::ProjectCompilation;

const RECORD_FILENAME: &str = ".iris-build-record";
const RECORD_MAGIC: &[u8] = b"iris build record 1\n";
const RACY_INTERVAL: Duration = Duration::from_secs(2);
const CLOCK_TOLERANCE: Duration = Duration::from_secs(1);

pub(crate) type ContentDigest = [u8; 32];

pub(crate) fn content_digest(content: &[u8]) -> ContentDigest {
    Sha256::digest(content).into()
}

pub(crate) fn invalidate(output: &Path) -> io::Result<()> {
    match fs::remove_file(output.join(RECORD_FILENAME)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Signature {
    device: u64,
    inode: u64,
    mode: u64,
    size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl Signature {
    #[cfg(unix)]
    fn of(metadata: &fs::Metadata) -> Option<Signature> {
        use std::os::unix::fs::MetadataExt;
        Some(Signature {
            device: metadata.dev(),
            inode: metadata.ino(),
            mode: u64::from(metadata.mode()),
            size: metadata.size(),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
        })
    }

    #[cfg(not(unix))]
    fn of(_: &fs::Metadata) -> Option<Signature> {
        None
    }

    fn is_racy(&self, threshold: Timestamp) -> bool {
        self.modified >= threshold || self.changed >= threshold
    }

    fn encode(&self, encoder: &mut Encoder) {
        for value in [self.device, self.inode, self.mode, self.size] {
            encoder.u64(value);
        }
        for (seconds, nanoseconds) in [self.modified, self.changed] {
            encoder.u64(seconds as u64);
            encoder.u64(nanoseconds as u64);
        }
    }

    fn decode(decoder: &mut Decoder<'_>) -> Option<Signature> {
        Some(Signature {
            device: decoder.u64()?,
            inode: decoder.u64()?,
            mode: decoder.u64()?,
            size: decoder.u64()?,
            modified: (decoder.u64()? as i64, decoder.u64()? as i64),
            changed: (decoder.u64()? as i64, decoder.u64()? as i64),
        })
    }
}

type Timestamp = (i64, i64);

fn racy_threshold(started: SystemTime) -> Option<Timestamp> {
    let threshold = started.checked_sub(RACY_INTERVAL)?.duration_since(UNIX_EPOCH).ok()?;
    Some((i64::try_from(threshold.as_secs()).ok()?, i64::from(threshold.subsec_nanos())))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Absent,
    Present(Signature),
    Link(Signature, Option<Signature>),
}

impl Status {
    fn of(path: &Path) -> Option<Status> {
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(Status::Absent),
            Err(_) => return None,
        };
        let signature = Signature::of(&metadata)?;
        if !metadata.file_type().is_symlink() {
            return Some(Status::Present(signature));
        }
        let target = match fs::metadata(path) {
            Ok(metadata) => Some(Signature::of(&metadata)?),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(_) => return None,
        };
        Some(Status::Link(signature, target))
    }

    fn is_racy(&self, threshold: Timestamp) -> bool {
        match self {
            Status::Absent => false,
            Status::Present(signature) => signature.is_racy(threshold),
            Status::Link(link, target) => {
                link.is_racy(threshold) || target.is_some_and(|target| target.is_racy(threshold))
            }
        }
    }

    fn encode(&self, encoder: &mut Encoder) {
        match self {
            Status::Absent => encoder.u8(0),
            Status::Present(signature) => {
                encoder.u8(1);
                signature.encode(encoder);
            }
            Status::Link(link, None) => {
                encoder.u8(2);
                link.encode(encoder);
            }
            Status::Link(link, Some(target)) => {
                encoder.u8(3);
                link.encode(encoder);
                target.encode(encoder);
            }
        }
    }

    fn decode(decoder: &mut Decoder<'_>) -> Option<Status> {
        match decoder.u8()? {
            0 => Some(Status::Absent),
            1 => Some(Status::Present(Signature::decode(decoder)?)),
            2 => Some(Status::Link(Signature::decode(decoder)?, None)),
            3 => Some(Status::Link(Signature::decode(decoder)?, Some(Signature::decode(decoder)?))),
            _ => None,
        }
    }
}

struct Entry {
    path: PathBuf,
    status: Status,
    digest: Option<ContentDigest>,
}

impl Entry {
    fn observe(path: PathBuf, threshold: Timestamp) -> Option<Entry> {
        let status = Status::of(&path)?;
        if status.is_racy(threshold) {
            return None;
        }
        Some(Entry { path, status, digest: None })
    }

    fn is_current(&self) -> bool {
        if Status::of(&self.path) != Some(self.status) {
            return false;
        }
        let Some(digest) = &self.digest else {
            return true;
        };
        fs::read(&self.path).is_ok_and(|content| content_digest(&content) == *digest)
    }
}

pub(crate) struct Invocation<'a> {
    pub(crate) version: &'a str,
    pub(crate) package: Option<&'a str>,
    pub(crate) color: bool,
    pub(crate) diagnostics: bool,
    pub(crate) current_directory: &'a Path,
    pub(crate) root: &'a Path,
    pub(crate) output: &'a Path,
}

impl Invocation<'_> {
    fn describe(&self) -> Option<String> {
        let executable = dunce::canonicalize(env::current_exe().ok()?).ok()?;
        let Status::Present(identity) = Status::of(&executable)? else {
            return None;
        };
        let paths = [&executable, self.current_directory, self.root, self.output];
        let paths = paths.into_iter().map(|path| path.to_str()).collect::<Option<Vec<_>>>()?;
        Some(format!(
            "executable={:?}\nidentity={identity:?}\nversion={:?}\ncurrent_directory={:?}\nroot={:?}\noutput={:?}\npackage={:?}\ncolor={}\ndiagnostics={}\n",
            paths[0],
            self.version,
            paths[1],
            paths[2],
            paths[3],
            self.package,
            self.color,
            self.diagnostics,
        ))
    }
}

struct BuildRecord {
    invocation: String,
    diagnostics: String,
    packages: Vec<SmolStr>,
    entries: Vec<Entry>,
}

impl BuildRecord {
    fn encode(&self) -> Option<Vec<u8>> {
        let mut encoder = Encoder(RECORD_MAGIC.to_vec());
        encoder.bytes(self.invocation.as_bytes());
        encoder.bytes(self.diagnostics.as_bytes());
        encoder.u64(self.packages.len() as u64);
        for package in &self.packages {
            encoder.bytes(package.as_bytes());
        }
        encoder.u64(self.entries.len() as u64);
        for entry in &self.entries {
            encoder.bytes(entry.path.to_str()?.as_bytes());
            entry.status.encode(&mut encoder);
            match &entry.digest {
                Some(digest) => {
                    encoder.u8(1);
                    encoder.0.extend_from_slice(digest);
                }
                None => encoder.u8(0),
            }
        }
        let checksum = crc32fast::hash(&encoder.0);
        encoder.0.extend_from_slice(&checksum.to_le_bytes());
        Some(encoder.0)
    }

    fn decode(content: &[u8]) -> Option<BuildRecord> {
        let (body, checksum) = content.split_at_checked(content.len().checked_sub(4)?)?;
        if crc32fast::hash(body).to_le_bytes() != checksum {
            return None;
        }
        let mut decoder = Decoder(body.strip_prefix(RECORD_MAGIC)?);
        let invocation = decoder.string()?.to_owned();
        let diagnostics = decoder.string()?.to_owned();
        let packages = (0..decoder.u64()?).map(|_| decoder.string().map(SmolStr::new));
        let packages = packages.collect::<Option<Vec<_>>>()?;
        let entries = (0..decoder.u64()?).map(|_| {
            let path = PathBuf::from(decoder.string()?);
            let status = Status::decode(&mut decoder)?;
            let digest = match decoder.u8()? {
                0 => None,
                1 => Some(decoder.take(32)?.try_into().ok()?),
                _ => return None,
            };
            Some(Entry { path, status, digest })
        });
        let entries = entries.collect::<Option<Vec<_>>>()?;
        decoder.0.is_empty().then_some(BuildRecord { invocation, diagnostics, packages, entries })
    }
}

struct Encoder(Vec<u8>);

impl Encoder {
    fn u8(&mut self, value: u8) {
        self.0.push(value);
    }

    fn u64(&mut self, value: u64) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }

    fn bytes(&mut self, value: &[u8]) {
        self.u64(value.len() as u64);
        self.0.extend_from_slice(value);
    }
}

struct Decoder<'a>(&'a [u8]);

impl<'a> Decoder<'a> {
    fn take(&mut self, length: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        Some(taken)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    fn string(&mut self) -> Option<&'a str> {
        let length = usize::try_from(self.u64()?).ok()?;
        std::str::from_utf8(self.take(length)?).ok()
    }
}

pub(crate) struct ReplayedBuild {
    pub(crate) diagnostics: String,
    pub(crate) packages: Vec<SmolStr>,
    #[cfg(debug_assertions)]
    pub(crate) recorded: BTreeSet<PathBuf>,
}

pub(crate) fn replay(invocation: &Invocation<'_>) -> Option<ReplayedBuild> {
    let started = SystemTime::now();
    let path = invocation.output.join(RECORD_FILENAME);
    let recorded = Status::of(&path)?;
    let record = BuildRecord::decode(&fs::read(&path).ok()?)?;
    if record.invocation != invocation.describe()? {
        return None;
    }
    if !record.entries.par_iter().all(Entry::is_current) {
        return None;
    }
    refresh(&path, recorded, &record, started);
    Some(ReplayedBuild {
        #[cfg(debug_assertions)]
        recorded: record.entries.iter().map(|entry| PathBuf::clone(&entry.path)).collect(),
        diagnostics: record.diagnostics,
        packages: record.packages,
    })
}

fn refresh(path: &Path, recorded: Status, record: &BuildRecord, started: SystemTime) {
    let Some(threshold) = racy_threshold(started) else {
        return;
    };
    let settled = |entry: &Entry| entry.digest.is_some() && !entry.status.is_racy(threshold);
    if !record.entries.iter().any(settled) {
        return;
    }
    let entries = record.entries.iter().map(|entry| Entry {
        path: PathBuf::clone(&entry.path),
        status: entry.status,
        digest: entry.digest.filter(|_| !settled(entry)),
    });
    let refreshed = BuildRecord {
        invocation: String::clone(&record.invocation),
        diagnostics: String::clone(&record.diagnostics),
        packages: Vec::clone(&record.packages),
        entries: entries.collect(),
    };
    let Some(directory) = path.parent() else {
        return;
    };
    if let Some(temporary) = stage(directory, &refreshed)
        && (Status::of(path) != Some(recorded) || fs::rename(&temporary, path).is_err())
    {
        let _ = fs::remove_file(&temporary);
    }
}

fn stage(directory: &Path, record: &BuildRecord) -> Option<PathBuf> {
    let content = record.encode()?;
    let temporary = directory.join(format!("{RECORD_FILENAME}.{}.tmp", process::id()));
    let staged = fs::write(&temporary, content).ok().and_then(|()| {
        let written = fs::metadata(&temporary).ok()?.modified().ok()?;
        let now = SystemTime::now();
        let skew = now.duration_since(written).or_else(|_| written.duration_since(now));
        skew.is_ok_and(|skew| skew <= CLOCK_TOLERANCE).then_some(())
    });
    if staged.is_none() {
        let _ = fs::remove_file(&temporary);
    }
    staged.map(|()| temporary)
}

pub(crate) struct BuildRecorder {
    started: SystemTime,
    sources: Option<Vec<Entry>>,
    outputs: Option<Vec<(PathBuf, Option<ContentDigest>)>>,
    diagnostics: Option<String>,
}

pub(crate) struct RecordedWorkspace<'a> {
    pub(crate) invocation: Invocation<'a>,
    pub(crate) workspace_directories: &'a [PathBuf],
    pub(crate) source_roots: &'a BTreeSet<PathBuf>,
    pub(crate) source_directories: &'a [PathBuf],
    pub(crate) packages: Vec<SmolStr>,
}

impl BuildRecorder {
    pub(crate) fn new(started: SystemTime) -> BuildRecorder {
        BuildRecorder { started, sources: None, outputs: None, diagnostics: None }
    }

    pub(crate) fn observe_diagnostics(&mut self, diagnostics: String) {
        self.diagnostics = Some(diagnostics);
    }

    pub(crate) fn observe_outputs(&mut self, outputs: Vec<(PathBuf, Option<ContentDigest>)>) {
        self.outputs = Some(outputs);
    }

    pub(crate) fn observe_sources(
        &mut self,
        compilation: &ProjectCompilation,
        sources: &BTreeSet<PathBuf>,
    ) {
        let Some(threshold) = racy_threshold(self.started) else {
            return;
        };
        let observed = sources.par_iter().map(|path| {
            let foreign = ForeignSourceKind::ALL.map(|kind| path.with_extension(kind.extension()));
            let source = source_entry(PathBuf::clone(path), threshold, |locator| {
                compilation.source_content(locator).ok().flatten()
            });
            let source = source.filter(|source| source.status != Status::Absent);
            let foreign = foreign.into_iter().map(|path| {
                source_entry(path, threshold, |locator| compilation.foreign_content(locator))
            });
            std::iter::once(source).chain(foreign).collect::<Option<Vec<_>>>()
        });
        let observed = observed.collect::<Option<Vec<_>>>();
        self.sources = observed.map(|observed| observed.into_iter().flatten().collect());
    }

    pub(crate) fn commit(self, recorded: RecordedWorkspace<'_>) {
        let _ = self.write(recorded);
    }

    fn write(self, recorded: RecordedWorkspace<'_>) -> Option<()> {
        let threshold = racy_threshold(self.started)?;
        let invocation = recorded.invocation.describe()?;
        let diagnostics = match self.diagnostics {
            Some(diagnostics) => diagnostics,
            None if !recorded.invocation.diagnostics => String::new(),
            None => return None,
        };
        let Invocation { current_directory, root, output, .. } = recorded.invocation;

        let mut paths = BTreeSet::new();
        for directory in current_directory.ancestors().take_while(|path| path.starts_with(root)) {
            paths.insert(directory.to_path_buf());
            paths.insert(directory.join(iris_spago::MANIFEST_FILE));
        }
        for directory in recorded.workspace_directories {
            paths.insert(PathBuf::clone(directory));
            for name in [iris_spago::MANIFEST_FILE, ".gitignore", iris_spago::TEST_DIRECTORY] {
                paths.insert(directory.join(name));
            }
        }
        let spago = root.join(".spago");
        for path in [spago.join("p"), spago.join("g"), spago.join("iris-fetch-stamp"), spago] {
            paths.insert(path);
        }
        paths.insert(root.join("spago.lock"));
        for source_root in recorded.source_roots {
            let ancestors = source_root.ancestors().take_while(|path| !root.starts_with(path));
            paths.extend(ancestors.map(Path::to_path_buf));
        }
        paths.extend(recorded.source_directories.iter().cloned());

        let entries = paths.into_par_iter().map(|path| Entry::observe(path, threshold));
        let mut entries = entries.collect::<Option<Vec<_>>>()?;
        entries.extend(self.sources?);
        let mut observed =
            entries.iter().map(|entry| entry.path.as_path()).collect::<BTreeSet<_>>();
        let parents = entries.iter().filter(|entry| entry.status == Status::Absent);
        let parents = parents.filter_map(|entry| entry.path.parent());
        let parents = parents.filter(|parent| observed.insert(parent)).map(Path::to_path_buf);
        let parents = parents.collect::<Vec<_>>();
        drop(observed);
        for parent in parents {
            let parent = Entry::observe(parent, threshold)?;
            if parent.status == Status::Absent {
                return None;
            }
            entries.push(parent);
        }

        let outputs = self.outputs?.into_par_iter().map(|(path, digest)| {
            let status = Status::of(&path)?;
            if matches!(status, Status::Absent | Status::Link(_, None)) {
                return None;
            }
            let digest = if status.is_racy(threshold) { Some(digest?) } else { None };
            Some(Entry { path, status, digest })
        });
        entries.extend(outputs.collect::<Option<Vec<_>>>()?);

        let record = BuildRecord { invocation, diagnostics, packages: recorded.packages, entries };
        let temporary = stage(output, &record)?;
        if fs::rename(&temporary, output.join(RECORD_FILENAME)).is_err() {
            let _ = fs::remove_file(&temporary);
        }
        Some(())
    }
}

fn source_entry(
    path: PathBuf,
    threshold: Timestamp,
    content: impl FnOnce(&str) -> Option<Arc<str>>,
) -> Option<Entry> {
    let status = Status::of(&path)?;
    let digest = if status.is_racy(threshold) {
        let locator = Url::from_file_path(&path).ok()?;
        Some(content_digest(content(locator.as_str())?.as_bytes()))
    } else {
        None
    };
    Some(Entry { path, status, digest })
}
