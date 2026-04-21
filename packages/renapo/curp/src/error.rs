use thiserror::Error;

#[derive(Debug, Error)]
pub enum CurpError {
    #[error("invalid CURP format")]
    BadFormat,
    #[error("{0}")]
    NotImplemented(String),
}
