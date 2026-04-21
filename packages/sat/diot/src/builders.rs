use crate::types::DiotRecord;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BuilderError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn build_txt_stub(_rows: &[DiotRecord]) -> Result<String, BuilderError> {
    Err(BuilderError::NotImplemented)
}
