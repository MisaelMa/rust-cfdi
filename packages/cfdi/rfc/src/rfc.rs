use crate::check_digit;
use crate::constants::{special_case_type, FORBIDDEN_WORD, RFC_REGEXP};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RfcValidationResult {
    pub is_valid: bool,
    #[serde(rename = "type")]
    pub r#type: String,
    pub rfc: String,
}

fn rfc_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(RFC_REGEXP).expect("RFC_REGEXP"))
}

pub fn parse_input(input: &str) -> String {
    input
        .trim()
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == 'Ñ' || *c == '&')
        .collect()
}

pub fn has_forbidden_words(rfc: &str) -> bool {
    let prefix: String = rfc.chars().take(4).collect();
    FORBIDDEN_WORD.iter().any(|&w| w == prefix.as_str())
}

pub fn get_type(rfc: &str) -> String {
    special_case_type(rfc)
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            crate::constants::rfc_type_for_length(rfc.len())
                .unwrap_or("")
                .to_string()
        })
}

fn validate_date(rfc: &str) -> bool {
    if rfc.len() < 9 {
        return false;
    }
    let body = &rfc[..rfc.len() - 3];
    if body.len() < 6 {
        return false;
    }
    let date_str = &body[body.len() - 6..];
    if date_str.len() != 6 {
        return false;
    }
    let yy: u32 = date_str[0..2].parse().unwrap_or(99);
    let mm: u32 = date_str[2..4].parse().unwrap_or(0);
    let dd: u32 = date_str[4..6].parse().unwrap_or(0);
    if !(1..=12).contains(&mm) || !(1..=31).contains(&dd) {
        return false;
    }
    let year = 2000 + yy;
    chrono::NaiveDate::from_ymd_opt(year as i32, mm, dd).is_some()
        || chrono::NaiveDate::from_ymd_opt(1900 + yy as i32, mm, dd).is_some()
}

fn validate_verification_digit(rfc: &str) -> bool {
    let digit = rfc.chars().last().unwrap_or(' ');
    let expected = check_digit(rfc);
    digit == expected
}

pub fn validate(input: &str) -> RfcValidationResult {
    let curp = parse_input(input);
    let mut result = RfcValidationResult {
        is_valid: false,
        r#type: String::new(),
        rfc: curp.clone(),
    };
    let has_valid_format = rfc_regex().is_match(&curp);
    if has_valid_format
        && validate_date(&curp)
        && validate_verification_digit(&curp)
        && !has_forbidden_words(&curp)
    {
        result.is_valid = true;
        result.r#type = get_type(&curp);
    }
    result
}
