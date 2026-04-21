use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TransformRunError {
    #[error("not implemented")]
    NotImplemented,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transform;

impl Transform {
    pub fn run(&self, _xml: &str) -> Result<String, TransformRunError> {
        Err(TransformRunError::NotImplemented)
    }
}
