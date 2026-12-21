mod borrow;
mod counting;
mod error;
pub mod ir;
mod llvm;
mod lower;
mod normalize;
mod ownership;
pub mod pretty;

use std::sync::Arc;

use files::FileId;
use functional::tree::Module;

pub use error::{NativeError, NativeResult};
pub use lower::foreign_symbol;

pub const RUNTIME_HEADER: &str = include_str!("../runtime/iris.h");
pub const RUNTIME_SOURCE: &str = include_str!("../runtime/runtime.c");

pub const BUNDLED_FOREIGN_SOURCES: &[(&str, &str)] = &[
    ("Data.Show", include_str!("../foreign/Data.Show.c")),
    ("Effect.Console", include_str!("../foreign/Effect.Console.c")),
];

pub fn lower(modules: &[Arc<Module>], entry: FileId) -> NativeResult<ir::Program> {
    let mut program = lower::lower_program(modules, entry)?;
    normalize::normalize_program(&mut program);
    borrow::infer_borrowing(&mut program);
    counting::insert_counting(&mut program);
    Ok(program)
}

pub fn emit(program: &ir::Program) -> String {
    llvm::emit_program(program)
}
