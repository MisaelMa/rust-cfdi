//! Consulta de estado de CFDI ante SAT — stub.
pub mod soap;
pub mod types;

pub use consultar_estado::consultar_estado;

pub mod consultar_estado {
    use super::types::ConsultaParams;
    use thiserror::Error;
    #[derive(Debug, Error)]
    pub enum EstadoError {
        #[error("not implemented")]
        NotImplemented,
    }
    pub async fn consultar_estado(_p: ConsultaParams) -> Result<String, EstadoError> {
        Err(EstadoError::NotImplemented)
    }
}
