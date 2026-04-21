//! Validación de CFDI — stub.
pub mod parser;
pub mod rules;
pub mod types;

pub use validador::{Validador, ValidadorError};
pub use parser::parse_xml;

pub mod validador {
    use super::types::ValidationResult;
    use thiserror::Error;
    #[derive(Debug, Error)]
    pub enum ValidadorError {
        #[error("not implemented")]
        NotImplemented,
    }
    #[derive(Debug, Default)]
    pub struct Validador;
    impl Validador {
        pub fn validate_xml(&self, _xml: &str) -> Result<ValidationResult, ValidadorError> {
            Err(ValidadorError::NotImplemented)
        }
    }
}
