use smol_str::SmolStr;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NativeError {
    #[error("the entry module has no `main` value")]
    MissingMain,
    #[error("{manifest}: `consumes` for `{module}.{name}` {reason}")]
    InvalidConsumes { manifest: String, module: SmolStr, name: SmolStr, reason: String },
    #[error("the native backend does not support {0} yet")]
    Unsupported(String),
}

pub type NativeResult<T> = Result<T, NativeError>;

pub(crate) fn unsupported<T, M>(message: M) -> NativeResult<T>
where
    M: Into<String>,
{
    Err(NativeError::Unsupported(message.into()))
}
