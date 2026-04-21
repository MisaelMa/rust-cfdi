use thiserror::Error;

#[derive(Debug, Error)]
pub enum LogoError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn load_logo_bytes(_path: &str) -> Result<Vec<u8>, LogoError> {
    Err(LogoError::NotImplemented)
}
