use crate::types::RetencionPayload;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BuilderError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn build_retencion_xml(_p: &RetencionPayload) -> Result<String, BuilderError> {
    Err(BuilderError::NotImplemented)
}
