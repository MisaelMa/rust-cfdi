use thiserror::Error;

#[derive(Debug, Error)]
pub enum SoapError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn build_consulta_stub() -> Result<String, SoapError> {
    Err(SoapError::NotImplemented)
}
