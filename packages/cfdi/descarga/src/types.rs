use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolicitudDescarga {
    pub rfc: String,
    pub fecha_inicial: String,
    pub fecha_final: String,
}
