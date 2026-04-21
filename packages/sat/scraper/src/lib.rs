//! Portal SAT (scraping / automatización) — stub.
pub mod types;

pub use sat_portal::SatPortal;

pub mod sat_portal {
    use thiserror::Error;
    #[derive(Debug, Error)]
    pub enum ScraperError {
        #[error("not implemented")]
        NotImplemented,
    }
    #[derive(Debug, Default)]
    pub struct SatPortal;
    impl SatPortal {
        pub async fn login_stub(&self) -> Result<(), ScraperError> {
            Err(ScraperError::NotImplemented)
        }
    }
}
