//! Motivos y resultados de cancelación (Anexo 20 SAT).
use crate::error::CancelacionError;
use serde::{Deserialize, Serialize};

/// Motivo de cancelación según el SAT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotivoCancelacion {
    #[serde(rename = "01")]
    ConRelacion,
    #[serde(rename = "02")]
    SinRelacion,
    #[serde(rename = "03")]
    NoOperacion,
    #[serde(rename = "04")]
    FacturaGlobal,
}

impl MotivoCancelacion {
    pub fn as_str(self) -> &'static str {
        match self {
            MotivoCancelacion::ConRelacion => "01",
            MotivoCancelacion::SinRelacion => "02",
            MotivoCancelacion::NoOperacion => "03",
            MotivoCancelacion::FacturaGlobal => "04",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum EstatusCancelacion {
    EnProceso,
    Cancelado,
    CancelacionRechazada,
    Plazo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RespuestaAceptacionRechazo {
    Aceptacion,
    Rechazo,
}

impl RespuestaAceptacionRechazo {
    pub fn as_str(self) -> &'static str {
        match self {
            RespuestaAceptacionRechazo::Aceptacion => "Aceptacion",
            RespuestaAceptacionRechazo::Rechazo => "Rechazo",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelacionParams {
    pub rfc_emisor: String,
    pub uuid: String,
    pub motivo: MotivoCancelacion,
    /// UUID del CFDI que sustituye (requerido cuando motivo = 01).
    pub folio_sustitucion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelacionResult {
    pub uuid: String,
    pub estatus: EstatusCancelacion,
    pub cod_estatus: String,
    pub mensaje: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AceptacionRechazoParams {
    pub rfc_receptor: String,
    pub uuid: String,
    pub respuesta: RespuestaAceptacionRechazo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AceptacionRechazoResult {
    pub uuid: String,
    pub cod_estatus: String,
    pub mensaje: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendientesResult {
    pub uuid: String,
    pub rfc_emisor: String,
    pub fecha_solicitud: String,
}

/// Contrato para certificado / CSD o FIEL (duck typing respecto a Node).
pub trait CredentialLike: Send + Sync {
    fn certificate_pem_base64_body(&self) -> String;
    fn certificate_serial_number(&self) -> String;
    fn sign_rsa_sha256_base64(&self, data: &str) -> Result<String, CancelacionError>;
    fn rfc(&self) -> String;
}

/// Contrato para token SAT.
pub trait SatTokenLike: Send + Sync {
    fn token_value(&self) -> &str;
}
