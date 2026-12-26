use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;
use std::{env, fs, io, process};

use rayon::prelude::*;
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::configuration::{ForeignSource, ForeignUnit, Platform};
use crate::header::foreign_header_name;

const RUNTIME_HEADER: &str = include_str!("../runtime/iris.h");
const RUNTIME_SOURCE: &str = include_str!("../runtime/runtime.c");

const COMPILER_HINT: &str = "native builds need clang with LLVM link-time optimization, and IRIS_CLANG selects the compiler";

const COMPILER_ENVIRONMENT: &[&str] = &[
    "CPATH",
    "C_INCLUDE_PATH",
    "CPLUS_INCLUDE_PATH",
    "OBJC_INCLUDE_PATH",
    "SDKROOT",
    "MACOSX_DEPLOYMENT_TARGET",
    "CCC_OVERRIDE_OPTIONS",
    "CLANG_NO_DEFAULT_CONFIG",
];

static STAGED_OBJECTS: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Error)]
pub enum ToolchainError {
    #[error("could not start `{program}` for {step}: {error}; {hint}")]
    Spawn { program: String, step: String, hint: String, error: io::Error },
    #[error("{step} failed with {status}\ncommand: {command}\n{output}")]
    Failed { step: String, command: String, status: String, output: String },
    #[error(
        "the iris.toml entry for `{module}` lists the source {path}, which does not exist",
        path = path.display()
    )]
    MissingSource { module: String, path: PathBuf },
    #[error("could not write {path}: {error}", path = path.display())]
    Io { path: PathBuf, error: io::Error },
}

pub struct Toolchain {
    pub compiler: OsString,
    pub platform: Platform,
}

impl Toolchain {
    pub fn emit_sources(
        llvm: &str,
        units: &[ForeignUnit],
        directory: &Path,
    ) -> Result<(), ToolchainError> {
        let foreign = directory.join("foreign");
        create_directory(&foreign)?;

        write(&directory.join("iris.h"), RUNTIME_HEADER)?;
        write(&directory.join("runtime.c"), RUNTIME_SOURCE)?;
        write(&directory.join("program.ll"), llvm)?;

        let headers = directory.join("iris");
        create_directory(&headers)?;
        let mut staged = HashSet::new();
        for unit in units {
            write(&directory.join(foreign_header_name(unit.module)), &unit.header)?;
            for source in &unit.build.sources {
                if let ForeignSource::Bundled { name, contents } = source
                    && staged.insert(name)
                {
                    write(&foreign.join(name), contents)?;
                }
            }
        }
        Ok(())
    }

