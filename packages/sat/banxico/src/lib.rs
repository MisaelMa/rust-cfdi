//! Cliente tipado para series SIE de Banxico (tipo de cambio).
mod client;
mod error;
mod types;

pub use client::BanxicoClient;
pub use error::BanxicoError;
pub use types::{serie_banxico, BanxicoConfig, Moneda, TipoCambio};
