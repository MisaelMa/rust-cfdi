use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TipoCambio {
    pub fecha: String,
    pub moneda: Moneda,
    pub tipo_cambio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BanxicoConfig {
    pub api_token: String,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Moneda {
    #[serde(rename = "USD")]
    Usd,
    #[serde(rename = "EUR")]
    Eur,
    #[serde(rename = "GBP")]
    Gbp,
    #[serde(rename = "JPY")]
    Jpy,
    #[serde(rename = "CAD")]
    Cad,
}

pub fn serie_banxico() -> &'static HashMap<Moneda, &'static str> {
    static MAP: OnceLock<HashMap<Moneda, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        m.insert(Moneda::Usd, "SF43718");
        m.insert(Moneda::Eur, "SF46410");
        m.insert(Moneda::Gbp, "SF46407");
        m.insert(Moneda::Jpy, "SF46406");
        m.insert(Moneda::Cad, "SF60632");
        m
    })
}
