//! Owned functional trees used for backend optimization and code generation.

pub mod convert;
pub mod error;
pub mod initializers;
pub mod optimize;
pub mod pretty;
pub mod stylex;
pub mod tree;

pub use convert::{FunctionalCore, convert_module};
pub use error::{ModuleError, ModuleResult, UnsupportedState};

use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;

pub trait ExternalQueries: checking::ExternalQueries<FunctionalCore = Arc<FunctionalCore>> {
    fn functional(&self, file_id: FileId) -> QueryResult<ModuleResult<Arc<tree::Module>>>;

    fn foreign_constant(&self, file_id: FileId, name: &str) -> QueryResult<bool>;

    fn foreign_ignores_receiver(&self, file_id: FileId, name: &str) -> QueryResult<bool>;
}
