use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

use rayon::prelude::*;
use thiserror::Error;

use crate::configuration::{ForeignSource, ForeignUnit, Platform};
use crate::header::foreign_header_name;

const RUNTIME_HEADER: &str = include_str!("../runtime/iris.h");
const RUNTIME_SOURCE: &str = include_str!("../runtime/runtime.c");

const COMPILER_HINT: &str = "native builds need clang with LLVM link-time optimization, and IRIS_CLANG selects the compiler";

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
    pub fn build_executable(
        &self,
        llvm: &str,
        units: &[ForeignUnit],
        directory: &Path,
        executable: &Path,
    ) -> Result<(), ToolchainError> {
        let foreign = directory.join("foreign");
        let objects = directory.join("objects");
        create_directory(&foreign)?;
        create_directory(&objects)?;

        write(&directory.join("iris.h"), RUNTIME_HEADER)?;
        write(&directory.join("runtime.c"), RUNTIME_SOURCE)?;
        write(&directory.join("program.ll"), llvm)?;

        let mut compilations = vec![Compilation {
            source: directory.join("runtime.c"),
            headers: Vec::new(),
            flags: Vec::new(),
            object: objects.join("runtime.o"),
            step: "compiling the Iris runtime".to_string(),
        }];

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

        let compiled =
            compilations.par_iter().map(|compilation| self.compile(directory, compilation));
        compiled.collect::<Vec<_>>().into_iter().collect::<Result<(), _>>()?;

        let mut inputs = vec![directory.join("program.ll")];
        inputs.extend(compilations.into_iter().map(|compilation| compilation.object));
        let mut command = Command::new(&self.compiler);
        command.args(["-O2", "-flto", "-Wno-override-module"]);
        if self.platform == Platform::Linux {
            command.arg("-fuse-ld=lld");
        }
        command.args(&inputs).arg("-o").arg(executable).args(&link).arg("-lm");
        output(&mut command, "linking the executable", COMPILER_HINT).map(|_| ())
    }

    fn compile(&self, directory: &Path, compilation: &Compilation) -> Result<(), ToolchainError> {
        let Compilation { source, headers, flags, object, step } = compilation;
        let mut command = Command::new(&self.compiler);
        command.args(["-c", "-O2", "-flto", "-fexceptions", "-I"]).arg(directory);
        if matches!(source.extension().and_then(OsStr::to_str), Some("c" | "m")) {
            for header in headers {
                command.arg("-include").arg(header);
            }
        }
        command.args(flags).arg(source).arg("-o").arg(object);
        output(&mut command, step, COMPILER_HINT).map(|_| ())
    }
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
