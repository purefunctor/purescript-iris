use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::error::Error;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;
use std::{env, fmt, io};

use building::QueryEngine;
use checking::error::ErrorCrumb;
use files::{FileId, Files};
use iris_diagnostics::{
    DiagnosticCollection, Severity, collect_diagnostics, format_rich_with_path,
};
use itertools::Itertools;
use line_index::LineIndex;
use process_control::{ChildExt, Control};
use url::Url;

pub type FixtureResult<T = ()> = Result<T, Box<dyn Error>>;

struct FixtureFailure(String);

impl fmt::Debug for FixtureFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl fmt::Display for FixtureFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for FixtureFailure {}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn fixture_folder(path: &Path) -> Result<&Path, io::Error> {
    path.parent().ok_or_else(|| {
        invalid_data(format!("invariant violated: fixture path has no parent: {}", path.display()))
    })
}

fn module_name(path: &Path) -> Result<String, io::Error> {
    path.file_stem().and_then(|name| name.to_str()).map(ToOwned::to_owned).ok_or_else(|| {
        invalid_data(format!(
            "invariant violated: fixture path has no valid module name: {}",
            path.display()
        ))
    })
}

fn snapshot_path(folder: &Path) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)
}

fn missing_module(path: &Path, module: &str) -> io::Error {
    invalid_data(format!(
        "invariant violated: fixture module {module} not found for path {}",
        path.display()
    ))
}

/// Checking errors without a declaration crumb are reported at the module header, away from the
/// declaration that caused them.
fn check_declaration_crumbs(engine: &QueryEngine, file_ids: &[FileId]) -> FixtureResult {
    for &file_id in file_ids {
        let checked = engine.checked(file_id)?;
        let unattributed = checked.errors.iter().find(|error| {
            !matches!(
                error.crumbs.first(),
                Some(
                    ErrorCrumb::TermDeclaration(_)
                        | ErrorCrumb::TypeDeclaration(_)
                        | ErrorCrumb::InstanceDeclaration(_)
                        | ErrorCrumb::DeriveDeclaration(_)
                )
            )
        });
        if let Some(error) = unattributed {
            let message = format!("checking error has no declaration crumb: {error:?}");
            return Err(invalid_data(message).into());
        }
    }
    Ok(())
}

const JAVASCRIPT_VERIFICATION_TIMEOUT: Duration = Duration::from_secs(30);

fn update_javascript_output() -> bool {
    matches!(env::var("INSTA_UPDATE").as_deref(), Ok("always" | "1" | "force"))
}

struct JavaScriptModules {
    modules: Vec<Arc<javascript::Module>>,
}

