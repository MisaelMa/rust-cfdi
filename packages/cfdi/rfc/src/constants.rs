pub const RFC_REGEXP: &str = r"^([A-ZÑ&]{3,4})([0-9]{6})([A-Z0-9]{3})$";
pub const INVALID_FORMAT_ERROR: &str = "INVALID_FORMAT";
pub const INVALID_DATE_ERROR: &str = "INVALID_DATE";
pub const INVALID_VERIFICATION_DIGIT_ERROR: &str = "INVALID_VERIFICATION_DIGIT";
pub const FORBIDDEN_WORD_ERROR: &str = "FORBIDDEN_WORD";

pub fn rfc_type_for_length(len: usize) -> Option<&'static str> {
    match len {
        12 => Some("company"),
        13 => Some("person"),
        _ => None,
    }
}

pub fn special_case_type(rfc: &str) -> Option<&'static str> {
    match rfc {
        "XEXX010101000" => Some("foreign"),
        "XAXX010101000" => Some("generic"),
        _ => None,
    }
}

pub const FORBIDDEN_WORD: &[&str] = &[
    "BUEI", "BUEY", "CACA", "CACO", "CAGA", "CAGO", "CAKA", "CAKO", "COGE", "COJA", "COJE", "COJI",
    "COJO", "CULO", "FETO", "GUEY", "JOTO", "KACA", "KACO", "KAGA", "KAGO", "KOGE", "KOJO", "KAKA",
    "KULO", "MAME", "MAMO", "MEAR", "MEAS", "MEON", "MION", "MOCO", "MULA", "PEDA", "PEDO", "PENE",
    "PUTA", "PUTO", "QULO", "RATA", "RUIN",
];
