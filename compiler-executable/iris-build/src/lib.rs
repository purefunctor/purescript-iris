pub mod events;
pub mod plan;

pub mod compilation;
pub mod compile;
pub mod packages;

mod fetch;
mod modules;
mod native;
mod output;
mod ownership;
mod project;
mod schedule;
mod session;
mod walk;
mod workspace;

pub use compile::{Backend, Teardown};
pub use fetch::FetchStamp;
pub use packages::{DiscoveredPackage, DiscoveredPackages, PackagesError, discover_packages};
pub use workspace::{Workspace, WorkspaceError};

pub use project::{
    BuildConfig, BuildError, ExecutionError, InitializedProject, PreparedProject, ProjectConfig,
    ProjectError, RunConfig, TestConfig, build, initialize_project, prepare_project,
    resolve_output, run, test,
};
pub use session::{
    BuildSession, BuildSessionConfig, InputChange, InputChanges, RebuildOutcome, SessionError,
    SessionSnapshot, SourceFile, SourceKind,
};