impl JavaScriptModules {
    fn write_to(&self, files: &Files, output: &Path) -> FixtureResult {
        if self.modules.iter().any(|module| module.requires_runtime()) {
            let runtime = output.join(javascript::runtime_filename());
            std::fs::write(runtime, javascript::runtime_source())?;
        }
        for module in &self.modules {
            let module_files = module.files();
            let output_path = output.join(module.filename());
            let output_parent = output_path.parent().expect("module filename has no parent");
            std::fs::create_dir_all(output_parent)?;
            std::fs::write(output_path, module_files.index_source())?;
            if let Some(source) = module_files.stylex_theme_source() {
                let output_path =
                    output.join(javascript::stylex_theme_module_filename(module.name()));
                std::fs::write(output_path, source)?;
            }
            if let Some(kind) = module_files.foreign_kind() {
                let source_url = Url::parse(&files.path(module.file_id()))?;
                let source_path = source_url.to_file_path().map_err(|()| {
                    invalid_data(format!(
                        "invariant violated: source URL is not a file: {source_url}"
                    ))
                })?;
                let foreign_path = source_path.with_extension(kind.extension());
                if !foreign_path.exists() {
                    continue;
                }
                let output_path =
                    output.join(javascript::foreign_module_filename(module.name(), kind));
                let output_parent = output_path.parent().expect("foreign filename has no parent");
                std::fs::create_dir_all(output_parent)?;
                std::fs::copy(&foreign_path, &output_path).map_err(|error| {
                    invalid_data(format!(
                        "failed to copy foreign module {} to {}: {error}",
                        foreign_path.display(),
                        output_path.display()
                    ))
                })?;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Optimized,
    Unoptimized,
}

impl Mode {
    pub fn javascript(
        self,
        engine: &QueryEngine,
        id: FileId,
    ) -> building::QueryResult<javascript::ModuleResult<Arc<javascript::Module>>> {
        match self {
            Mode::Optimized => engine.javascript(id),
            Mode::Unoptimized => engine.unoptimized_javascript(id),
        }
    }
}

fn both_modes<T>(run: impl Fn(Mode) -> FixtureResult<T>) -> FixtureResult<(T, T)> {
    let check = |mode| run(mode).map_err(|error| FixtureFailure(format!("{mode:?}: {error}")));
    Ok((check(Mode::Optimized)?, check(Mode::Unoptimized)?))
}

fn javascript_modules(
    engine: &QueryEngine,
    entry: FileId,
    mode: Mode,
) -> FixtureResult<Result<JavaScriptModules, (FileId, javascript::ModuleError)>> {
    let mut pending = vec![entry];
    let mut visited = HashSet::new();
    let mut modules = Vec::new();
    while let Some(file_id) = pending.pop() {
        if !visited.insert(file_id) {
            continue;
        }
        let module = match mode.javascript(engine, file_id)? {
            Ok(module) => module,
            Err(error) => return Ok(Err((file_id, error))),
        };
        pending.extend(module.dependencies().iter().copied());
        modules.push(module);
    }
    Ok(Ok(JavaScriptModules { modules }))
}

fn collect_output_files(
    root: &Path,
    directory: &Path,
    files: &mut BTreeMap<PathBuf, String>,
) -> io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_output_files(root, &path, files)?;
        } else {
            let relative = path.strip_prefix(root).map_err(|_| {
                invalid_data(format!("output path is outside its root: {}", path.display()))
            })?;
            let contents = std::fs::read_to_string(&path)?;
            let contents = contents.replace("\r\n", "\n");
            files.insert(relative.to_owned(), contents);
        }
    }
    Ok(())
}

fn output_files(root: &Path) -> io::Result<BTreeMap<PathBuf, String>> {
    let mut files = BTreeMap::new();
    if root.exists() {
        collect_output_files(root, root, &mut files)?;
    }
    Ok(files)
}

fn copy_output(source: &BTreeMap<PathBuf, String>, destination: &Path) -> io::Result<()> {
    if destination.exists() {
        std::fs::remove_dir_all(destination)?;
    }
    for (path, contents) in source {
        let destination = destination.join(path);
        let parent = destination
            .parent()
            .ok_or_else(|| invalid_data("output file has no parent directory"))?;
        std::fs::create_dir_all(parent)?;
        std::fs::write(destination, contents)?;
    }
    Ok(())
}

fn verify_output(expected: &Path, generated_files: &BTreeMap<PathBuf, String>) -> FixtureResult {
    if update_javascript_output() {
        copy_output(generated_files, expected)?;
        return Ok(());
    }

    let expected_files = output_files(expected)?;
    if &expected_files == generated_files {
        return Ok(());
    }

    let expected_paths = expected_files.keys().cloned();
    let expected_paths = expected_paths.collect::<BTreeSet<_>>();
    let generated_paths = generated_files.keys().cloned();
    let generated_paths = generated_paths.collect::<BTreeSet<_>>();
    let created =
        generated_paths.difference(&expected_paths).map(|path| path.display().to_string());
    let removed =
        expected_paths.difference(&generated_paths).map(|path| path.display().to_string());
    let changed = expected_paths
        .intersection(&generated_paths)
        .filter(|path| expected_files[*path] != generated_files[*path]);
    let changed = changed.map(|path| path.display().to_string());
    let changes = created
        .map(|path| format!("created {path}"))
        .chain(removed.map(|path| format!("removed {path}")))
        .chain(changed.map(|path| format!("changed {path}")));
    let changes = changes.collect_vec();
    let changes = changes.join("\n  ");
    let fixture_name = expected
        .parent()
        .and_then(|fixture| fixture.file_name())
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            invalid_data(format!("fixture output has no valid parent: {}", expected.display()))
        })?;
    let message = format!(
        "generated JavaScript differs from {}:\n  {changes}\nrun \
         `just t compiler {fixture_name}` to update fixture output",
        expected.display()
    );
    Err(FixtureFailure(message).into())
}

