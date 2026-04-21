//! Lectura / parsing `.key` (stub).
use crate::private_key::PrivateKey;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KeyError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn read_key(_path: &str, _password: &str) -> Result<PrivateKey, KeyError> {
    Err(KeyError::NotImplemented)
}
