//! Proveedores PAC (timbrado, cancelación) — stub.
pub mod providers;
pub mod types;

pub use providers::finkok::FinkokProvider;
pub use types::{
    CancelacionPacResult, ConsultaEstatusResult, PacConfig, PacProvider, PacProviderType,
    TimbradoRequest, TimbradoResult,
};
