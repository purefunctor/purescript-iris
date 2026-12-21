use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NativeError {
    #[error("the entry module has no `main` value")]
    MissingMain,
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
