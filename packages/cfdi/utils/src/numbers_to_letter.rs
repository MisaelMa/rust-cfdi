use thiserror::Error;

#[derive(Debug, Error)]
pub enum NumbersError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn number_to_letter(_amount: f64, _currency: &str) -> Result<String, NumbersError> {
    Err(NumbersError::NotImplemented)
}
