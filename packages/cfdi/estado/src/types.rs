use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsultaParams {
    pub rfc_emisor: String,
    pub rfc_receptor: String,
    pub total: String,
    pub uuid: String,
    pub sello_emisor: String,
}
