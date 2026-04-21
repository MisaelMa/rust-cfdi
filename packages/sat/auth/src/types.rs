use serde::{Deserialize, Serialize};

/// Token de sesión devuelto por el servicio de autenticación del SAT.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SatToken {
    pub value: String,
    pub created_iso: String,
    pub expires_iso: String,
}

/// Duck typing para credencial CSD/FIEL (firma RSA-SHA256, certificado DER/PEM).
pub trait CredentialLike: Send + Sync {
    fn certificate_der(&self) -> Vec<u8>;
    fn certificate_pem(&self) -> String;
    fn sign_rsa_sha256(&self, data: &str) -> Result<String, String>;
}
