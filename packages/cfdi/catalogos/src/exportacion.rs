use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportacionEnum {
    #[serde(rename = "01")]
    NoAplica,
    #[serde(rename = "02")]
    Definitiva,
    #[serde(rename = "03")]
    Temporal,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportacionItem {
    pub descripcion: &'static str,
    pub value: &'static str,
}

pub const EXPORTACION: &[ExportacionItem] = &[
    ExportacionItem {
        descripcion: "No aplica",
        value: "01",
    },
    ExportacionItem {
        descripcion: "Definitiva",
        value: "02",
    },
    ExportacionItem {
        descripcion: "Temporal",
        value: "03",
    },
];