fn run_javascript(workspace: &Path, entry: &str, mode: Mode) -> FixtureResult<String> {
    std::fs::write(workspace.join("package.json"), "{\"type\":\"module\"}\n")?;
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    let run = |script: &str| {
        let mut node = Command::new("node");
        node.current_dir(workspace);
        if mode == Mode::Unoptimized {
            node.arg(tools.join("worker.mjs"));
        }
        run_program(node.arg(script), script)
    };
    let direct = run(entry)?;

    let mut bundle = Command::new("node");
    bundle.current_dir(workspace).arg(tools.join("bundle.mjs")).arg(entry);
    run_program(&mut bundle, "JavaScript bundling")?;

    for script in ["rolldown.mjs", "esbuild.mjs"] {
        let bundled = run(script)?;
        if bundled.stdout != direct.stdout {
            let message = format!(
                "{script} output differs from {entry}\n{entry}:\n{}\n{script}:\n{}",
                direct.stdout, bundled.stdout
            );
            return Err(FixtureFailure(message).into());
        }
    }

    Ok(direct.stdout)
}

pub fn compiler(path: &Path) -> FixtureResult {
    let folder = fixture_folder(path)?;
    let fixture = snapshot_path(folder);
    let file = module_name(path)?;
    let loaded = crate::load_fixture(folder)?;
    let Some(id) = loaded.engine.module_file(&file) else {
        return Err(missing_module(path, &file).into());
    };

    let checking_report = crate::generated::basic::report_checked(&loaded.engine, id);
    let semantic_report = crate::generated::semantic::report(&loaded.engine, id);
    let mut diagnostic_files = loaded.fixture_files.iter().copied().collect_vec();
    diagnostic_files.sort_by_key(|&id| loaded.files.path(id));
    check_declaration_crumbs(&loaded.engine, &diagnostic_files)?;
    let collected = collect_diagnostics(&loaded.engine, &diagnostic_files)?;
    let mut diagnostics_report = String::new();
    for collection in &collected {
        let source = Url::parse(&loaded.files.path(collection.file_id))?
            .to_file_path()
            .map_err(|()| invalid_data("fixture source URL is not a file"))?;
        let relative = source.strip_prefix(&fixture)?;
        let display_path = relative.to_string_lossy().replace('\\', "/");
        let line_index = LineIndex::new(&collection.content);
        diagnostics_report.push_str(&format_rich_with_path(
            collection.diagnostics(),
            &collection.content,
            &line_index,
            &display_path,
            false,
        ));
    }

    let (optimized, unoptimized) =
        both_modes(|mode| compiler_output(&loaded, id, &fixture, &file, &collected, mode))?;
    if optimized.stdout != unoptimized.stdout {
        let message = format!(
            "JavaScript stdout differs\noptimized:\n{}\nunoptimized:\n{}",
            optimized.stdout, unoptimized.stdout
        );
        return Err(FixtureFailure(message).into());
    }

    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(&fixture);
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| {
        insta::assert_snapshot!(format!("{file}.checking"), checking_report);
        insta::assert_snapshot!(format!("{file}.diagnostics"), diagnostics_report);
        insta::assert_snapshot!(format!("{file}.semantic"), semantic_report);
        insta::assert_snapshot!(format!("{file}.functional"), optimized.functional);
        insta::assert_snapshot!(format!("{file}.unoptimized.functional"), unoptimized.functional);
    });

    verify_output(&fixture.join("output"), &optimized.files)?;
    verify_output(&fixture.join("output-unoptimized"), &unoptimized.files)
}

