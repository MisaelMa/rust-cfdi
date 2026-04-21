use crate::types::{serie_banxico, BanxicoConfig, Moneda, TipoCambio};
use crate::BanxicoError;

pub const BASE_URL: &str = "https://www.banxico.org.mx/SieAPIRest/service/v1/series";
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;

pub struct BanxicoClient {
    token: String,
    _timeout_ms: u64,
}

impl BanxicoClient {
    pub fn new(config: BanxicoConfig) -> Result<Self, BanxicoError> {
        let t = config.api_token.trim();
        if t.is_empty() {
            return Err(BanxicoError::MissingToken);
        }
        Ok(Self {
            token: t.to_string(),
            _timeout_ms: config.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS),
        })
    }

    fn resolve_serie(moneda: Moneda) -> Result<&'static str, BanxicoError> {
        serie_banxico()
            .get(&moneda)
            .copied()
            .ok_or(BanxicoError::UnknownSerie(moneda))
    }

    fn fecha_consulta(fecha: Option<&str>) -> String {
        fecha
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| chrono::Utc::now().format("%Y-%m-%d").to_string())
    }

    /// Parsea JSON Banxico (estructura `bmx.series[0].datos`).
    pub fn parse_tipo_cambio(moneda: Moneda, json: &serde_json::Value) -> Result<TipoCambio, BanxicoError> {
        let ultimo = json
            .get("bmx")
            .and_then(|b| b.get("series"))
            .and_then(|s| s.get(0))
            .and_then(|ser| ser.get("datos"))
            .and_then(|d| d.as_array())
            .and_then(|arr| arr.last());
        let fecha_raw = ultimo
            .and_then(|u| u.get("fecha"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| BanxicoError::Other("respuesta sin observaciones".into()))?;
        let dato_raw = ultimo
            .and_then(|u| u.get("dato"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| BanxicoError::Other("respuesta sin dato".into()))?;
        if dato_raw == "N/E" {
            return Err(BanxicoError::Other("Banxico N/E".into()));
        }
        let tipo_cambio: f64 = dato_raw
            .replace(',', "")
            .parse()
            .map_err(|_| BanxicoError::Other(format!("tipo de cambio inválido: {dato_raw}")))?;
        Ok(TipoCambio {
            fecha: fecha_raw.to_string(),
            moneda,
            tipo_cambio,
        })
    }

    pub fn build_url_obtener_tipo_cambio(&self, moneda: Moneda, fecha: Option<&str>) -> Result<String, BanxicoError> {
        let serie = Self::resolve_serie(moneda)?;
        let f = Self::fecha_consulta(fecha);
        Ok(format!(
            "{}/{}/datos/{}/{}/?token={}",
            BASE_URL,
            serie,
            f,
            f,
            urlencoding::encode(&self.token)
        ))
    }

    pub fn build_url_obtener_tipo_cambio_actual(&self, moneda: Moneda) -> Result<String, BanxicoError> {
        let serie = Self::resolve_serie(moneda)?;
        Ok(format!(
            "{}/{}/datos/oportuno?token={}",
            BASE_URL,
            serie,
            urlencoding::encode(&self.token)
        ))
    }

    pub async fn obtener_tipo_cambio(
        &self,
        _moneda: Moneda,
        _fecha: Option<&str>,
    ) -> Result<TipoCambio, BanxicoError> {
        Err(BanxicoError::HttpNotConfigured(
            "use build_url_* + HTTP client + parse_tipo_cambio".into(),
        ))
    }

    pub async fn obtener_tipo_cambio_actual(&self, _moneda: Moneda) -> Result<TipoCambio, BanxicoError> {
        Err(BanxicoError::HttpNotConfigured(
            "use build_url_* + HTTP client + parse_tipo_cambio".into(),
        ))
    }
}
