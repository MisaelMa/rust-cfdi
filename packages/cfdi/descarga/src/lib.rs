//! Descarga masiva CFDI (SAT) — tipos y SOAP (stub).
pub mod soap;
pub mod types;

pub use descarga_masiva::{DescargaMasiva, DescargaError};

pub mod descarga_masiva {
    use super::types::SolicitudDescarga;
    use serde::{Deserialize, Serialize};
    use thiserror::Error;
    #[derive(Debug, Error)]
    pub enum DescargaError {
        #[error("not implemented")]
        NotImplemented,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DescargaMasiva;
    impl DescargaMasiva {
        pub async fn solicitar(&self, _s: SolicitudDescarga) -> Result<(), DescargaError> {
            Err(DescargaError::NotImplemented)
        }
    }
}
