//! Extracción de datos desde constancia de situación fiscal (PDF).
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CsfError {
    #[error("not implemented")]
    NotImplemented,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CsfData {
    pub id_cif: String,
    pub rfc: String,
    pub curp: String,
    pub nombre: String,
    pub primer_apellido: String,
    pub segundo_apellido: String,
}

pub async fn csf(_constancia_path: &str, _only_data: bool) -> Result<Value, CsfError> {
    Err(CsfError::NotImplemented)
}
