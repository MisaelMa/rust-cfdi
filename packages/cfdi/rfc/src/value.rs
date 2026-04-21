use crate::constants::special_case_type;
use crate::rfc::validate;
use chrono::Datelike;
use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("'{0}' is not a valid RFC")]
pub struct InvalidRfcError(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rfc(String);

impl Rfc {
    pub fn of(rfc: &str) -> Result<Self, InvalidRfcError> {
        let normalized = rfc.trim().to_uppercase();
        if special_case_type(&normalized).is_some() {
            return Ok(Rfc(normalized));
        }
        let result = validate(rfc);
        if !result.is_valid {
            return Err(InvalidRfcError(rfc.to_string()));
        }
        Ok(Rfc(result.rfc))
    }

    pub fn parse(rfc: &str) -> Option<Self> {
        Self::of(rfc).ok()
    }

    pub fn is_valid(rfc: &str) -> bool {
        let normalized = rfc.trim().to_uppercase();
        if special_case_type(&normalized).is_some() {
            return true;
        }
        validate(rfc).is_valid
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_fisica(&self) -> bool {
        self.0.len() == 13 && !self.is_generic() && !self.is_foreign()
    }

    pub fn is_moral(&self) -> bool {
        self.0.len() == 12
    }

    pub fn is_generic(&self) -> bool {
        self.0 == "XAXX010101000"
    }

    pub fn is_foreign(&self) -> bool {
        self.0 == "XEXX010101000"
    }

    /// Fecha de nacimiento/constitución (YYMMDD) como `(año_completo, mes, día)` si aplica.
    pub fn obtain_date(&self) -> Option<(i32, u32, u32)> {
        if self.is_generic() || self.is_foreign() {
            return None;
        }
        let date_str = if self.0.len() == 12 {
            &self.0[3..9]
        } else {
            &self.0[4..10]
        };
        let yy: i32 = date_str[0..2].parse().ok()?;
        let mm: u32 = date_str[2..4].parse().ok()?;
        let dd: u32 = date_str[4..6].parse().ok()?;
        let current_yy = (chrono::Utc::now().year() % 100) as i32;
        let century = if yy <= current_yy { 2000 } else { 1900 };
        let year = century + yy;
        chrono::NaiveDate::from_ymd_opt(year, mm, dd)?;
        Some((year, mm, dd))
    }

    pub fn equals(&self, other: &Rfc) -> bool {
        self.0 == other.0
    }
}

impl fmt::Display for Rfc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