    pub fn build_executable(
        &self,
        llvm: &str,
        units: &[ForeignUnit],
        directory: &Path,
        executable: &Path,
    ) -> Result<(), ToolchainError> {
        Toolchain::emit_sources(llvm, units, directory)?;
        let foreign = directory.join("foreign");
        let objects = directory.join("objects");
        create_directory(&objects)?;
        let mut compilations = vec![Compilation {
            source: directory.join("runtime.c"),
            headers: Vec::new(),
            flags: Vec::new(),
            object: objects.join("runtime.o"),
            step: "compiling the Iris runtime".to_string(),
        }];

        let mut link = Vec::new();
        let mut compiled = HashSet::new();
        for (index, &ForeignUnit { module, build, .. }) in units.iter().enumerate() {
            let mut flags = build.compile.clone();
            if !build.pkg_config.is_empty() {
                flags.extend(pkg_config(module, "--cflags", &build.pkg_config)?);
            }

            let step = format!("compiling the foreign code of `{module}`");
            for (position, source) in build.sources.iter().enumerate() {
                let path = match source {
                    ForeignSource::Bundled { name, .. } if name.ends_with(".h") => continue,
                    ForeignSource::Bundled { name, .. } => foreign.join(name),
                    ForeignSource::File(path) if path.is_file() => path.clone(),
                    ForeignSource::File(path) => {
                        let module = module.to_string();
                        return Err(ToolchainError::MissingSource { module, path: path.clone() });
                    }
                };
                if !compiled.insert((path.clone(), flags.clone())) {
                    continue;
                }

                let object = objects.join(format!("{index}-{position}.o"));
                let headers = units.iter().filter(|unit| unit.build.sources.contains(source));
                let headers = headers.map(|unit| directory.join(foreign_header_name(unit.module)));
                let headers = headers.collect::<Vec<_>>();
                let flags = flags.clone();
                let step = step.clone();
                compilations.push(Compilation { source: path, headers, flags, object, step });
            }

            link.extend(build.link.iter().cloned());
            if !build.pkg_config.is_empty() {
                link.extend(pkg_config(module, "--libs", &build.pkg_config)?);
            }
        }

        let mut probes = HashMap::new();
        for compilation in &compilations {
            if let Some(language) = language(&compilation.source) {
                let flags = compilation.flags.as_slice();
                let probe = || self.probe(directory, flags, language);
                probes.entry((flags, language)).or_insert_with(probe);
            }
        }

        let compiled = compilations.par_iter().map(|compilation| {
            let language = language(&compilation.source);
            let probe =
                language.and_then(|language| probes[&(&*compilation.flags, language)].as_deref());
            self.compile(directory, compilation, probe)
        });
        let compiled = compiled.collect::<Vec<_>>().into_iter().collect::<Result<Vec<_>, _>>()?;

        let mut inputs = vec![directory.join("program.ll")];
        inputs.extend(compiled.iter().cloned());
        let mut command = Command::new(&self.compiler);
        command.args(["-O2", "-flto", "-Wno-override-module"]);
        if self.platform == Platform::Linux {
            command.args(["-fuse-ld=lld", "-Wl,--lto-partitions=8"]);
        }
        command.args(&inputs).arg("-o").arg(executable).args(&link).arg("-lm");
        output(&mut command, "linking the executable", COMPILER_HINT)?;
        prune_objects(&objects, &compiled)
    }

    fn compile(
        &self,
        directory: &Path,
        compilation: &Compilation,
        probe: Option<&[u8]>,
    ) -> Result<PathBuf, ToolchainError> {
        let Compilation { source, headers, flags, object, step } = compilation;
        let mut arguments = vec![OsString::from("-O2"), "-flto".into(), "-fexceptions".into()];
        arguments.extend(["-I".into(), directory.into()]);
        if language(source).is_some() {
            for header in headers {
                arguments.extend(["-include".into(), header.into()]);
            }
        }
        arguments.extend(flags.iter().map(OsString::from));
        arguments.push(source.into());

        let Some(key) = probe.and_then(|probe| self.object_key(probe, &arguments)) else {
            self.compile_object(&arguments, object, step)?;
            return Ok(object.clone());
        };

        let cached = object.with_file_name(format!("{key}.o"));
        if !cached.is_file() {
            self.compile_object(&arguments, &cached, step)?;
        } else if cfg!(debug_assertions) {
            let fresh = staged_object(&cached);
            self.compile_to(&arguments, &fresh, step)?;
            let matches = fs::read(&fresh).ok() == fs::read(&cached).ok();
            let _ = fs::remove_file(&fresh);
            assert!(
                matches,
                "invariant violated: the cached object {} differs from a fresh compilation",
                cached.display()
            );
        }
        Ok(cached)
    }

    fn compile_object(
        &self,
        arguments: &[OsString],
        object: &Path,
        step: &str,
    ) -> Result<(), ToolchainError> {
        let staged = staged_object(object);
        if let Err(error) = self.compile_to(arguments, &staged, step) {
            let _ = fs::remove_file(&staged);
            return Err(error);
        }
        fs::rename(&staged, object)
            .map_err(|error| ToolchainError::Io { path: object.to_path_buf(), error })
    }

    fn compile_to(
        &self,
        arguments: &[OsString],
        object: &Path,
        step: &str,
    ) -> Result<(), ToolchainError> {
        let mut command = Command::new(&self.compiler);
        command.arg("-c").args(arguments).arg("-o").arg(object);
        output(&mut command, step, COMPILER_HINT).map(|_| ())
    }

