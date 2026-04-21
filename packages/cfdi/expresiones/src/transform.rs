use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TransformError {
    #[error("not implemented")]
    NotImplemented,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transform;

impl Transform {
    pub fn apply(&self, _input: &str) -> Result<String, TransformError> {
        Err(TransformError::NotImplemented)
    }
}
