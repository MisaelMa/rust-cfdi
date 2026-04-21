use thiserror::Error;

#[derive(Debug, Error)]
pub enum SatAuthError {
    #[error("SAT auth request failed: {0}")]
    RequestFailed(String),
    #[error("could not parse token from SAT response")]
    TokenParse,
    #[error("{0}")]
    Other(String),
}
