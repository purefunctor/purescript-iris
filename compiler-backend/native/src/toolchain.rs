use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::{self, Path, PathBuf};
use std::process::Command;
use std::{fs, io, iter};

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

        let mut inputs = vec![directory.join("program.ll")];
        let runtime = objects.join("runtime.o");
        let step = "compiling the Iris runtime";
        self.compile(directory, &directory.join("runtime.c"), &[], &runtime, step)?;
        inputs.push(runtime);

        let headers = directory.join("iris");
        create_directory(&headers)?;
        for unit in units {
            write(&directory.join(foreign_header_name(unit.module)), &unit.header)?;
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
                    ForeignSource::Bundled { name, contents } => {
                        let path = foreign.join(name);
                        write(&path, contents)?;
                        path
                    }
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
                let path =
                    checked_source(&path, headers, &objects.join(format!("{index}-{position}")))?;
                self.compile(directory, &path, &flags, &object, &step)?;
                inputs.push(object);
            }

            link.extend(build.link.iter().cloned());
            if !build.pkg_config.is_empty() {
                link.extend(pkg_config(module, "--libs", &build.pkg_config)?);
            }
        }

        let mut command = Command::new(&self.compiler);
        command.args(["-O2", "-flto", "-Wno-override-module"]);
        if self.platform == Platform::Linux {
            command.arg("-fuse-ld=lld");
        }
        command.args(&inputs).arg("-o").arg(executable).args(&link).arg("-lm");
        output(&mut command, "linking the executable", COMPILER_HINT).map(|_| ())
    }

    fn compile(
        &self,
        directory: &Path,
        source: &Path,
        flags: &[String],
        object: &Path,
        step: &str,
    ) -> Result<(), ToolchainError> {
        let mut command = Command::new(&self.compiler);
        command.args(["-c", "-O2", "-flto", "-fexceptions", "-fno-omit-frame-pointer", "-I"]);
        command.arg(directory);
        command.args(flags).arg(source).arg("-o").arg(object);
        output(&mut command, step, COMPILER_HINT).map(|_| ())
    }
}

fn checked_source(
    source: &Path,
    headers: impl Iterator<Item = PathBuf>,
    checked: &Path,
) -> Result<PathBuf, ToolchainError> {
    let extension = match source.extension().and_then(OsStr::to_str) {
        Some(extension @ ("c" | "m")) => extension,
        _ => return Ok(source.to_path_buf()),
    };

    let mut contents = String::new();
    for path in iter::once(source.to_path_buf()).chain(headers) {
        let path = path::absolute(&path).map_err(|error| ToolchainError::Io { path, error })?;
        contents.push_str(&format!("#include \"{}\"\n", path.display()));
    }

    let checked = checked.with_extension(extension);
    write(&checked, &contents)?;
    Ok(checked)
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
        let command = iter::once(command.get_program().to_string_lossy()).chain(arguments);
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
