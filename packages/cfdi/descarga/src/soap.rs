//! Builders SOAP descarga masiva (stub).
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SoapError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn build_solicitud_stub() -> Result<String, SoapError> {
    Err(SoapError::NotImplemented)
}