struct CompilerOutput {
    functional: String,
    files: BTreeMap<PathBuf, String>,
    stdout: String,
}

fn compiler_output(
    loaded: &crate::LoadedFixture,
    id: FileId,
    fixture: &Path,
    file: &str,
    collected: &[DiagnosticCollection],
    mode: Mode,
) -> FixtureResult<CompilerOutput> {
    let input = match mode {
        Mode::Optimized => loaded.engine.optimized(id)?,
        Mode::Unoptimized => loaded.engine.unoptimized(id)?,
    };
    let functional = match input {
        Ok(input) => functional::pretty::render(&input.module),
        Err(_) => format!("Module {file} rejected; see {file}.diagnostics.snap"),
    };

    let generated = tempfile::tempdir()?;
    let output = generated.path().join("output");
    std::fs::create_dir(&output)?;
    let script = fixture.join("verify.mjs");
    let mut expected_paths = BTreeSet::new();
    match javascript_modules(&loaded.engine, id, mode)? {
        Ok(modules) => {
            modules.write_to(&loaded.files, &output)?;
            for module in &modules.modules {
                if !loaded.fixture_files.contains(&module.file_id()) {
                    continue;
                }
                let module_files = module.files();
                expected_paths.insert(PathBuf::from(module.filename()));
                if module_files.stylex_theme_source().is_some() {
                    expected_paths.insert(PathBuf::from(javascript::stylex_theme_module_filename(
                        module.name(),
                    )));
                }
                if let Some(kind) = module_files.foreign_kind() {
                    expected_paths.insert(PathBuf::from(javascript::foreign_module_filename(
                        module.name(),
                        kind,
                    )));
                }
            }
        }
        Err((failed_file, error)) => {
            let reported = collected.iter().any(|collection| {
                collection.file_id == failed_file
                    && collection
                        .diagnostics()
                        .iter()
                        .any(|diagnostic| diagnostic.severity == Severity::Error)
            });
            if !reported || script.exists() {
                return Err(error.into());
            }
        }
    }

    let stdout = if script.exists() {
        std::fs::copy(script, generated.path().join("verify.mjs"))?;
        run_javascript(generated.path(), "verify.mjs", mode)?
    } else {
        String::new()
    };

    let mut files = output_files(&output)?;
    files.retain(|path, _| expected_paths.contains(path));
    Ok(CompilerOutput { functional, files, stdout })
}

pub fn library(path: &Path) -> FixtureResult {
    let source_root =
        path.ancestors().find(|ancestor| ancestor.ends_with("src")).ok_or_else(|| {
            invalid_data(format!("library module is outside a src directory: {}", path.display()))
        })?;
    let package = fixture_folder(source_root)?;
    let module = path.strip_prefix(source_root)?.with_extension("");
    let module = module.iter().map(|component| component.to_string_lossy()).join(".");
    let loaded = crate::load_fixture(package)?;
    let Some(id) = loaded.engine.module_file(&module) else {
        return Err(missing_module(path, &module).into());
    };
    check_source_errors(&loaded.engine, &loaded.files, &loaded.fixture_files)?;

    let (optimized, unoptimized) = both_modes(|mode| Ok(mode.javascript(&loaded.engine, id)??))?;
    let package = snapshot_path(package);
    verify_library(&package.join("output"), &optimized)?;
    verify_library(&package.join("output-unoptimized"), &unoptimized)
}

fn verify_library(output: &Path, generated: &javascript::Module) -> FixtureResult {
    let module = generated.name();
    let filename = PathBuf::from(generated.filename());
    let source = generated.files().index_source();
    if update_javascript_output() {
        let destination = output.join(&filename);
        let parent = destination
            .parent()
            .ok_or_else(|| invalid_data("library output file has no parent directory"))?;
        std::fs::create_dir_all(parent)?;
        std::fs::write(destination, source)?;
        return Ok(());
    }
    let expected = std::fs::read_to_string(output.join(&filename)).unwrap_or_default();
    if expected.replace("\r\n", "\n") == source {
        return Ok(());
    }
    let message = format!(
        "generated JavaScript differs from {}\nrun `just t library {module}` to update library output",
        output.join(&filename).display()
    );
    Err(FixtureFailure(message).into())
}

