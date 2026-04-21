//! Descarga de recursos públicos SAT (XSD, catálogos) — stub.
pub use sat_resources::SatResources;

pub mod sat_resources {
    use thiserror::Error;
    #[derive(Debug, Error)]
    pub enum ResourcesError {
        #[error("not implemented")]
        NotImplemented,
    }
    #[derive(Debug, Default)]
    pub struct SatResources;
    impl SatResources {
        pub async fn fetch_xsd(&self, _url: &str) -> Result<Vec<u8>, ResourcesError> {
            Err(ResourcesError::NotImplemented)
        }
    }
}
