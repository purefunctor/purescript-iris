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

pub const EXPERIMENTAL_INLINE: bool = cfg!(feature = "experimental-inline");

use std::sync::Arc;

use building_types::QueryResult;
use files::FileId;

pub trait ExternalQueries {
    fn functional(&self, file_id: FileId) -> QueryResult<ModuleResult<Arc<tree::Module>>>;
}
