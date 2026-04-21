use crate::constants::{FORBIDDEN_WORDS, REGEX_CURP, STATE};
use crate::get_check_digit::check_digit;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

mod get_check_digit {
    fn score_char(c: char) -> u32 {
        match c {
            '0'..='9' => c as u32 - b'0' as u32,
            'A'..='Z' => c as u32 - b'A' as u32 + 10,
            'Ñ' => 24,
            _ => 0,
        }
    }

    fn get_score(s: &str) -> u32 {
        s.chars()
            .enumerate()
            .map(|(i, ch)| score_char(ch) * (18 - i as u32))
            .sum()
    }

    pub fn check_digit(curp: &str) -> char {
        let base = &curp[..curp.len().saturating_sub(1)];
        let score = get_score(base);
        let m = score % 10;
        if m == 0 {
            '0'
        } else {
            std::char::from_digit(10 - m, 10).unwrap_or('0')
        }
    }
}

fn re_curp() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(REGEX_CURP).expect("REGEX_CURP"))
}

pub fn parse_input(input: &str) -> String {
    input
        .trim()
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

fn has_forbidden_words(curp: &str) -> bool {
    let prefix: String = curp.chars().take(4).collect();
    FORBIDDEN_WORDS.iter().any(|&w| w == prefix.as_str())
}

fn validate_date(curp: &str) -> bool {
    if curp.len() < 10 {
        return false;
    }
    let date_str = &curp[4..10];
    let yy: u32 = date_str[0..2].parse().unwrap_or(99);
    let mm: u32 = date_str[2..4].parse().unwrap_or(0);
    let dd: u32 = date_str[4..6].parse().unwrap_or(0);
    chrono::NaiveDate::from_ymd_opt(2000 + yy as i32, mm, dd).is_some()
        || chrono::NaiveDate::from_ymd_opt(1900 + yy as i32, mm, dd).is_some()
}

fn validate_state(curp: &str) -> bool {
    let state: String = curp.chars().skip(11).take(2).collect();
    STATE.iter().any(|&s| s == state.as_str())
}

fn validate_check_digit(curp: &str) -> bool {
    let digit = curp.chars().last().unwrap_or(' ');
    check_digit(curp) == digit
}

pub fn get_state(curp: &str) -> String {
    re_curp()
        .captures(curp)
        .and_then(|c| c.get(3))
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "0".into())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurpValidationLocalResult {
    pub is_valid: bool,
    pub rfc: String,
    pub error: Vec<String>,
}

pub fn validate_local(input: &str) -> CurpValidationLocalResult {
    let curp = parse_input(input);
    let mut errors = Vec::new();
    let m = re_curp().captures(&curp);
    let is_valid = m.is_some() && !has_forbidden_words(&curp);
    if !is_valid {
        errors.push("format or forbidden".into());
    }
    CurpValidationLocalResult {
        is_valid,
        rfc: curp.clone(),
        error: errors,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurpValidationResult {
    pub is_valid: bool,
    pub rfc: String,
}

/// Validación CURP alineada a reglas del paquete Node (formato, fecha, estado, dígito, palabras prohibidas).
pub fn validate(input: &str) -> CurpValidationResult {
    let curp = parse_input(input);
    let mut result = CurpValidationResult {
        is_valid: false,
        rfc: curp.clone(),
    };
    let m = re_curp().captures(&curp);
    if m.is_some()
        && !has_forbidden_words(&curp)
        && validate_date(&curp)
        && validate_state(&curp)
        && validate_check_digit(&curp)
    {
        result.is_valid = true;
    }
    result
}