pub fn lowering(path: &Path) -> FixtureResult {
    let folder = fixture_folder(path)?;
    let file = module_name(path)?;
    let loaded = crate::load_fixture(folder)?;
    let Some(id) = loaded.engine.module_file(&file) else {
        return Err(missing_module(path, &file).into());
    };

    let report = crate::generated::basic::report_lowered(&loaded.engine, id, &file);
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(snapshot_path(folder));
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| insta::assert_snapshot!(file, report));

    Ok(())
}

pub fn resolving(path: &Path) -> FixtureResult {
    let folder = fixture_folder(path)?;
    let file = module_name(path)?;
    let display_path = path.file_name().and_then(|name| name.to_str()).ok_or_else(|| {
        invalid_data(format!("invariant violated: invalid fixture file name: {}", path.display()))
    })?;
    let loaded = crate::load_fixture(folder)?;
    let Some(id) = loaded.engine.module_file(&file) else {
        return Err(missing_module(path, &file).into());
    };

    let report = crate::generated::basic::report_resolved(&loaded.engine, id, &file, display_path);
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(snapshot_path(folder));
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| insta::assert_snapshot!(file, report));

    Ok(())
}

pub fn docs(path: &Path) -> FixtureResult {
    let folder = fixture_folder(path)?;
    let file = module_name(path)?;
    let loaded = crate::load_fixture(folder)?;
    let snapshot_path = snapshot_path(folder);

    let report = crate::generated::docs::report(&loaded.engine, &loaded.files, &snapshot_path)?;
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(snapshot_path);
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| insta::assert_snapshot!(file, report));

    Ok(())
}

pub(crate) fn check_source_errors(
    engine: &QueryEngine,
    files: &Files,
    source_files: &HashSet<FileId>,
) -> FixtureResult {
    let mut source_files = source_files.iter().copied().collect_vec();
    source_files.sort_by_key(|&id| files.path(id));
    let mut errors = String::new();
    for collection in collect_diagnostics(engine, &source_files)? {
        let diagnostics = collection.diagnostics();
        if !diagnostics.iter().any(|diagnostic| diagnostic.severity == Severity::Error) {
            continue;
        }
        let line_index = LineIndex::new(&collection.content);
        let path = files.path(collection.file_id);
        errors.push_str(&format_rich_with_path(
            diagnostics,
            &collection.content,
            &line_index,
            &path,
            false,
        ));
    }
    if errors.is_empty() {
        return Ok(());
    }
    Err(FixtureFailure(format!("fixture has source errors:\n{errors}")).into())
}

pub fn sourcemap(path: &Path) -> FixtureResult {
    let folder = fixture_folder(path)?;
    let file = module_name(path)?;
    let loaded = crate::load_fixture(folder)?;
    let Some(id) = loaded.engine.module_file(&file) else {
        return Err(missing_module(path, &file).into());
    };
    check_source_errors(&loaded.engine, &loaded.files, &loaded.fixture_files)?;

    let (optimized, unoptimized) =
        both_modes(|mode| crate::generated::sourcemap::report(&loaded.engine, id, mode))?;
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(snapshot_path(folder));
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| {
        insta::assert_snapshot!(format!("{file}.unoptimized"), unoptimized);
        insta::assert_snapshot!(file, optimized);
    });

    Ok(())
}

