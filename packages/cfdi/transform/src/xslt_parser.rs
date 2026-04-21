use crate::types::XsltParseResult;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum XsltParseError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn parse_xslt(_xslt: &str) -> Result<XsltParseResult, XsltParseError> {
    Err(XsltParseError::NotImplemented)
}
