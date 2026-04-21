//! Generación de representación impresa CFDI — stub.
pub mod types;

pub const PDF_VERSION: &str = "1.0";

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PdfError {
    #[error("not implemented")]
    NotImplemented,
}

pub async fn render_stub() -> Result<Vec<u8>, PdfError> {
    Err(PdfError::NotImplemented)
}
