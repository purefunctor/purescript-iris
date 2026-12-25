//! Workspace preparation: Spago fetch, initial build, progress messages, and retry.
//!
//! Each preparation attempt discovers the Spago workspace, runs `spago fetch` in its root unless
//! the fetch stamp is current, then runs the `iris-build` discovery and initial compilation.
//! Attempts run as background tasks and report completion to the workspace actor.

use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;

use iris_build::compile::CompileError;
use iris_build::events::{BuildEvent, BuildEventSink};
use iris_build::{FetchStamp, PackagesError, Workspace, WorkspaceError};
use iris_lsp_server::{WorkspaceEvent, WorkspaceEventSender};
use iris_spago::{SpagoCommand, SpagoError};
use parking_lot::Mutex;
use thiserror::Error;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::sync::{mpsc, watch};
use tokio::task;

use crate::discovery::build_prepared_workspace;
use crate::process::ProcessTree;
use crate::service::Background;
use crate::state::PreparedWorkspace;

const TITLE: &str = "Preparing Iris workspace";
const DISCOVERING: &str = "Discovering Spago workspace";
const FETCHING: &str = "Fetching dependencies with spago fetch";
const COMPILING: &str = "Discovering packages and preparing compilation";
pub(crate) const FINISHED: &str = "Workspace preparation finished";
pub(crate) const FAILED: &str = "Workspace preparation failed";
pub(crate) const CANCELLED: &str = "Workspace preparation cancelled";

