mod borrow;
mod configuration;
mod counting;
mod error;
mod header;
pub mod ir;
mod llvm;
mod lower;
mod normalize;
mod ownership;
pub mod pretty;
mod results;
mod toolchain;

use std::sync::Arc;

use files::FileId;
use functional::tree::Module;

pub use configuration::{
    ConfigurationError, ForeignBuild, ForeignConfiguration, ForeignEntry, ForeignSource,
    ForeignUnit, Platform, Provider,
};
pub use error::{NativeError, NativeResult};
pub use header::foreign_header_name;
pub use lower::foreign_symbol;
pub use toolchain::{Toolchain, ToolchainError};

pub fn lower(
    modules: &[Arc<Module>],
    entry: FileId,
    configuration: &ForeignConfiguration,
) -> NativeResult<ir::Program> {
    let mut program = lower::lower_program(modules, entry, configuration)?;
    normalize::normalize_program(&mut program);
    results::specialize(&mut program);
    borrow::infer_borrowing(&mut program);
    counting::insert_counting(&mut program);
    Ok(program)
}

pub fn emit(program: &ir::Program) -> String {
    llvm::emit_program(program)
}

pub fn foreign_units<'c>(
    program: &ir::Program,
    modules: &'c [Arc<Module>],
    configuration: &'c ForeignConfiguration,
) -> Vec<ForeignUnit<'c>> {
    let used = program.foreigns.iter().map(|foreign| foreign.module.as_str());
    let used = used.collect::<std::collections::BTreeSet<_>>();
    let modules = modules.iter().filter(|module| used.contains(module.name.as_str()));
    let mut units = modules.filter_map(|module| configuration.unit(module)).collect::<Vec<_>>();
    units.sort_by_key(|unit| unit.module);
    units
}
