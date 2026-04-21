//! Lectura / parsing `.cer` (stub).
use crate::certificate::Certificate;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CerError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn read_cer(_path: &str) -> Result<Certificate, CerError> {
    Err(CerError::NotImplemented)
}
