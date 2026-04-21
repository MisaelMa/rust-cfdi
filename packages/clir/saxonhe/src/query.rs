use thiserror::Error;

#[derive(Debug, Error)]
pub enum QueryError {
    #[error("not implemented")]
    NotImplemented,
}

pub struct Query;

impl Query {
    pub fn xpath_stub(&self, _xml: &str, _expr: &str) -> Result<String, QueryError> {
        Err(QueryError::NotImplemented)
    }
}
