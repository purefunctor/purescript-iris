//! Typed notifications emitted by build execution.

use std::time::Duration;

use iris_progress::{ProgressEvent, ProgressReporter};
use smol_str::SmolStr;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuildEvent {
    PlanReady { package_count: usize },
    PackageCompleted { package_name: SmolStr, duration: Duration },
    Finalizing { duration: Duration },
    Finished { duration: Duration },
}

pub trait BuildEventSink: Sync {
    /// A `Finished` event must not return while the sink can still write progress output.
    fn send(&self, event: BuildEvent);
}

pub struct SilentBuildEvents;

impl BuildEventSink for SilentBuildEvents {
    fn send(&self, _: BuildEvent) {}
}

pub struct ProgressEventSink {
    reporter: ProgressReporter,
}

impl ProgressEventSink {
    pub fn new(reporter: ProgressReporter) -> ProgressEventSink {
        ProgressEventSink { reporter }
    }
}

impl BuildEventSink for ProgressEventSink {
    fn send(&self, event: BuildEvent) {
        let event = match event {
            BuildEvent::PlanReady { package_count } => ProgressEvent::PlanReady { package_count },
            BuildEvent::PackageCompleted { package_name, duration } => {
                ProgressEvent::PackageCompleted { package_name, duration }
            }
            BuildEvent::Finalizing { duration } => ProgressEvent::Finalizing { duration },
            BuildEvent::Finished { duration } => ProgressEvent::Finished { duration },
        };
        self.reporter.report(event);
    }
}