pub fn lsp(path: &Path) -> FixtureResult {
    let folder = fixture_folder(path)?;
    let file = module_name(path)?;
    let loaded = crate::load_fixture(folder)?;
    let source_path = snapshot_path(folder).join(path.file_name().ok_or_else(|| {
        invalid_data(format!("fixture path has no file name: {}", path.display()))
    })?);
    let source_url = Url::from_file_path(&source_path).map_err(|()| {
        invalid_data(format!(
            "fixture path cannot be converted to a URL: {}",
            source_path.display()
        ))
    })?;
    let id = loaded.files.id(source_url.as_str()).ok_or_else(|| {
        invalid_data(format!("fixture source was not loaded: {}", source_path.display()))
    })?;

    let prim_directory = loaded.prim_directory.as_ref().expect("LSP fixtures materialize Prim");
    let report =
        crate::generated::lsp::report(&loaded.engine, &loaded.files, id, prim_directory.path());
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(snapshot_path(folder));
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| insta::assert_snapshot!(file, report));

    Ok(())
}

pub fn refactor_let_signatures(path: &Path) -> FixtureResult {
    refactor(path, |engine, id| {
        iris_analysis::refactor::let_signatures::add_let_signatures(engine, [id])
    })
}

pub fn refactor_stylex_class_name(path: &Path) -> FixtureResult {
    refactor(path, |engine, id| {
        iris_analysis::refactor::stylex_class_name::rewrite_stylex_class_names(engine, [id])
    })
}

fn refactor<Plan>(path: &Path, plan: Plan) -> FixtureResult
where
    Plan: FnOnce(
        &QueryEngine,
        FileId,
    )
        -> Result<iris_analysis::refactor::RefactorPlan, iris_analysis::AnalyzerError>,
{
    let folder = fixture_folder(path)?;
    let file = module_name(path)?;
    let loaded = crate::load_fixture(folder)?;
    let source_path = snapshot_path(folder).join(path.file_name().ok_or_else(|| {
        invalid_data(format!("fixture path has no file name: {}", path.display()))
    })?);
    let source_url = Url::from_file_path(&source_path).map_err(|()| {
        invalid_data(format!(
            "fixture path cannot be converted to a URL: {}",
            source_path.display()
        ))
    })?;
    let id = loaded.files.id(source_url.as_str()).ok_or_else(|| {
        invalid_data(format!("fixture source was not loaded: {}", source_path.display()))
    })?;

    let original = loaded.engine.content(id).map_err(|error| invalid_data(error.to_string()))?;
    let plan = plan(&loaded.engine, id).map_err(|error| invalid_data(error.to_string()))?;

    let mut report = String::new();
    if let Some(file_plan) = plan.files.first() {
        let modified = iris_analysis::refactor::apply_edits(&original, &file_plan.edits)
            .map_err(|error| invalid_data(error.to_string()))?;

        let diff = similar::TextDiff::from_lines(original.as_ref(), modified.as_str());
        let mut unified = diff.unified_diff();
        unified.context_radius(3);
        unified.header("a/Main.purs", "b/Main.purs");
        report.push_str(&unified.to_string());

        loaded.engine.set_content(id, modified);
        let error_counts = checking::count_frontend_errors(&loaded.engine, id)
            .map_err(|error| invalid_data(error.to_string()))?;
        if error_counts.has_errors() {
            return Err(invalid_data(format!(
                "refactored module failed re-check: {error_counts:?}"
            ))
            .into());
        }
    } else {
        report.push_str("No changes.\n");
    }

    if !plan.skipped.is_empty() {
        report.push_str("\nSkipped:\n");
        for entry in &plan.skipped {
            let before = &original[..entry.offset.min(original.len())];
            let line_start = before.rfind('\n').map_or(0, |index| index + 1);
            let line = before.matches('\n').count() + 1;
            let column = before[line_start..].chars().count() + 1;
            match &entry.detail {
                Some(detail) => {
                    report.push_str(&format!(
                        "Main.purs:{line}:{column}: {} ({}: {detail})\n",
                        entry.name,
                        entry.reason.as_str(),
                    ));
                }
                None => {
                    report.push_str(&format!(
                        "Main.purs:{line}:{column}: {} ({})\n",
                        entry.name,
                        entry.reason.as_str(),
                    ));
                }
            }
        }
    }

    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(snapshot_path(folder));
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| insta::assert_snapshot!(file, report));

    Ok(())
}

