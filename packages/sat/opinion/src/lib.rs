//! Opinión de cumplimiento — stub.
pub mod types;

pub use opinion_cumplimiento::OpinionCumplimiento;

pub mod opinion_cumplimiento {
    use super::types::OpinionParams;
    use thiserror::Error;
    #[derive(Debug, Error)]
    pub enum OpinionError {
        #[error("not implemented")]
        NotImplemented,
    }
    #[derive(Debug, Default)]
    pub struct OpinionCumplimiento;
    impl OpinionCumplimiento {
        pub async fn consultar(&self, _p: OpinionParams) -> Result<String, OpinionError> {
            Err(OpinionError::NotImplemented)
        }
    }
}
