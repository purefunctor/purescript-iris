use std::fmt::Write;
use std::hint::black_box;
use std::sync::{Arc, Mutex, OnceLock};

use building::{QueryEngine, prim};
use files::{FileId, Files};
use tests_compatibility::load_pinned_core_sources;

const EDITED_MODULE: &str = "Data.Maybe";
const BODY_EDIT_ORIGINAL: &str = "fromMaybe a = maybe a identity";
const BODY_EDIT_REPLACEMENT: &str = "fromMaybe a = maybe a (\\x -> x)";

fn main() {
    divan::main();
}

fn core_sources() -> &'static [(String, String)] {
    static SOURCES: OnceLock<Arc<[(String, String)]>> = OnceLock::new();
    SOURCES.get_or_init(load_pinned_core_sources).as_ref()
}

#[derive(Clone, Copy)]
#[repr(u8)]
enum Query {
    Parsed = 0,
    Stabilized = 1,
    Indexed = 2,
    Resolved = 3,
    Lowered = 4,
    Grouped = 5,
    Bracketed = 6,
    Sectioned = 7,
    Checked = 8,
    Functional = 9,
    JavaScript = 10,
    SourceMap = 11,
    Documented = 12,
}

impl Query {
    const ALL: [Query; 13] = [
        Query::Parsed,
        Query::Stabilized,
        Query::Indexed,
        Query::Resolved,
        Query::Lowered,
        Query::Grouped,
        Query::Bracketed,
        Query::Sectioned,
        Query::Checked,
        Query::Functional,
        Query::JavaScript,
        Query::SourceMap,
        Query::Documented,
    ];

    const PARSE: [Query; 2] = [Query::Parsed, Query::Stabilized];

    const LOWER: [Query; 6] = [
        Query::Indexed,
        Query::Resolved,
        Query::Lowered,
        Query::Grouped,
        Query::Bracketed,
        Query::Sectioned,
    ];

    const CODEGEN: [Query; 3] = [Query::Functional, Query::JavaScript, Query::SourceMap];

    const fn bit(self) -> u16 {
        1 << (self as u8)
    }

    const fn mask(queries: &[Query]) -> u16 {
        let mut mask = 0;
        let mut index = 0;
        while index < queries.len() {
            mask |= queries[index].bit();
            index += 1;
        }
        mask
    }

    fn execute(self, engine: &QueryEngine, id: FileId) {
        match self {
            Query::Parsed => drop(black_box(engine.parsed(id))),
            Query::Stabilized => drop(black_box(engine.stabilized(id))),
            Query::Indexed => drop(black_box(engine.indexed(id))),
            Query::Resolved => drop(black_box(engine.resolved(id))),
            Query::Lowered => drop(black_box(engine.lowered(id))),
            Query::Grouped => drop(black_box(engine.grouped(id))),
            Query::Bracketed => drop(black_box(engine.bracketed(id))),
            Query::Sectioned => drop(black_box(engine.sectioned(id))),
            Query::Checked => drop(black_box(engine.checked(id))),
            Query::Functional => drop(black_box(engine.functional(id))),
            Query::JavaScript => drop(black_box(engine.javascript(id))),
            Query::SourceMap => drop(black_box(engine.source_map(id))),
            Query::Documented => drop(black_box(engine.documented(id))),
        }
    }
}

struct Workspace {
    engine: QueryEngine,
    files: Vec<FileId>,
}

impl Workspace {
    fn from_sources(sources: &[(String, String)]) -> Workspace {
        let mut engine = QueryEngine::default();
        let mut files = Files::default();
        prim::configure(&mut engine, &mut files);

        let mut file_ids = files.iter_id().collect::<Vec<_>>();
        file_ids.sort();
        for (uri, content) in sources {
            let id = files.insert(uri.as_str(), content.as_str());
            engine.set_content(id, content.as_str());
            file_ids.push(id);
        }

        Workspace { engine, files: file_ids }
    }

    fn run_queries(&self, queries: &[Query]) {
        for &query in queries {
            for &id in &self.files {
                query.execute(&self.engine, id);
            }
            if matches!(query, Query::Parsed) {
                self.register_module_names();
            }
        }
    }

    fn register_module_names(&self) {
        for &id in &self.files {
            if let Ok(content) = self.engine.content(id)
                && let Ok((parsed, _)) = self.engine.parsed(id)
                && let Some(module_name) = parsed.module_name(&content)
            {
                self.engine.insert_module_file(module_name.as_ref(), id);
            }
        }
    }

    fn prepared(sources: &[(String, String)], warmup: &[Query]) -> Workspace {
        let workspace = Workspace::from_sources(sources);
        workspace.run_queries(warmup);
        workspace
    }
}

struct StagedWorkspace {
    workspace: Workspace,
    completed: u16,
}

static CORE_STASH: Mutex<Option<StagedWorkspace>> = Mutex::new(None);

