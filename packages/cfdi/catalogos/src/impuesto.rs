use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Impuesto {
    #[serde(rename = "001")]
    Isr,
    #[serde(rename = "002")]
    Iva,
    #[serde(rename = "003")]
    Ieps,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImpuestoListItem {
    pub label: &'static str,
    pub value: &'static str,
}

pub const IMPUESTO_LIST: &[ImpuestoListItem] = &[
    ImpuestoListItem {
        label: "ISR",
        value: "001",
    },
    ImpuestoListItem {
        label: "IVA",
        value: "002",
    },
    ImpuestoListItem {
        label: "IEPS",
        value: "003",
    },
];
