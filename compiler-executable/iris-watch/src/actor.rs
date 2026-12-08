//! The build actor: the build session, filesystem events, rebuilds, and requests.
//!
//! The actor handles one thing at a time. Reading files and rebuilding run on a blocking thread
//! that owns the session while it runs, so a signal can still stop the watcher meanwhile. A
//! request that arrives while filesystem events are waiting applies them first, so it is never
//! answered from a state the watcher already knows is out of date.
//!
//! Queries run on blocking threads against snapshots. Applying a change to the engine's inputs
//! cancels them at their next engine query and waits until they drop their snapshots.

use std::panic;
use std::path::PathBuf;
use std::time::Duration;

use iris_build::{
    BuildSession, BuildSessionConfig, InputChange, InputChanges, PreparedProject, RebuildOutcome,
    initialize_project,
};
use iris_progress::WatchOutcome;
use iris_watch_query::{BuildState, QueryContext, QueryFailure, WaitAnswer};
use iris_watch_server::QueryRequest;
use iris_watch_server::protocol::{Query, Response};
use notify::{Event, RecommendedWatcher, Watcher};
use tokio::sync::mpsc;
use tokio::task;
use tokio::time::{Instant, sleep_until};

use crate::filesystem::{Batch, SourceWatcher, is_access};
use crate::{WatchConfig, WatchFailure, report};

const ISOLATED_SAVE_QUIET_INTERVAL: Duration = Duration::from_millis(4);
const BURST_QUIET_INTERVAL: Duration = Duration::from_millis(100);

pub(crate) struct BuildActor {
    config: WatchConfig,
    root: PathBuf,
    /// `None` only while a blocking task owns the session.
    session: Option<BuildSession>,
    build: BuildState,
    initial: bool,
    /// Filesystem events that have not been applied yet.
    batch: Option<Batch>,
    /// Reading files failed, so the next batch walks every source glob again.
    needs_rescan: bool,
    /// The latest rebuild failed, so the next batch rebuilds even if nothing changed.
    needs_rebuild: bool,
    /// The inputs the next watch summary reports as changed.
    changed_inputs: Vec<InputChange>,
    filesystem: mpsc::UnboundedReceiver<notify::Result<Event>>,
    sources: SourceWatcher,
}

impl BuildActor {
    /// Starts watching the project's sources, then builds it.
    pub(crate) async fn start(
        project: PreparedProject,
        config: WatchConfig,
    ) -> Result<BuildActor, WatchFailure> {
        let root = project.root_directory().to_path_buf();
        let (sender, filesystem) = mpsc::unbounded_channel();
        let handler = move |event| {
            let _ = sender.send(event);
        };
        let watcher = RecommendedWatcher::new(handler, notify::Config::default())?;
        let source_roots = project.source_roots()?;
        let sources = SourceWatcher::start(watcher, &source_roots, project.output_directory())?;

        let started = Instant::now();
        let session_config = BuildSessionConfig {
            color: config.color,
            diagnostics: config.diagnostics,
            version: String::clone(&config.version),
        };
        let initialized = task::spawn_blocking(move || {
            let project = initialize_project(project)?;
            let mut session = BuildSession::new(project, session_config)?;
            let initial_inputs = session.take_initial_inputs();
            let changes = session.rescan()?;
            Ok::<_, WatchFailure>((session, initial_inputs, changes))
        });
        let (session, initial_inputs, mut changes) = join(initialized.await)?;
        let changed_inputs = if changes.inputs.is_empty() {
            initial_inputs
        } else {
            std::mem::take(&mut changes.inputs)
        };

        let mut actor = BuildActor {
            config,
            root,
            session: Some(session),
            build: BuildState::NoInputs,
            initial: true,
            batch: None,
            needs_rescan: false,
            needs_rebuild: false,
            changed_inputs,
            filesystem,
            sources,
        };
        actor.rebuild(started, &changes).await?;
        Ok(actor)
    }

    /// Handles filesystem events and requests until the server stops sending requests.
    pub(crate) async fn run(
        mut self,
        mut requests: mpsc::UnboundedReceiver<QueryRequest>,
    ) -> Result<(), WatchFailure> {
        loop {
            let deadline = self.batch.as_ref().map(|batch| batch.deadline);
            tokio::select! {
                Some(event) = self.filesystem.recv() => { self.add_event(event)?; },
                () = sleep_until(deadline.unwrap_or_else(Instant::now)), if deadline.is_some() => {
                    if !self.drain_events()? { self.synchronize(false).await?; }
                }
                request = requests.recv() => {
                    let Some(request) = request else { return Ok(()) };
                    self.drain_events()?;
                    if request.query == Query::Wait {
                        while !self.synchronize(true).await? {}
                        let answer = WaitAnswer { build: BuildState::clone(&self.build) };
                        let value = iris_watch_query::to_value(&answer);
                        let response = Response::Result { value };
                        let _ = request.reply.send(response);
                    } else {
                        let everything = matches!(request.query, Query::Refactor { .. });
                        if self.synchronize(everything).await? {
                            self.dispatch(request);
                        } else {
                            let _ = request.reply.send(Response::Cancelled);
                        }
                    }
                }
            }
        }
    }

    fn add_event(&mut self, event: notify::Result<Event>) -> Result<bool, WatchFailure> {
        let event = event?;
        if is_access(&event) {
            return Ok(false);
        }
        let Some(event) = self.sources.source_event(event) else {
            return Ok(false);
        };
        let now = Instant::now();
        let batch = self.batch.get_or_insert_with(|| Batch::new(now));
        batch.add(event);
        let burst = batch.paths.len() > 1 || batch.structural || batch.rescan || self.needs_rebuild;
        batch.deadline =
            now + if burst { BURST_QUIET_INTERVAL } else { ISOLATED_SAVE_QUIET_INTERVAL };
        Ok(true)
    }