#[derive(Error, Debug)]
pub(crate) enum PreparationError {
    #[error("CompileError: {0}")]
    CompileError(#[from] CompileError),
    #[error("Iris workspace preparation was cancelled")]
    Cancelled,
    #[error("WorkspaceError: {0}")]
    WorkspaceError(#[from] WorkspaceError),
    #[error("PackagesError: {0}")]
    PackagesError(#[from] PackagesError),
    #[error("SpagoError: {0}")]
    SpagoError(#[from] SpagoError),
    #[error("IoError: {0}")]
    IoError(#[from] io::Error),
    #[error("JoinError: {0}")]
    JoinError(#[from] task::JoinError),
}

pub(crate) struct Preparation {
    events: WorkspaceEventSender,
    background: mpsc::UnboundedSender<Background>,
    prepare: Prepare,
}

/// Runs one preparation attempt: [`prepare`], or a stand-in whose outcome a test controls.
pub(crate) type Prepare =
    fn(
        PathBuf,
        watch::Receiver<bool>,
        ProgressSink,
    ) -> Pin<Box<dyn Future<Output = Result<PreparedWorkspace, PreparationError>> + Send>>;

pub(crate) struct Attempt {
    cancel: watch::Sender<bool>,
    task: task::JoinHandle<()>,
}

impl Preparation {
    pub(crate) fn new(
        events: WorkspaceEventSender,
        background: mpsc::UnboundedSender<Background>,
    ) -> Preparation {
        Preparation::with_prepare(events, background, |root, cancel, progress| {
            Box::pin(prepare(root, cancel, progress))
        })
    }

    pub(crate) fn with_prepare(
        events: WorkspaceEventSender,
        background: mpsc::UnboundedSender<Background>,
        prepare: Prepare,
    ) -> Preparation {
        Preparation { events, background, prepare }
    }

    pub(crate) fn start(&self, root: PathBuf) -> Attempt {
        tracing::info!("Preparing the Spago workspace at {}.", root.display());
        let (cancel, cancelled) = watch::channel(false);
        self.events.send(WorkspaceEvent::PreparationStarted {
            title: TITLE.to_string(),
            message: DISCOVERING.to_string(),
        });
        let events = WorkspaceEventSender::clone(&self.events);
        let background = mpsc::UnboundedSender::clone(&self.background);
        let prepare = self.prepare;
        let task = task::spawn(async move {
            let progress = ProgressSink::new(events);
            let result = prepare(root, cancelled, progress).await.map(Box::new);
            let _ = background.send(Background::PreparationFinished { result });
        });
        Attempt { cancel, task }
    }

    pub(crate) fn ended(&self, message: &str) {
        self.events.send(WorkspaceEvent::PreparationEnded { message: message.to_string() });
    }
}

impl Attempt {
    pub(crate) fn cancel(&self) {
        let _ = self.cancel.send(true);
    }

    pub(crate) fn stop(self) -> task::JoinHandle<()> {
        self.cancel();
        self.task
    }
}

async fn prepare(
    root: PathBuf,
    mut cancel: watch::Receiver<bool>,
    progress: ProgressSink,
) -> Result<PreparedWorkspace, PreparationError> {
    let client_root = PathBuf::clone(&root);
    let (workspace, fetched) = task::spawn_blocking(move || {
        let workspace = Workspace::discover(&root, None)?;
        let fetched = FetchStamp::of(&workspace).is_ok_and(|stamp| stamp.is_current());
        Ok::<_, WorkspaceError>((workspace, fetched))
    })
    .await??;
    if *cancel.borrow() {
        return Err(PreparationError::Cancelled);
    }
    if !fetched {
        progress.report(FETCHING);
        let spago = SpagoCommand::new(&workspace.root)?;
        fetch(&spago, workspace.selected.as_deref(), &mut cancel).await?;
    }
    if *cancel.borrow() {
        return Err(PreparationError::Cancelled);
    }
    progress.report(COMPILING);
    let prepared = task::spawn_blocking(move || {
        if *cancel.borrow() {
            return Err(PreparationError::Cancelled);
        }
        if !fetched {
            let recorded = FetchStamp::of(&workspace).and_then(|stamp| stamp.record());
            if let Err(error) = recorded {
                tracing::warn!("Failed to record the Spago fetch stamp: {error}");
            }
        }
        build_prepared_workspace(workspace, client_root, &progress)
    })
    .await??;
    Ok(prepared)
}

/// Runs `spago fetch` in the discovered workspace root.
///
/// Both output streams are drained concurrently so a chatty Spago cannot fill a pipe, and so its
/// output can never reach the LSP protocol stream. On cancellation the process tree is killed,
/// reaped, and drained before returning.
async fn fetch(
    spago: &SpagoCommand,
    selected: Option<&str>,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(), PreparationError> {
    let mut process =
        ProcessTree::spawn(spago.fetch_command(selected)).map_err(SpagoError::Execute)?;

    let stdout = task::spawn(drain(process.take_standard_output()));
    let stderr = task::spawn(drain(process.take_standard_error()));

    let status = loop {
        tokio::select! {
            status = process.wait() => break status,
            changed = cancel.changed() => {
                if changed.is_err() || *cancel.borrow() {
                    terminate(&mut process).await;
                    let _ = await_drains(stdout, stderr).await;
                    return Err(PreparationError::Cancelled);
                }
            }
        }
    };
    let status = match status {
        Ok(status) => status,
        Err(error) => {
            terminate(&mut process).await;
            let _ = await_drains(stdout, stderr).await;
            return Err(SpagoError::Execute(error).into());
        }
    };
    let mut drains = Box::pin(await_drains(stdout, stderr));
    let (_, stderr) = loop {
        tokio::select! {
            output = &mut drains => break output?,
            changed = cancel.changed() => {
                if changed.is_err() || *cancel.borrow() {
                    terminate(&mut process).await;
                    let _ = drains.await;
                    return Err(PreparationError::Cancelled);
                }
            }
        }
    };
    if status.success() {
        return Ok(());
    }
    Err(SpagoError::failed("fetch", status, &stderr).into())
}

async fn terminate(process: &mut ProcessTree) {
    if let Err(error) = process.terminate().await {
        tracing::warn!("Failed to terminate Spago process tree: {error}");
    }
}

async fn await_drains(
    stdout: task::JoinHandle<io::Result<Vec<u8>>>,
    stderr: task::JoinHandle<io::Result<Vec<u8>>>,
) -> Result<(Vec<u8>, Vec<u8>), PreparationError> {
    let (stdout, stderr) = tokio::join!(stdout, stderr);
    Ok((stdout??, stderr??))
}

async fn drain<R>(pipe: Option<R>) -> io::Result<Vec<u8>>
where
    R: AsyncRead + Unpin,
{
    let Some(mut pipe) = pipe else {
        return Ok(Vec::new());
    };
    let mut output = Vec::new();
    pipe.read_to_end(&mut output).await?;
    Ok(output)
}

/// Reports the stages of one attempt as `WorkspaceEvent::PreparationProgress`.
pub(crate) struct ProgressSink {
    events: WorkspaceEventSender,
    build: Mutex<BuildProgress>,
}

/// Turns build events into progress messages with monotonic percentages.
#[derive(Default)]
struct BuildProgress {
    package_count: Option<usize>,
    completed_count: usize,
    percentage: u32,
}

impl ProgressSink {
    fn new(events: WorkspaceEventSender) -> ProgressSink {
        ProgressSink { events, build: Mutex::new(BuildProgress::default()) }
    }

    fn report(&self, message: &str) {
        self.send(message.to_string(), 0);
    }

    fn send(&self, message: String, percentage: u32) {
        self.events
            .send(WorkspaceEvent::PreparationProgress { message, percentage: Some(percentage) });
    }
}

impl BuildEventSink for ProgressSink {
    fn send(&self, event: BuildEvent) {
        let report = self.build.lock().apply(event);
        if let Some((message, percentage)) = report {
            ProgressSink::send(self, message, percentage);
        }
    }
}

impl BuildProgress {
    fn apply(&mut self, event: BuildEvent) -> Option<(String, u32)> {
        match event {
            BuildEvent::PlanReady { package_count } => {
                self.package_count = Some(package_count);
                self.completed_count = 0;
                self.percentage = if package_count == 0 { 100 } else { 0 };
                let message = if package_count == 0 {
                    "No packages to compile".to_string()
                } else {
                    format!("Compiling packages (0/{package_count} completed)")
                };
                Some((message, self.percentage))
            }
            BuildEvent::PackageCompleted { package_name, duration: _ } => {
                let package_count = self.package_count?;
                self.completed_count += 1;
                self.percentage = (self.completed_count * 100 / package_count) as u32;
                let message = format!(
                    "Completed {package_name} ({}/{} packages)",
                    self.completed_count, package_count
                );
                Some((message, self.percentage))
            }
            BuildEvent::Finalizing { duration: _ } => {
                Some(("Finalizing initial compilation".to_string(), self.percentage))
            }
            BuildEvent::Finished { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn build_events_report_completed_packages_with_monotonic_percentages() {
        let mut progress = BuildProgress::default();
        let plan = progress.apply(BuildEvent::PlanReady { package_count: 3 }).unwrap();
        assert_eq!(plan, ("Compiling packages (0/3 completed)".to_string(), 0));

        for (package_name, completed, percentage) in
            [("alpha", 1, 33), ("beta", 2, 66), ("gamma", 3, 100)]
        {
            let report = progress
                .apply(BuildEvent::PackageCompleted {
                    package_name: package_name.into(),
                    duration: Duration::ZERO,
                })
                .unwrap();
            assert_eq!(
                report,
                (format!("Completed {package_name} ({completed}/3 packages)"), percentage)
            );
        }

        let finalizing =
            progress.apply(BuildEvent::Finalizing { duration: Duration::ZERO }).unwrap();
        assert_eq!(finalizing, ("Finalizing initial compilation".to_string(), 100));
    }

    #[test]
    fn empty_build_plan_reports_completion_without_package_events() {
        let mut progress = BuildProgress::default();
        let report = progress.apply(BuildEvent::PlanReady { package_count: 0 }).unwrap();
        assert_eq!(report, ("No packages to compile".to_string(), 100));
    }
}
