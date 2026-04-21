//! Certificados y llaves CSD / FIEL.
pub mod cer;
pub mod key;

pub use certificate::Certificate;
pub use credential::Credential;
pub use private_key::PrivateKey;

pub mod certificate {
    use serde::{Deserialize, Serialize};
    use thiserror::Error;
    #[derive(Debug, Error)]
    pub enum CertError {
        #[error("not implemented")]
        NotImplemented,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Certificate;
    impl Certificate {
        pub fn to_der(&self) -> Result<Vec<u8>, CertError> {
            Err(CertError::NotImplemented)
        }
        pub fn to_pem(&self) -> Result<String, CertError> {
            Err(CertError::NotImplemented)
        }
        pub fn serial_number(&self) -> Result<String, CertError> {
            Err(CertError::NotImplemented)
        }
    }
}

pub mod private_key {
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PrivateKey;
}

pub mod credential {
    use super::certificate::Certificate;
    use super::private_key::PrivateKey;
    use serde::{Deserialize, Serialize};
    use thiserror::Error;
    #[derive(Debug, Error)]
    pub enum CredentialError {
        #[error("not implemented")]
        NotImplemented,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Credential {
        pub certificate: Certificate,
        pub private_key: PrivateKey,
    }
    impl Credential {
        pub fn create(_cer: &str, _key: &str, _password: &str) -> Result<Self, CredentialError> {
            Err(CredentialError::NotImplemented)
        }
        pub fn sign(&self, _data: &str) -> Result<String, CredentialError> {
            Err(CredentialError::NotImplemented)
        }
        pub fn rfc(&self) -> String {
            String::new()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CsdMode {
    Default,
}

static MODE: std::sync::Mutex<CsdMode> = std::sync::Mutex::new(CsdMode::Default);

pub fn set_mode(mode: CsdMode) {
    if let Ok(mut m) = MODE.lock() {
        *m = mode;
    }
}

pub fn get_mode() -> CsdMode {
    MODE.lock().map(|m| *m).unwrap_or(CsdMode::Default)
}
