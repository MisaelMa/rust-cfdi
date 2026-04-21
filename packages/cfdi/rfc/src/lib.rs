//! Validación y tipo de valor para RFC mexicano.
mod check_digit;
mod constants;
mod faker;
mod rfc;
mod value;

pub use check_digit::check_digit;
pub use constants::*;
pub use faker::RfcFaker;
pub use rfc::{get_type, has_forbidden_words, validate, RfcValidationResult};
pub use value::{InvalidRfcError, Rfc};

pub mod rfc_mod {
    pub use crate::rfc::*;
}
