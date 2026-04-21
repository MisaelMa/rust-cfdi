//! Bindings OpenSSL usados por CLIR — stub.
pub mod openssl {
    pub mod pkcs8 {
        use thiserror::Error;
        #[derive(Debug, Error)]
        pub enum Pkcs8Error {
            #[error("not implemented")]
            NotImplemented,
        }
        pub fn parse_pkcs8(_der: &[u8]) -> Result<(), Pkcs8Error> {
            Err(Pkcs8Error::NotImplemented)
        }
    }
    pub mod x509 {
        use thiserror::Error;
        #[derive(Debug, Error)]
        pub enum X509Error {
            #[error("not implemented")]
            NotImplemented,
        }
        pub fn parse_x509(_der: &[u8]) -> Result<(), X509Error> {
            Err(X509Error::NotImplemented)
        }
    }
}

pub use openssl::pkcs8::*;
pub use openssl::x509::*;
