//! Construcción / serialización XML CFDI — stub.
pub mod cfdi;
pub mod concepto;
pub mod emisor;
pub mod impuestos;
pub mod receptor;
pub mod relacionado;
pub mod types;

pub use concepto::Concepto;
pub use emisor::Emisor;
pub use impuestos::Impuestos;
pub use receptor::Receptor;
pub use relacionado::CfdiRelacionado;

pub type Concepts = Concepto;
