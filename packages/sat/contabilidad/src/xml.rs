use thiserror::Error;

#[derive(Debug, Error)]
pub enum XmlError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn build_stub() -> Result<String, XmlError> {
    Err(XmlError::NotImplemented)
}
