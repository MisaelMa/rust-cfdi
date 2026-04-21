use crate::types::CaptchaChallenge;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SolverError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn solve_stub(_c: &CaptchaChallenge) -> Result<String, SolverError> {
    Err(SolverError::NotImplemented)
}
