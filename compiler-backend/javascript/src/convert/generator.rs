//! JavaScript module generation.

mod names;
mod render;

pub(crate) use names::identifier_is_binding;
pub(crate) use render::Generator;
