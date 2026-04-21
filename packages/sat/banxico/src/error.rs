use thiserror::Error;

#[derive(Debug, Error)]
pub enum BanxicoError {
    #[error("BanxicoConfig.api_token es obligatorio")]
    MissingToken,
    #[error("no hay serie Banxico para la moneda: {0:?}")]
    UnknownSerie(crate::Moneda),
    #[error("HTTP client not configured: {0}")]
    HttpNotConfigured(String),
    #[error("{0}")]
    Other(String),
}