    fn probe(&self, directory: &Path, flags: &[String], language: &str) -> Option<Vec<u8>> {
        let mut command = Command::new(&self.compiler);
        command.args(["-###", "-c", "-O2", "-flto", "-fexceptions", "-I"]).arg(directory);
        command.args(flags).args(["-x", language, "/dev/null", "-o", "probe.o"]);
        let output = command.output().ok().filter(|output| output.status.success())?;

        let driver = String::from_utf8_lossy(&output.stderr);
        let frontend = driver.lines().find(|line| line.contains("\"-cc1\""))?;
        let frontend = fs::metadata(frontend.split('"').nth(1)?).ok()?;
        let modified = frontend.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;

        let mut probe = Sha256::new();
        probe.update(&output.stdout);
        probe.update(&output.stderr);
        probe.update(frontend.len().to_le_bytes());
        probe.update(modified.as_nanos().to_le_bytes());
        for variable in COMPILER_ENVIRONMENT {
            match env::var_os(variable) {
                Some(value) => update_field(&mut probe, value.as_encoded_bytes()),
                None => probe.update(u64::MAX.to_le_bytes()),
            }
        }
        Some(probe.finalize().to_vec())
    }

    fn object_key(&self, probe: &[u8], arguments: &[OsString]) -> Option<String> {
        let mut command = Command::new(&self.compiler);
        command.arg("-E").args(arguments);
        let output = command.output().ok().filter(|output| output.status.success())?;
        if output.stdout.windows(b".incbin".len()).any(|window| window == b".incbin") {
            return None;
        }

        let mut key = Sha256::new();
        update_field(&mut key, self.compiler.as_encoded_bytes());
        update_field(&mut key, probe);
        for argument in arguments {
            update_field(&mut key, argument.as_encoded_bytes());
        }
        update_field(&mut key, &output.stdout);
        Some(key.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
    }
}

fn language(source: &Path) -> Option<&'static str> {
    match source.extension().and_then(OsStr::to_str) {
        Some("c") => Some("c"),
        Some("m") => Some("objective-c"),
        _ => None,
    }
}

fn update_field(hasher: &mut Sha256, bytes: &[u8]) {
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

fn staged_object(object: &Path) -> PathBuf {
    let staged = STAGED_OBJECTS.fetch_add(1, Ordering::Relaxed);
    object.with_extension(format!("{}-{staged}.tmp", process::id()))
}

fn prune_objects(objects: &Path, used: &[PathBuf]) -> Result<(), ToolchainError> {
    let error = |error| ToolchainError::Io { path: objects.to_path_buf(), error };
    for entry in fs::read_dir(objects).map_err(error)? {
        let path = entry.map_err(error)?.path();
        if path.extension() != Some(OsStr::new("o")) || used.contains(&path) {
            continue;
        }
        match fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(ToolchainError::Io { path, error });
            }
            _ => {}
        }
    }
    Ok(())
}

struct Compilation {
    source: PathBuf,
    headers: Vec<PathBuf>,
    flags: Vec<String>,
    object: PathBuf,
    step: String,
}

fn pkg_config(
    module: &str,
    mode: &str,
    packages: &[String],
) -> Result<Vec<String>, ToolchainError> {
    let mut command = Command::new("pkg-config");
    command.arg(mode).args(packages);
    let step = format!("finding the `pkg-config` packages of `{module}`");
    let hint = format!("the iris.toml entry for `{module}` lists `pkg-config` packages");
    let output = output(&mut command, &step, &hint)?;
    Ok(output.split_whitespace().map(String::from).collect())
}

fn output(command: &mut Command, step: &str, hint: &str) -> Result<String, ToolchainError> {
    let program = command.get_program().to_string_lossy().into_owned();
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            let step = step.to_string();
            let hint = hint.to_string();
            return Err(ToolchainError::Spawn { program, step, hint, error });
        }
    };

    if !output.status.success() {
        let arguments = command.get_args().map(OsStr::to_string_lossy);
        let command = std::iter::once(command.get_program().to_string_lossy()).chain(arguments);
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        return Err(ToolchainError::Failed {
            step: step.to_string(),
            command: command.collect::<Vec<_>>().join(" "),
            status: output.status.to_string(),
            output: text,
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn create_directory(path: &Path) -> Result<(), ToolchainError> {
    fs::create_dir_all(path).map_err(|error| ToolchainError::Io { path: path.to_path_buf(), error })
}

fn write(path: &Path, contents: &str) -> Result<(), ToolchainError> {
    fs::write(path, contents)
        .map_err(|error| ToolchainError::Io { path: path.to_path_buf(), error })
}
