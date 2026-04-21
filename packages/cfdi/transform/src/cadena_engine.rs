use thiserror::Error;

#[derive(Debug, Error)]
pub enum CadenaError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn normalize_space(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn requerido<T>(_v: Option<T>) -> Result<T, CadenaError> {
    Err(CadenaError::NotImplemented)
}

pub fn opcional<T>(_v: Option<T>) -> Option<T> {
    None
}

pub fn generate_cadena_original(_xml: &str) -> Result<String, CadenaError> {
    Err(CadenaError::NotImplemented)
}
