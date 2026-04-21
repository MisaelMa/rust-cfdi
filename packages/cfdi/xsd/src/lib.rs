//! Utilidades XSD ligeras — stub.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum XsdError {
    #[error("not implemented")]
    NotImplemented,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schema;

impl Default for Schema {
    fn default() -> Self {
        Self
    }
}

impl Schema {
    pub fn validate(&self, _xml: &str) -> Result<(), XsdError> {
        Err(XsdError::NotImplemented)
    }
}