struct BorrowedCore {
    staged: Option<StagedWorkspace>,
}

impl BorrowedCore {
    fn take(warmup: &[Query], measured: &[Query]) -> BorrowedCore {
        let required = Query::mask(warmup);
        let forbidden = Query::mask(measured);

        let reusable = {
            let mut guard = CORE_STASH.lock().unwrap();
            match guard.as_ref() {
                Some(staged)
                    if (staged.completed & required) == required
                        && (staged.completed & forbidden) == 0 =>
                {
                    guard.take()
                }
                _ => {
                    guard.take();
                    None
                }
            }
        };

        let staged = reusable.unwrap_or_else(|| {
            let workspace = Workspace::prepared(core_sources(), warmup);
            StagedWorkspace { workspace, completed: required }
        });

        BorrowedCore { staged: Some(staged) }
    }

    fn run_queries(&mut self, queries: &[Query]) {
        let staged = self.staged.as_mut().expect("workspace present during benchmark");
        staged.workspace.run_queries(queries);
        staged.completed |= Query::mask(queries);
    }
}

impl Drop for BorrowedCore {
    fn drop(&mut self) {
        if let Some(staged) = self.staged.take() {
            *CORE_STASH.lock().unwrap() = Some(staged);
        }
    }
}

struct IncrementalCase {
    staged: Option<StagedWorkspace>,
    file: FileId,
    original: Arc<str>,
    edited: Arc<str>,
}

impl IncrementalCase {
    fn take(transform: impl FnOnce(&str) -> String) -> IncrementalCase {
        let all = Query::mask(&Query::ALL);
        let reusable = {
            let mut guard = CORE_STASH.lock().unwrap();
            match guard.as_ref() {
                Some(staged) if staged.completed == all => guard.take(),
                _ => {
                    guard.take();
                    None
                }
            }
        };

        let staged = reusable.unwrap_or_else(|| {
            let workspace = Workspace::prepared(core_sources(), &Query::ALL);
            StagedWorkspace { workspace, completed: all }
        });

        let file = staged
            .workspace
            .engine
            .module_file(EDITED_MODULE)
            .unwrap_or_else(|| panic!("corpus does not contain {EDITED_MODULE}"));
        let original = staged
            .workspace
            .engine
            .content(file)
            .unwrap_or_else(|error| panic!("failed to read {EDITED_MODULE}: {error:?}"));
        let edited = Arc::from(transform(&original));

        IncrementalCase { staged: Some(staged), file, original, edited }
    }

    fn run(&mut self) {
        let staged = self.staged.as_mut().expect("workspace present during benchmark");
        staged.workspace.engine.set_content(self.file, Arc::clone(&self.edited));
        staged.workspace.run_queries(&Query::ALL);
    }
}

impl Drop for IncrementalCase {
    fn drop(&mut self) {
        if let Some(staged) = self.staged.take() {
            staged.workspace.engine.set_content(self.file, Arc::clone(&self.original));
            staged.workspace.run_queries(&Query::ALL);
            *CORE_STASH.lock().unwrap() = Some(staged);
        }
    }
}

fn nested_synonyms_sources() -> Vec<(String, String)> {
    let mut source = String::from(
        "module Bench.NestedSynonyms where\n\n\
         type Box a = { left :: a, right :: a }\n\
         type S0 a b = { first :: a, second :: b }\n",
    );
    for depth in 1..=20 {
        let prev = depth - 1;
        writeln!(source, "type S{depth} a b = S{prev} (Box b) (Box a)").unwrap();
    }
    for index in 0..24 {
        writeln!(source, "\nf{index} :: S20 Int String -> S20 Int String").unwrap();
        writeln!(source, "f{index} x = x").unwrap();
    }
    vec![("Bench.NestedSynonyms.purs".to_string(), source)]
}

fn row_unions_sources() -> Vec<(String, String)> {
    let mut source = String::from(
        "module Bench.RowUnions where\n\n\
         import Prim.Row (class Union)\n\n\
         data RowProxy (r :: Row Type) = RowProxy\n\n\
         merge :: forall l r u. Union l r u => RowProxy l -> RowProxy r -> RowProxy u\n\
         merge _ _ = RowProxy\n\n",
    );

    let write_row = |out: &mut String, prefix: &str, count: usize| {
        out.push('(');
        for i in 0..count {
            if i > 0 {
                out.push_str(", ");
            }
            write!(out, "{prefix}{i:02} :: Int").unwrap();
        }
        out.push(')');
    };

    for case in 0..16 {
        let count = 24;
        write!(source, "left{case} :: RowProxy ").unwrap();
        write_row(&mut source, "a", count);
        writeln!(source, "\nleft{case} = RowProxy\n").unwrap();

        write!(source, "right{case} :: RowProxy ").unwrap();
        write_row(&mut source, "b", count);
        writeln!(source, "\nright{case} = RowProxy\n").unwrap();

        write!(source, "merged{case} :: RowProxy (").unwrap();
        for i in 0..count {
            if i > 0 {
                source.push_str(", ");
            }
            write!(source, "a{i:02} :: Int").unwrap();
        }
        for i in 0..count {
            write!(source, ", b{i:02} :: Int").unwrap();
        }
        writeln!(source, ")").unwrap();
        writeln!(source, "merged{case} = merge left{case} right{case}\n").unwrap();
    }

    vec![("Bench.RowUnions.purs".to_string(), source)]
}

