use thiserror::Error;

#[derive(Debug, Error)]
pub enum CancelacionError {
    #[error("SOAP fault: {0}")]
    SoapFault(String),
    #[error("HTTP client not configured: use SOAP builder functions and POST manually")]
    HttpNotImplemented,
    #[error("{0}")]
    Other(String),
}