fn functional_modules(
    engine: &QueryEngine,
    entry: FileId,
    mode: Mode,
) -> FixtureResult<Vec<Arc<functional::tree::Module>>> {
    let mut pending = vec![entry];
    let mut visited = HashSet::new();
    let mut modules = Vec::new();
    while let Some(file_id) = pending.pop() {
        if !visited.insert(file_id) {
            continue;
        }
        let input = match mode {
            Mode::Optimized => engine.optimized(file_id)?,
            Mode::Unoptimized => engine.unoptimized(file_id)?,
        };
        let module = input
            .map(|input| input.module)
            .map_err(|error| FixtureFailure(format!("functional conversion failed: {error:?}")))?;
        pending.extend(module.dependencies.iter().rev().map(|dependency| dependency.file_id));
        modules.push(module);
    }
    Ok(modules)
}

struct ProgramOutput {
    stdout: String,
    stderr: String,
}

fn run_program(command: &mut Command, description: &str) -> FixtureResult<ProgramOutput> {
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    let mut child = command
        .stdout(Stdio::from(stdout.try_clone()?))
        .stderr(Stdio::from(stderr.try_clone()?))
        .spawn()
        .map_err(|error| FixtureFailure(format!("failed to start {description}: {error}")))?;
    let status = child
        .controlled()
        .time_limit(JAVASCRIPT_VERIFICATION_TIMEOUT)
        .terminate_for_timeout()
        .wait()?;
    stdout.rewind()?;
    stderr.rewind()?;
    let mut stdout_bytes = Vec::new();
    let mut stderr_bytes = Vec::new();
    stdout.read_to_end(&mut stdout_bytes)?;
    stderr.read_to_end(&mut stderr_bytes)?;
    let output = ProgramOutput {
        stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
    };
    let Some(status) = status else {
        return Err(FixtureFailure(format!("{description} timed out")).into());
    };
    if !status.success() {
        let message = format!(
            "{description} failed with {status}\nstdout:\n{}\nstderr:\n{}",
            output.stdout, output.stderr
        );
        return Err(FixtureFailure(message).into());
    }
    Ok(output)
}

fn native_configuration(
    loaded: &crate::LoadedFixture,
    fixture: &Path,
) -> FixtureResult<Result<native::ForeignConfiguration, String>> {
    let platform = native::Platform::host()
        .expect("invariant violated: native fixtures run only on Linux and macOS");
    let mut configuration = native::ForeignConfiguration::bundled(platform);

    let packages = loaded.packages.iter().map(|(root, files)| (root.as_path(), files));
    let packages = packages.chain(std::iter::once((fixture, &loaded.fixture_files)));
    for (root, files) in packages {
        let manifest = match std::fs::read_to_string(root.join("iris.toml")) {
            Ok(manifest) => manifest,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        };
        let name = root.file_name().map(|name| name.to_string_lossy()).unwrap_or_default();
        let defines = |module: &str| {
            loaded.engine.module_file(module).is_some_and(|file| files.contains(&file))
        };
        if let Err(error) = configuration.add_package(&name, root, &manifest, defines) {
            return Ok(Err(error.to_string()));
        }
    }

    Ok(Ok(configuration))
}

fn run_javascript_main(
    engine: &QueryEngine,
    files: &Files,
    entry: FileId,
    workspace: &Path,
    mode: Mode,
) -> FixtureResult<String> {
    let output = workspace.join("output");
    std::fs::create_dir_all(&output)?;
    let modules = match javascript_modules(engine, entry, mode)? {
        Ok(modules) => modules,
        Err((_, error)) => {
            return Err(FixtureFailure(format!("JavaScript conversion failed: {error:?}")).into());
        }
    };
    modules.write_to(files, &output)?;
    let script = "import { main } from \"./output/Main/index.js\";\nmain();\n";
    std::fs::write(workspace.join("run.mjs"), script)?;
    run_javascript(workspace, "run.mjs", mode)
}

