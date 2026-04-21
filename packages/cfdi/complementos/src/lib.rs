//! Complementos CFDI 4.0 — módulos alineados al índice Node (`packages/cfdi/complementos`).
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ComplementosError {
    #[error("not implemented")]
    NotImplemented,
}

macro_rules! stub_mod {
    ($name:ident) => {
        pub mod $name {
            use super::ComplementosError;
            use serde::{Deserialize, Serialize};
            #[derive(Debug, Clone, Serialize, Deserialize)]
            pub struct Stub;
            pub fn placeholder() -> Result<(), ComplementosError> {
                Err(ComplementosError::NotImplemented)
            }
        }
    };
}

stub_mod!(aerolineas);
stub_mod!(cartaporte20);
stub_mod!(cartaporte30);
stub_mod!(cartaporte31);
stub_mod!(cce11);
stub_mod!(comercioexterior20);
stub_mod!(consumodecombustibles11);
stub_mod!(decreto);
stub_mod!(destruccion);
stub_mod!(detallista);
stub_mod!(divisas);
stub_mod!(donat);
stub_mod!(ecc12);
stub_mod!(gceh);
stub_mod!(iedu);
stub_mod!(ieeh);
stub_mod!(implocal);
stub_mod!(ine);
stub_mod!(leyendasfisc);
stub_mod!(nomina12);
stub_mod!(notariospublicos);
stub_mod!(obrasarte);
stub_mod!(pagoenespecie);
stub_mod!(pago20);
stub_mod!(pfic);
stub_mod!(registrofiscal);
stub_mod!(servicioparcial);
stub_mod!(spei);
stub_mod!(tfd);
stub_mod!(tpe);
stub_mod!(valesdedespensa);
stub_mod!(vehiculousado);
stub_mod!(ventavehiculos);

pub mod tags {
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ComplementoTag(pub String);
}
