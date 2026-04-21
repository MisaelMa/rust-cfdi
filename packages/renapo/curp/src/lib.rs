//! Validación y utilidades CURP (RENAPO).
pub mod constants;
pub mod curp;
pub mod error;
pub mod gob;

pub use constants::*;
pub use curp::{get_state, validate, validate_local, CurpValidationResult, CurpValidationLocalResult};
pub use error::CurpError;
pub use gob::GobCurpService;

pub mod curp_mod {
    pub use crate::curp::*;
}

pub mod gob_mod {
    pub use crate::gob::*;
}
