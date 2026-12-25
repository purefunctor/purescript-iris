pub mod module_files;
pub mod module_name_map;
pub use module_files::*;
pub use module_name_map::*;

use std::sync::Arc;

use files::{FileId, ForeignFileId};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum QueryKey {
    Content(FileId),
    LineIndex(FileId),
    Foreign(FileId),
    ForeignContent(ForeignFileId),
    ForeignModule(ForeignFileId),
    ForeignValidation(FileId),
    Module(ModuleNameId),
    Parsed(FileId),
    Stabilized(FileId),
    Indexed(FileId),
    IndexedInterface(FileId),
    Lowered(FileId),
    LoweredInterface(FileId),
    Grouped(FileId),
    Resolved(FileId),
    Exported(FileId),
    Bracketed(FileId),
    Sectioned(FileId),
    CheckedCore,
    Checked(FileId),
    CheckedInterface(FileId),
    FrontendErrors(FileId),
    Documented(FileId),
    FunctionalCore,
    Functional(FileId),
    JavaScript(FileId),
    SourceMap(FileId),
}

#[derive(Error, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum QueryError {
    #[error("Cancelled")]
    Cancelled,
    #[error("Cycle detected")]
    Cycle { stack: Arc<[QueryKey]> },
    #[error("Missing content for {file_id:?}")]
    MissingContent { file_id: FileId },
    #[error("Dependency cannot be verified while another snapshot computes it")]
    Unverifiable,
}

pub type QueryResult<T> = Result<T, QueryError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn is_error(self) -> bool {
        matches!(self, Severity::Error)
    }
}

pub trait QueryProxy {
    type LineIndex;
    type Parsed;
    type Stabilized;
    type Indexed;
    type IndexedInterface;
    type Lowered;
    type LoweredInterface;
    type Grouped;
    type Resolved;
    type Exported;
    type Bracketed;
    type Sectioned;
    type CheckedCore;
    type Checked;
    type CheckedInterface;
    type FunctionalCore;

    fn content(&self, id: FileId) -> QueryResult<Arc<str>>;

    fn line_index(&self, id: FileId) -> QueryResult<Self::LineIndex>;

    fn parsed(&self, id: FileId) -> QueryResult<Self::Parsed>;

    fn stabilized(&self, id: FileId) -> QueryResult<Self::Stabilized>;

    fn indexed(&self, id: FileId) -> QueryResult<Self::Indexed>;

    fn indexed_interface(&self, id: FileId) -> QueryResult<Self::IndexedInterface>;

    fn lowered(&self, id: FileId) -> QueryResult<Self::Lowered>;

    fn lowered_interface(&self, id: FileId) -> QueryResult<Self::LoweredInterface>;

    fn grouped(&self, id: FileId) -> QueryResult<Self::Grouped>;

    fn resolved(&self, id: FileId) -> QueryResult<Self::Resolved>;

    fn exported(&self, id: FileId) -> QueryResult<Self::Exported>;

    fn bracketed(&self, id: FileId) -> QueryResult<Self::Bracketed>;

    fn sectioned(&self, id: FileId) -> QueryResult<Self::Sectioned>;

    fn checked_core(&self) -> QueryResult<Self::CheckedCore>;

    fn checked(&self, id: FileId) -> QueryResult<Self::Checked>;

    fn checked_interface(&self, id: FileId) -> QueryResult<Self::CheckedInterface>;

    fn frontend_errors(&self, id: FileId) -> QueryResult<bool>;

    fn functional_core(&self) -> QueryResult<Self::FunctionalCore>;

    fn prim_id(&self) -> FileId;

    fn module_file(&self, name: &str) -> Option<FileId>;

    fn module_files(&self, name: &str) -> ModuleFiles;
}
