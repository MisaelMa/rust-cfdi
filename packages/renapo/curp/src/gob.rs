use crate::CurpError;

/// Servicio gubernamental (placeholder; en Node: `gob.service`).
pub struct GobCurpService;

impl GobCurpService {
    pub async fn consultar(_curp: &str) -> Result<serde_json::Value, CurpError> {
        Err(CurpError::NotImplemented("GobCurpService::consultar".into()))
    }
}