mod core_build {
    use super::{BorrowedCore, Query};

    #[divan::bench(sample_count = 3)]
    fn full(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| BorrowedCore::take(&[], &Query::ALL))
            .bench_local_refs(|core| core.run_queries(&Query::ALL));
    }
}

mod core_stages {
    use super::{BorrowedCore, Query};

    #[divan::bench(sample_count = 3)]
    fn parse(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| BorrowedCore::take(&[], &Query::PARSE))
            .bench_local_refs(|core| core.run_queries(&Query::PARSE));
    }

    #[divan::bench(sample_count = 3)]
    fn lower(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| BorrowedCore::take(&Query::PARSE, &Query::LOWER))
            .bench_local_refs(|core| core.run_queries(&Query::LOWER));
    }

    #[divan::bench(sample_count = 3)]
    fn check(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| BorrowedCore::take(&Query::ALL[..8], &[Query::Checked]))
            .bench_local_refs(|core| core.run_queries(&[Query::Checked]));
    }

    #[divan::bench(sample_count = 3)]
    fn codegen(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| BorrowedCore::take(&Query::ALL[..9], &Query::CODEGEN))
            .bench_local_refs(|core| core.run_queries(&Query::CODEGEN));
    }

    #[divan::bench(sample_count = 3)]
    fn document(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| BorrowedCore::take(&Query::ALL[..3], &[Query::Documented]))
            .bench_local_refs(|core| core.run_queries(&[Query::Documented]));
    }
}

mod core_incremental {
    use super::{BODY_EDIT_ORIGINAL, BODY_EDIT_REPLACEMENT, EDITED_MODULE, IncrementalCase};

    #[divan::bench(sample_count = 3)]
    fn edit_comment(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| IncrementalCase::take(|original| format!("{original}\n-- edited\n")))
            .bench_local_refs(IncrementalCase::run);
    }

    #[divan::bench(sample_count = 3)]
    fn edit_body(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                IncrementalCase::take(|original| {
                    assert!(
                        original.contains(BODY_EDIT_ORIGINAL),
                        "{EDITED_MODULE} does not contain `{BODY_EDIT_ORIGINAL}`"
                    );
                    original.replacen(BODY_EDIT_ORIGINAL, BODY_EDIT_REPLACEMENT, 1)
                })
            })
            .bench_local_refs(IncrementalCase::run);
    }

    #[divan::bench(sample_count = 3)]
    fn edit_interface(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                IncrementalCase::take(|original| {
                    format!("{original}\nirisPerformanceEdit :: Int\nirisPerformanceEdit = 0\n")
                })
            })
            .bench_local_refs(IncrementalCase::run);
    }
}

mod formatter {
    use std::path::Path;

    use formatting::{Config, format_with_config};

    use super::{black_box, core_sources};

    #[divan::bench(sample_count = 5)]
    fn data_array(bencher: divan::Bencher) {
        let (_, source) = core_sources()
            .iter()
            .find(|(path, _)| Path::new(path).ends_with("src/Data/Array.purs"))
            .expect("pinned core includes Data.Array");
        let config = Config::default();
        bencher.bench_local(|| format_with_config(black_box(source), &config).unwrap());
    }

    #[divan::bench(sample_count = 5)]
    fn nested_calls(bencher: divan::Bencher) {
        let source =
            format!("module Bench where\n\nvalue = {}1{}\n", "f (".repeat(256), ")".repeat(256));
        let config = Config::default();
        bencher.bench_local(|| format_with_config(black_box(&source), &config).unwrap());
    }
}

mod stress {
    use super::{Query, Workspace, nested_synonyms_sources, row_unions_sources};

    #[divan::bench(sample_count = 5)]
    fn nested_synonyms(bencher: divan::Bencher) {
        let sources = nested_synonyms_sources();
        bencher
            .with_inputs(|| Workspace::prepared(&sources, &Query::ALL[..8]))
            .bench_local_refs(|workspace| workspace.run_queries(&[Query::Checked]));
    }

    #[divan::bench(sample_count = 5)]
    fn row_unions(bencher: divan::Bencher) {
        let sources = row_unions_sources();
        bencher
            .with_inputs(|| Workspace::prepared(&sources, &Query::ALL[..8]))
            .bench_local_refs(|workspace| workspace.run_queries(&[Query::Checked]));
    }
}