    fn drain_events(&mut self) -> Result<bool, WatchFailure> {
        let mut changed = false;
        for _ in 0..self.filesystem.len() {
            let Ok(event) = self.filesystem.try_recv() else { break };
            changed |= self.add_event(event)?;
        }
        Ok(changed)
    }

    /// Applies filesystem events that have arrived, and rebuilds if the inputs changed. With
    /// `everything`, every source glob is walked again, which also finds changes whose events
    /// have not arrived yet.
    async fn synchronize(&mut self, everything: bool) -> Result<bool, WatchFailure> {
        let batch = self.batch.take();
        if !everything && batch.is_none() {
            return Ok(true);
        }
        let batch_rescan = batch.as_ref().is_some_and(|batch| batch.rescan);
        let paths = batch.map(|batch| batch.paths.into_iter().collect::<Vec<_>>());
        let paths = paths.unwrap_or_default();
        if !everything && !batch_rescan && paths.is_empty() && !self.needs_rebuild {
            return Ok(true);
        }
        if !self.sources.watch_unwatched_roots()? {
            let deadline = Instant::now() + BURST_QUIET_INTERVAL;
            let retry = self.batch.get_or_insert_with(|| Batch::new(deadline));
            retry.rescan = true;
        }

        let started = Instant::now();
        let rescan = everything || batch_rescan || self.needs_rescan;
        let changes =
            self.blocking(move |session| {
                if rescan { session.rescan() } else { session.synchronize_paths(&paths) }
            })
            .await;
        match changes {
            Ok(mut changes) => {
                self.needs_rescan = false;
                if !changes.is_empty() {
                    self.changed_inputs.append(&mut changes.inputs);
                    self.needs_rebuild = true;
                }
                if self.needs_rebuild {
                    return self.rebuild(started, &changes).await;
                }
                report::warnings(&changes);
            }
            Err(error) => {
                self.needs_rescan = true;
                self.needs_rebuild = true;
                if self.drain_events()? {
                    return Ok(false);
                }
                self.build = BuildState::Failed { message: error.to_string() };
                report::operational_failure(
                    &self.config,
                    &self.root,
                    &self.changed_inputs,
                    false,
                    started.elapsed(),
                    &error,
                );
            }
        }
        Ok(true)
    }

    async fn rebuild(
        &mut self,
        started: Instant,
        changes: &InputChanges,
    ) -> Result<bool, WatchFailure> {
        let draft = self.blocking(BuildSession::prepare_rebuild).await;
        self.needs_rebuild = true;
        if self.drain_events()? {
            return Ok(false);
        }
        let initial = std::mem::replace(&mut self.initial, false);
        self.changed_inputs.sort_by(|a, b| a.source_path.cmp(&b.source_path));
        self.changed_inputs.dedup_by(|later, earlier| {
            if later.source_path != earlier.source_path {
                return false;
            }
            earlier.module_name = later.module_name.take();
            true
        });
        report::warnings(changes);
        let outcome = self.blocking(move |session| session.commit_rebuild(draft)).await;
        let (build, summary) = match outcome {
            Ok(RebuildOutcome::Succeeded) => (BuildState::Succeeded, WatchOutcome::Succeeded),
            Ok(RebuildOutcome::Diagnostics) => (BuildState::Diagnostics, WatchOutcome::Diagnostics),
            Ok(RebuildOutcome::NoInputs) => (BuildState::NoInputs, WatchOutcome::Waiting),
            Err(error) => {
                report::operational_failure(
                    &self.config,
                    &self.root,
                    &self.changed_inputs,
                    initial,
                    started.elapsed(),
                    &error,
                );
                self.needs_rebuild = true;
                self.build = BuildState::Failed { message: error.to_string() };
                return Ok(true);
            }
        };
        self.needs_rebuild = false;
        let duration = started.elapsed();
        report::summary(&self.config, &self.root, &self.changed_inputs, initial, duration, summary);
        self.build = build;
        self.changed_inputs.clear();
        Ok(true)
    }

    fn dispatch(&self, request: QueryRequest) {
        let QueryRequest { query, reply } = request;
        let session = self
            .session
            .as_ref()
            .expect("invariant violated: the session is owned by a blocking task");
        let snapshot = session.snapshot();
        let context = QueryContext {
            engine: snapshot.engine,
            files: snapshot.files,
            build: BuildState::clone(&self.build),
            root: PathBuf::clone(&self.root),
        };
        task::spawn_blocking(move || {
            let answer = iris_watch_query::answer(&query, &context);
            // The snapshot must be dropped before answering, so that a change the client makes
            // next is not kept waiting for it.
            drop(context);
            let response = match answer {
                Ok(value) => Response::Result { value },
                Err(QueryFailure::Cancelled) => Response::Cancelled,
                Err(QueryFailure::Failed(message)) => Response::Error { message },
            };
            let _ = reply.send(response);
        });
    }

    /// Runs `action` on a blocking thread that owns the session until it returns.
    async fn blocking<T: Send + 'static>(
        &mut self,
        action: impl FnOnce(&mut BuildSession) -> T + Send + 'static,
    ) -> T {
        let mut session = self
            .session
            .take()
            .expect("invariant violated: the session is owned by a blocking task");
        let result = task::spawn_blocking(move || {
            let result = action(&mut session);
            (session, result)
        });
        let (session, result) = join(result.await);
        self.session = Some(session);
        result
    }
}

fn join<T>(result: Result<T, task::JoinError>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic::resume_unwind(error.into_panic()),
    }
}
