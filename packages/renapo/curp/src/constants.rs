use serde::Serialize;

pub static REGEX_CURP: &str = r"[A-Z][AEIXOU][A-Z]{2}[0-9]{2}(0[1-9]|1[0-2])(0[1-9]|1[0-9]|2[0-9]|3[0-1])[HM](AS|BC|BS|CC|CS|CH|CL|CM|DF|DG|GT|GR|HG|JC|MC|MN|MS|NT|NL|OC|PL|QT|QR|SP|SL|SR|TC|TS|TL|VZ|YN|ZS|NE)[B-DF-HJ-NP-TV-Z]{3}[0-9A-Z][0-9]";

pub const INVALID_FORMAT_ERROR: &str = "INVALID_FORMAT";
pub const INVALID_DATE_ERROR: &str = "INVALID_DATE";
pub const INVALID_STATE_ERROR: &str = "INVALID_STATE";
pub const INVALID_CHECK_DIGIT_ERROR: &str = "INVALID_CHECK_DIGIT";
pub const FORBIDDEN_WORD_ERROR: &str = "FORBIDDEN_WORD";

pub const FORBIDDEN_WORDS: &[&str] = &[
    "BACA", "BAKA", "BUEI", "BUEY", "CACA", "CACO", "CAGA", "CAGO", "CAKA", "CAKO", "COGE", "COGI",
    "COJA", "COJE", "COJI", "COJO", "COLA", "CULO", "FALO", "FETO", "GETA", "GUEI", "GUEY", "JETA",
    "JOTO", "KACA", "KACO", "KAGA", "KAGO", "KAKA", "KAKO", "KOGE", "KOGI", "KOJA", "KOJE", "KOJI",
    "KOJO", "KOLA", "KULO", "LILO", "LOCA", "LOCO", "LOKA", "LOKO", "MAME", "MAMO", "MEAR", "MEAS",
    "MEON", "MIAR", "MION", "MOCO", "MOKO", "MULA", "MULO", "NACA", "NACO", "PEDA", "PEDO", "PENE",
    "PIPI", "PITO", "POPO", "PUTA", "PUTO", "QULO", "RATA", "ROBA", "ROBE", "ROBO", "RUIN", "SENO",
    "TETA", "VACA", "VAGA", "VAGO", "VAKA", "VUEI", "VUEY", "WUEI", "WUEY",
];

pub const STATE: &[&str] = &[
    "AS", "BC", "BS", "CC", "CL", "CM", "CS", "CH", "DF", "DG", "GT", "GR", "HG", "JC", "MC", "MN",
    "MS", "NT", "NL", "OC", "PL", "QT", "QR", "SP", "SL", "SR", "TC", "TS", "TL", "VZ", "YN", "ZS",
    "NE",
];

#[derive(Debug, Clone, Serialize)]
pub struct EstadoItem {
    pub value: &'static str,
    pub text: &'static str,
}

pub const ESTADO: &[EstadoItem] = &[
    EstadoItem { value: "AS", text: "Aguascalientes" },
    EstadoItem { value: "BC", text: "Baja California" },
    EstadoItem { value: "BS", text: "Baja California Sur" },
    EstadoItem { value: "CC", text: "Campeche" },
    EstadoItem { value: "CL", text: "Coahuila" },
    EstadoItem { value: "CM", text: "Colima" },
    EstadoItem { value: "CS", text: "Chiapas" },
    EstadoItem { value: "CH", text: "Chihuahua" },
    EstadoItem { value: "DF", text: "Ciudad de México" },
    EstadoItem { value: "DG", text: "Durango" },
    EstadoItem { value: "GT", text: "Guanajuato" },
    EstadoItem { value: "GR", text: "Guerrero" },
    EstadoItem { value: "HG", text: "Hidalgo" },
    EstadoItem { value: "JC", text: "Jalisco" },
    EstadoItem { value: "MC", text: "Estado de México" },
    EstadoItem { value: "MN", text: "Michoacán" },
    EstadoItem { value: "MS", text: "Morelos" },
    EstadoItem { value: "NT", text: "Nayarit" },
    EstadoItem { value: "NL", text: "Nuevo León" },
    EstadoItem { value: "OC", text: "Oaxaca" },
    EstadoItem { value: "PL", text: "Puebla" },
    EstadoItem { value: "QT", text: "Querétaro" },
    EstadoItem { value: "QR", text: "Quintana Roo" },
    EstadoItem { value: "SP", text: "San Luis Potosí" },
    EstadoItem { value: "SL", text: "Sinaloa" },
    EstadoItem { value: "SR", text: "Sonora" },
    EstadoItem { value: "TC", text: "Tabasco" },
    EstadoItem { value: "TS", text: "Tamaulipas" },
    EstadoItem { value: "TL", text: "Tlaxcala" },
    EstadoItem { value: "VZ", text: "Veracruz" },
    EstadoItem { value: "YN", text: "Yucatán" },
    EstadoItem { value: "ZS", text: "Zacatecas" },
    EstadoItem {
        value: "NE",
        text: "Nacido en el extranjero",
    },
];
