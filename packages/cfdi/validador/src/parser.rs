use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("not implemented")]
    NotImplemented,
}

pub fn parse_xml(_xml: &str) -> Result<serde_json::Value, ParseError> {
    Err(ParseError::NotImplemented)
}
