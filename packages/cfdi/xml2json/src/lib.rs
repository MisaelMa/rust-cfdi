//! XML CFDI → JSON — stub.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum XmlToJsonError {
    #[error("not implemented")]
    NotImplemented,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XmlToJsonConfig {
    pub original: bool,
    pub compact: bool,
}

#[derive(Debug, Default)]
pub struct XmlToJson;

impl XmlToJson {
    pub fn convert(&self, _xml: &str, _config: &XmlToJsonConfig) -> Result<Value, XmlToJsonError> {
        Err(XmlToJsonError::NotImplemented)
    }
}

pub fn xml_to_json(
    _xml_path: &str,
    _config: Option<XmlToJsonConfig>,
) -> Result<Value, XmlToJsonError> {
    Err(XmlToJsonError::NotImplemented)
}
