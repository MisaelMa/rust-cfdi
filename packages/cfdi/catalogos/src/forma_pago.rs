use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FormaPago {
    #[serde(rename = "01")]
    Efectivo,
    #[serde(rename = "02")]
    ChequeNominativo,
    #[serde(rename = "03")]
    TransferenciaElectronica,
    #[serde(rename = "04")]
    TarjetaDeCredito,
    #[serde(rename = "05")]
    MonederoElectronico,
    #[serde(rename = "06")]
    DineroElectronico,
    #[serde(rename = "08")]
    ValesDeDespensa,
    #[serde(rename = "12")]
    DacionEnPago,
    #[serde(rename = "13")]
    Subrogacion,
    #[serde(rename = "14")]
    Consignacion,
    #[serde(rename = "15")]
    Condonacion,
    #[serde(rename = "17")]
    Compensacion,
    #[serde(rename = "23")]
    Novacion,
    #[serde(rename = "24")]
    Confusion,
    #[serde(rename = "25")]
    RemisionDeDeuda,
    #[serde(rename = "26")]
    PrescripcionOCaducidad,
    #[serde(rename = "27")]
    ASatisfaccionDelAcreedor,
    #[serde(rename = "28")]
    TarjetaDeDebito,
    #[serde(rename = "29")]
    TarjetaDeServicios,
    #[serde(rename = "99")]
    PorDefinir,
}

#[derive(Debug, Clone, Serialize)]
pub struct FormaPagoListItem {
    pub label: &'static str,
    pub value: &'static str,
}

pub const FORMA_PAGO_LIST: &[FormaPagoListItem] = &[
    FormaPagoListItem { label: "Efectivo", value: "01" },
    FormaPagoListItem {
        label: "Cheque nominativo",
        value: "02",
    },
    FormaPagoListItem {
        label: "Transferencia electrónica de fondos",
        value: "03",
    },
    FormaPagoListItem {
        label: "Tarjeta de crédito",
        value: "04",
    },
    FormaPagoListItem {
        label: "Monedero electrónico",
        value: "05",
    },
    FormaPagoListItem {
        label: "Dinero electrónico",
        value: "06",
    },
    FormaPagoListItem {
        label: "Vales de despensa",
        value: "08",
    },
    FormaPagoListItem {
        label: "Dación en pago",
        value: "12",
    },
    FormaPagoListItem {
        label: "Pago por subrogación",
        value: "13",
    },
    FormaPagoListItem {
        label: "Pago por consignación",
        value: "14",
    },
    FormaPagoListItem {
        label: "Condonación",
        value: "15",
    },
    FormaPagoListItem {
        label: "Compensación",
        value: "17",
    },
    FormaPagoListItem {
        label: "Novación",
        value: "23",
    },
    FormaPagoListItem {
        label: "Confusión",
        value: "24",
    },
    FormaPagoListItem {
        label: "Remisión de deuda",
        value: "25",
    },
    FormaPagoListItem {
        label: "Prescripción o caducidad",
        value: "26",
    },
    FormaPagoListItem {
        label: "A satisfacción del acreedor",
        value: "27",
    },
    FormaPagoListItem {
        label: "Tarjeta de débito",
        value: "28",
    },
    FormaPagoListItem {
        label: "Tarjeta de servicios",
        value: "29",
    },
    FormaPagoListItem {
        label: "Por definir",
        value: "99",
    },
];
