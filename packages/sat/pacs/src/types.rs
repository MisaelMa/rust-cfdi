use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PacProviderType {
    Finkok,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacConfig {
    pub provider: PacProviderType,
    pub username: String,
    pub password: String,
}

pub trait PacProvider: Send + Sync {
    fn timbrar(&self, req: &TimbradoRequest) -> Result<TimbradoResult, String>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimbradoRequest {
    pub xml: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimbradoResult {
    pub uuid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelacionPacResult {
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsultaEstatusResult {
    pub codigo: String,
}
