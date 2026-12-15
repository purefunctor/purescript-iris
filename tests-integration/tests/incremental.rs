use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use building::QueryEngine;
use files::FileId;
use iris_diagnostics::{collect_diagnostics, format_rich_with_path};
use line_index::LineIndex;
use tests_integration::load_fixture;

fn diagnostics(engine: &QueryEngine, id: FileId, name: &str) -> datatest_stable::Result<String> {
    let mut report = String::new();
    for collection in collect_diagnostics(engine, &[id])? {
        report.push_str(&format_rich_with_path(
            collection.diagnostics(),
            &collection.content,
            &LineIndex::new(&collection.content),
            &format!("{name}.purs"),
            false,
        ));
    }
    Ok(report)
}

fn incremental(path: &Path) -> datatest_stable::Result<()> {
    let fixture = path.parent().unwrap();
    let sources = tempfile::tempdir()?;
    let mut steps = BTreeMap::<String, Vec<(String, PathBuf)>>::new();
    steps.insert("Main".to_owned(), Vec::new());

    for entry in fs::read_dir(fixture)? {
        let source = entry?.path();
        if source.extension().is_none_or(|extension| extension != "purs") {
            continue;
        }

        let stem = source.file_stem().and_then(|stem| stem.to_str()).ok_or("Invalid file name")?;
        if let Some((name, number)) = stem.rsplit_once('.')
            && number.len() == 3
            && number.bytes().all(|byte| byte.is_ascii_digit())
        {
            let files = steps.entry(format!("Main.{number}")).or_default();
            files.push((name.to_owned(), source));
        } else {
            fs::copy(&source, sources.path().join(source.file_name().unwrap()))?;
        }
    }

    assert!(steps.len() > 1, "Expected edits in {}", fixture.display());

    let loaded = load_fixture(sources.path())?;
    let mut modules = BTreeMap::new();
    let mut previous = BTreeMap::new();

    for &id in &loaded.fixture_files {
        let content = loaded.files.content(id);
        let (parsed, _) = loaded.engine.parsed(id)?;
        let name = parsed.module_name(&content).ok_or("Missing module name")?;
        modules.insert(name.to_string(), id);
    }

    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(fixture.canonicalize()?);
    settings.set_prepend_module_to_snapshot(false);
    settings.set_omit_expression(true);

    for (snapshot, files) in steps {
        for (name, source) in files {
            let id = modules.get(&name).ok_or_else(|| format!("Unknown fixture module: {name}"))?;
            let content = fs::read_to_string(&source)?.replace("\r\n", "\n");
            fs::write(sources.path().join(format!("{name}.purs")), &content)?;
            loaded.engine.set_content(*id, content);
        }

        let clean = load_fixture(sources.path())?;
        let report = step_report(&loaded.engine, &clean.engine, &modules, &mut previous)?;
        settings.bind(|| insta::assert_snapshot!(snapshot, report));
    }

    Ok(())
}

fn step_report(
    engine: &QueryEngine,
    clean: &QueryEngine,
    modules: &BTreeMap<String, FileId>,
    previous: &mut BTreeMap<FileId, Arc<javascript::Module>>,
) -> datatest_stable::Result<String> {
    let mut report = String::new();

    for (name, &id) in modules {
        let clean_id = clean.module_file(name).ok_or_else(|| format!("Missing module: {name}"))?;
        let errors = diagnostics(engine, id, name)?;
        assert_eq!(errors, diagnostics(clean, clean_id, name)?, "{name}");
        report.push_str(&errors);

        let current = engine.javascript(id)?;
        let rebuilt = clean.javascript(clean_id)?;
        let module = match (current, rebuilt) {
            (Ok(module), Ok(expected)) => {
                assert_eq!(module.requires_runtime(), expected.requires_runtime(), "{name}");
                assert_eq!(
                    module.files().index_source(),
                    expected.files().index_source(),
                    "{name}"
                );
                module
            }
            (Err(_), Err(_)) => {
                previous.remove(&id);
                report.push_str(&format!("{name}: rejected\n"));
                continue;
            }
            _ => panic!("Incremental and clean builds disagree on {name}"),
        };

        if previous.get(&id).is_some_and(|old| Arc::ptr_eq(old, &module)) {
            report.push_str(&format!("{name}: reused\n"));
            continue;
        }

        let runtime = if module.requires_runtime() { " with runtime" } else { "" };
        report.push_str(&format!("{name}: generated{runtime}\n"));
        report.push_str(module.files().index_source());
        previous.insert(id, module);
    }

    Ok(report)
}

datatest_stable::harness! {
    { test = incremental, root = "fixtures/incremental", pattern = r".*/Main\.purs$" },
}
