use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaxonError {
    #[error("not implemented")]
    NotImplemented,
}

pub struct Transform;

impl Transform {
    pub fn apply_stylesheet(&self, _xml: &str, _xslt: &str) -> Result<String, SaxonError> {
        Err(SaxonError::NotImplemented)
    }
}
