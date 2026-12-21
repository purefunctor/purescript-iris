mod borrow;
mod configuration;
mod counting;
mod error;
pub mod ir;
mod llvm;
mod lower;
mod normalize;
mod ownership;
pub mod pretty;
mod toolchain;

use std::sync::Arc;

use files::FileId;
use functional::tree::Module;

pub use configuration::{
    ConfigurationError, ForeignBuild, ForeignConfiguration, ForeignEntry, ForeignSource,
    ForeignUnit, Platform, Provider,
};
pub use error::{NativeError, NativeResult};
pub use lower::foreign_symbol;
pub use toolchain::{Toolchain, ToolchainError};

pub fn lower(
    modules: &[Arc<Module>],
    entry: FileId,
    configuration: &ForeignConfiguration,
) -> NativeResult<ir::Program> {
    let mut program = lower::lower_program(modules, entry, configuration)?;
    normalize::normalize_program(&mut program);
    borrow::infer_borrowing(&mut program);
    counting::insert_counting(&mut program);
    Ok(program)
}

pub fn emit(program: &ir::Program) -> String {
    llvm::emit_program(program)
}

pub fn foreign_units<'c>(
    program: &'c ir::Program,
    configuration: &'c ForeignConfiguration,
) -> Vec<ForeignUnit<'c>> {
    let modules = program.foreigns.iter().map(|foreign| foreign.module.as_str());
    let modules = modules.collect::<std::collections::BTreeSet<_>>();
    modules.into_iter().filter_map(|module| configuration.unit(module)).collect()
}