pub fn native(path: &Path) -> FixtureResult {
    if cfg!(windows) {
        return Ok(());
    }

    let folder = fixture_folder(path)?;
    let fixture = snapshot_path(folder);
    let file = module_name(path)?;
    let loaded = crate::load_fixture(folder)?;
    let Some(id) = loaded.engine.module_file(&file) else {
        return Err(missing_module(path, &file).into());
    };
    check_source_errors(&loaded.engine, &loaded.files, &loaded.fixture_files)?;
    let (optimized, unoptimized) = both_modes(|mode| native_output(&loaded, id, &fixture, mode))?;
    if optimized.result != unoptimized.result {
        let message = format!(
            "native results differ\noptimized: {:?}\nunoptimized: {:?}",
            optimized.result, unoptimized.result
        );
        return Err(FixtureFailure(message).into());
    }

    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(&fixture);
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);
    settings.bind(|| {
        insta::assert_snapshot!(format!("{file}.native"), optimized.report);
        insta::assert_snapshot!(format!("{file}.unoptimized.native"), unoptimized.report);
    });
    Ok(())
}

struct NativeOutput {
    report: String,
    result: Result<String, String>,
}

fn native_output(
    loaded: &crate::LoadedFixture,
    id: FileId,
    fixture: &Path,
    mode: Mode,
) -> FixtureResult<NativeOutput> {
    let rejected = |message: String| {
        let message = message.replace(&format!("{}/", fixture.display()), "");
        NativeOutput { report: format!("-- error\n{message}\n"), result: Err(message) }
    };
    let modules = functional_modules(&loaded.engine, id, mode)?;
    let configuration = match native_configuration(loaded, fixture)? {
        Ok(configuration) => configuration,
        Err(message) => return Ok(rejected(message)),
    };
    let program = match native::lower(&modules, id, &configuration) {
        Ok(program) => program,
        Err(error @ native::NativeError::InvalidConsumes { .. }) => {
            return Ok(rejected(error.to_string()));
        }
        Err(error) => {
            return Err(FixtureFailure(error.to_string()).into());
        }
    };
    let llvm = native::emit(&program);

    let workspace = tempfile::tempdir()?;
    let executable = workspace.path().join("program");
    let compiler = env::var_os("IRIS_CLANG").unwrap_or_else(|| "clang".into());
    let platform = native::Platform::host()
        .expect("invariant violated: native fixtures run only on Linux and macOS");
    let toolchain = native::Toolchain { compiler, platform };
    let units = native::foreign_units(&program, &modules, &configuration);
    toolchain
        .build_executable(&llvm, &units, &workspace.path().join("build"), &executable)
        .map_err(|error| FixtureFailure(error.to_string()))?;
    let stack_limit = fixture.join("stack-kilobytes");
    let mut command = if stack_limit.exists() {
        let kilobytes = std::fs::read_to_string(&stack_limit)?;
        let mut command = Command::new("/bin/sh");
        command.arg("-c").arg(format!("ulimit -s {} && exec \"$0\"", kilobytes.trim()));
        command.arg(&executable);
        command
    } else {
        Command::new(&executable)
    };
    command.env_clear().env("IRIS_STATISTICS", "1");
    let native_output = run_program(&mut command, "the native program")?;
    if !native_output.stderr.contains(" live_bytes=0 ") {
        let message = format!("the native program leaked memory\n{}", native_output.stderr);
        return Err(FixtureFailure(message).into());
    }
    let javascript_stdout =
        run_javascript_main(&loaded.engine, &loaded.files, id, workspace.path(), mode)?;
    if native_output.stdout != javascript_stdout {
        let message = format!(
            "native output differs from JavaScript\nnative:\n{}\nJavaScript:\n{}\nprogram:\n{}",
            native_output.stdout,
            javascript_stdout,
            native::pretty::render_program(&program)
        );
        return Err(FixtureFailure(message).into());
    }

    let report = format!(
        "{}\n-- stdout\n{}\n-- statistics\n{}",
        native::pretty::render_program(&program),
        native_output.stdout,
        native_output.stderr
    );
    Ok(NativeOutput { report, result: Ok(native_output.stdout) })
}
