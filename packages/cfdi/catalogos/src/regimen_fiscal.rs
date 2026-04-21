use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct RegimenPersonType {
    pub fisica: &'static str,
    pub moral: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegimenFiscalItem {
    pub value: u16,
    pub descripcion: &'static str,
    pub start_date: &'static str,
    pub ending_date: &'static str,
    pub person_type: RegimenPersonType,
}

/// Lista de regímenes fiscales (catálogo SAT, versión alineada al paquete Node).
pub const REGIMEN_FISCAL_LIST: &[RegimenFiscalItem] = &[
    RegimenFiscalItem {
        value: 601,
        descripcion: "General de Ley Personas Morales",
        ending_date: "",
        person_type: RegimenPersonType {
            fisica: "No",
            moral: "Sí",
        },
        start_date: "12/11/2016",
    },
    RegimenFiscalItem {
        value: 603,
        descripcion: "Personas Morales con Fines no Lucrativos",
        ending_date: "",
        person_type: RegimenPersonType {
            fisica: "No",
            moral: "Sí",
        },
        start_date: "12/11/2016",
    },
    RegimenFiscalItem {
        value: 605,
        descripcion: "Sueldos y Salarios e Ingresos Asimilados a Salarios",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 606,
        descripcion: "Arrendamiento",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 607,
        descripcion: "Régimen de Enajenación o Adquisición de Bienes",
        person_type: RegimenPersonType {
            fisica: "No",
            moral: "Sí",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 608,
        descripcion: "Demás ingresos",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 609,
        descripcion: "Consolidación",
        person_type: RegimenPersonType {
            fisica: "No",
            moral: "Sí",
        },
        start_date: "12/11/2016",
        ending_date: "31/12/2019",
    },
    RegimenFiscalItem {
        value: 610,
        descripcion:
            "Residentes en el Extranjero sin Establecimiento Permanente en México",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "Sí",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 611,
        descripcion: "Ingresos por Dividendos (socios y accionistas)",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 612,
        descripcion: "Personas Físicas con Actividades Empresariales y Profesionales",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 614,
        descripcion: "Ingresos por intereses",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 615,
        descripcion: "Régimen de los ingresos por obtención de premios",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 616,
        descripcion: "Sin obligaciones fiscales",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 620,
        descripcion:
            "Sociedades Cooperativas de Producción que optan por diferir sus ingresos",
        person_type: RegimenPersonType {
            fisica: "No",
            moral: "Sí",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 621,
        descripcion: "Incorporación Fiscal",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 622,
        descripcion: "Actividades Agrícolas, Ganaderas, Silvícolas y Pesqueras",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "Sí",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 623,
        descripcion: "Opcional para Grupos de Sociedades",
        person_type: RegimenPersonType {
            fisica: "No",
            moral: "Sí",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 624,
        descripcion: "Coordinados",
        person_type: RegimenPersonType {
            fisica: "No",
            moral: "Sí",
        },
        start_date: "12/11/2016",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 625,
        descripcion:
            "Régimen de las Actividades Empresariales con ingresos a través de Plataformas Tecnológicas",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "01/06/2020",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 628,
        descripcion: "Hidrocarburos",
        person_type: RegimenPersonType {
            fisica: "No",
            moral: "Sí",
        },
        start_date: "01/01/2024",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 629,
        descripcion:
            "De los Regímenes Fiscales Preferentes y de las Empresas Multinacionales",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "01/01/2024",
        ending_date: "",
    },
    RegimenFiscalItem {
        value: 630,
        descripcion: "Enajenación de acciones en bolsa de valores",
        person_type: RegimenPersonType {
            fisica: "Sí",
            moral: "No",
        },
        start_date: "01/01/2024",
        ending_date: "",
    },
];
