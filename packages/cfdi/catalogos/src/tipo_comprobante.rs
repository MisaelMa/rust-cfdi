use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoComprobante {
    #[serde(rename = "I")]
    Ingreso,
    #[serde(rename = "E")]
    Egreso,
    #[serde(rename = "T")]
    Traslado,
    #[serde(rename = "P")]
    Pago,
    #[serde(rename = "N")]
    Nomina,
}

#[derive(Debug, Clone, Serialize)]
pub struct TipoComprobanteListItem {
    pub label: &'static str,
    pub value: &'static str,
}

pub const TIPO_COMPROBANTE_LIST: &[TipoComprobanteListItem] = &[
    TipoComprobanteListItem {
        label: "Ingreso",
        value: "I",
    },
    TipoComprobanteListItem {
        label: "Egreso",
        value: "E",
    },
    TipoComprobanteListItem {
        label: "Translado",
        value: "T",
    },
    TipoComprobanteListItem {
        label: "Nómina",
        value: "N",
    },
    TipoComprobanteListItem {
        label: "Pago",
        value: "P",
    },
];
