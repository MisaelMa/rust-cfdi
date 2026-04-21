//! Autenticación FIEL contra webservices SAT (token SOAP).
mod error;
mod sat_auth;
mod token_builder;
mod types;
mod xml_signer;

pub use error::SatAuthError;
pub use sat_auth::SatAuth;
pub use token_builder::{build_auth_token, build_signed_info_fragment, build_timestamp_fragment, BuildAuthTokenParams};
pub use types::{CredentialLike, SatToken};
pub use xml_signer::{canonicalize, sha256_digest};
