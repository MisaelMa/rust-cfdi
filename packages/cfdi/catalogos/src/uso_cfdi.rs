use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UsoCfdi {
    #[serde(rename = "G01")]
    AdquisicionMercancias,
    #[serde(rename = "G02")]
    DevolucionesDescuentosBonificaciones,
    #[serde(rename = "G03")]
    GastosEnGeneral,
    #[serde(rename = "I01")]
    Construcciones,
    #[serde(rename = "I02")]
    MobiliarioYEquipoDeOficina,
    #[serde(rename = "I03")]
    EquipoDeTransporte,
    #[serde(rename = "I04")]
    EquipoDeComputo,
    #[serde(rename = "I05")]
    DadosTroquelesHerramental,
    #[serde(rename = "I06")]
    ComunicacionesTelefonicas,
    #[serde(rename = "I07")]
    ComunicacionesSatelitales,
    #[serde(rename = "I08")]
    OtraMaquinaria,
    #[serde(rename = "D01")]
    HonorariosMedicos,
    #[serde(rename = "D02")]
    GastosMedicosPorIncapacidad,
    #[serde(rename = "D03")]
    GastosFunerales,
    #[serde(rename = "D04")]
    Donativos,
    #[serde(rename = "D05")]
    InteresesPorCreditosHipotecarios,
    #[serde(rename = "D06")]
    AportacionesVoluntariasSar,
    #[serde(rename = "D07")]
    PrimaSegurosGastosMedicos,
    #[serde(rename = "D08")]
    GastosTransportacionEscolar,
    #[serde(rename = "D09")]
    CuentasAhorroPensiones,
    #[serde(rename = "D10")]
    ServiciosEducativos,
    #[serde(rename = "P01")]
    PorDefinir,
    #[serde(rename = "S01")]
    SinEfectosFiscales,
    #[serde(rename = "CP01")]
    Pagos,
    #[serde(rename = "CN01")]
    Nomina,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsoCfdiListItem {
    pub value: &'static str,
    pub label: &'static str,
}

pub const USO_CFDI_LIST: &[UsoCfdiListItem] = &[
    UsoCfdiListItem {
        value: "G01",
        label: "Adquisición de mercancias",
    },
    UsoCfdiListItem {
        value: "G02",
        label: "Devoluciones, descuentos o bonificaciones",
    },
    UsoCfdiListItem {
        value: "G03",
        label: "Gastos en general",
    },
    UsoCfdiListItem {
        value: "I01",
        label: "Construcciones",
    },
    UsoCfdiListItem {
        value: "I02",
        label: "Mobilario y equipo de oficina por inversiones",
    },
    UsoCfdiListItem {
        value: "I03",
        label: "Equipo de transporte",
    },
    UsoCfdiListItem {
        value: "I04",
        label: "Equipo de computo y accesorios",
    },
    UsoCfdiListItem {
        value: "I05",
        label: "Dados, troqueles, moldes, matrices y herramental",
    },
    UsoCfdiListItem {
        value: "I06",
        label: "Comunicaciones telefónicas",
    },
    UsoCfdiListItem {
        value: "I07",
        label: "Comunicaciones satelitales",
    },
    UsoCfdiListItem {
        value: "I08",
        label: "Otra maquinaria y equipo",
    },
    UsoCfdiListItem {
        value: "D01",
        label: "Honorarios médicos, dentales y gastos hospitalarios.",
    },
    UsoCfdiListItem {
        value: "D02",
        label: "Gastos médicos por incapacidad o discapacidad",
    },
    UsoCfdiListItem {
        value: "D03",
        label: "Gastos funerales.",
    },
    UsoCfdiListItem {
        value: "D04",
        label: "Donativos.",
    },
    UsoCfdiListItem {
        value: "D05",
        label:
            "Intereses reales efectivamente pagados por créditos hipotecarios (casa habitación).",
    },
    UsoCfdiListItem {
        value: "D06",
        label: "Aportaciones voluntarias al SAR.",
    },
    UsoCfdiListItem {
        value: "D07",
        label: "Primas por seguros de gastos médicos.",
    },
    UsoCfdiListItem {
        value: "D08",
        label: "Gastos de transportación escolar obligatoria.",
    },
    UsoCfdiListItem {
        value: "D09",
        label:
            "Depósitos en cuentas para el ahorro, primas que tengan como base planes de pensiones.",
    },
    UsoCfdiListItem {
        value: "D10",
        label: "Pagos por servicios educativos (colegiaturas)",
    },
    UsoCfdiListItem {
        value: "P01",
        label: "Por definir",
    },
];
