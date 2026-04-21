//! Limpieza de XML CFDI (solo contenido SAT).
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CleanerError {
    #[error("not implemented")]
    NotImplemented,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CfdiCleaner;

impl CfdiCleaner {
    pub fn clean(&self, xml: &str) -> Result<String, CleanerError> {
        Ok(xml.to_string())
    }

    pub fn clean_file(&self, _path: &std::path::Path) -> Result<String, CleanerError> {
        Err(CleanerError::NotImplemented)
    }
}

pub mod cleaners {
    use super::CleanerError;
    pub fn remove_addenda(xml: &str) -> Result<String, CleanerError> {
        Ok(xml.to_string())
    }
    pub fn collapse_whitespace(xml: &str) -> String {
        xml.to_string()
    }
    pub fn remove_non_sat_nodes(xml: &str) -> String {
        xml.to_string()
    }
    pub fn remove_non_sat_namespaces(xml: &str) -> String {
        xml.to_string()
    }
    pub fn remove_non_sat_schema_locations(xml: &str) -> String {
        xml.to_string()
    }
    pub fn remove_stylesheet_attributes(xml: &str) -> String {
        xml.to_string()
    }
}
