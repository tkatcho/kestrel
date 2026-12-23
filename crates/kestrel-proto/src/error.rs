use thiserror::Error;

pub type Result<T> = std::result::Result<T, ProtoError>;

#[derive(Debug, Error)]
pub enum ProtoError {
    #[error("invalid identifier: {0}")]
    InvalidId(String),

    #[error("invalid blake3 hash: {0}")]
    InvalidHash(String),

    #[error("resource not found: {0}")]
    NotFound(String),

    #[error("permission denied: {0}")]
    PermissionDenied(String),

    #[error("payload exceeds maximum allowed size ({size} > {max} bytes)")]
    PayloadTooLarge { size: u64, max: u64 },

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("storage error: {0}")]
    Storage(String),

    #[error("transport error: {0}")]
    Transport(String),

    #[error("crypto/e2ee error: {0}")]
    Crypto(String),

    #[error("media pipeline error: {0}")]
    Media(String),
}
