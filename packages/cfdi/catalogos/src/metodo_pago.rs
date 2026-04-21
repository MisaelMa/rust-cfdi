use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetodoPago {
    #[serde(rename = "PUE")]
    PagoEnUnaExhibicion,
    #[serde(rename = "PPD")]
    PagoEnParcialidadesDiferido,
}

#[derive(Debug, Clone, Serialize)]
pub struct MetodoPagoListItem {
    pub label: &'static str,
    pub value: &'static str,
}

pub const METODO_PAGO_LIST: &[MetodoPagoListItem] = &[
    MetodoPagoListItem {
        label: "Pago en una sola exhibición",
        value: "PUE",
    },
    MetodoPagoListItem {
        label: "Pago en parcialidades o diferido",
        value: "PPD",
    },
];
