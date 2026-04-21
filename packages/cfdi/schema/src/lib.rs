//! Procesamiento XSD / esquemas CFDI — stub.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SchemaError {
    #[error("not implemented")]
    NotImplemented,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CfdiSchema;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CfdiXsd;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogProcess;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoaderOptions {
    pub base_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XSDLoader;

pub fn xsd_loader() -> XSDLoader {
    XSDLoader
}

pub trait IXsdProcessor {
    fn process(&self, _xml: &str) -> Result<(), SchemaError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseXsdProcessor;

impl IXsdProcessor for BaseXsdProcessor {
    fn process(&self, _xml: &str) -> Result<(), SchemaError> {
        Err(SchemaError::NotImplemented)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XmlUtils;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XsdConstants;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingOptions;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingResult {
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XsdGenerationConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XmlElementOptions;

pub type XsdNamespaces = std::collections::HashMap<String, String>;
pub type SchemaLocations = Vec<String>;

pub struct ProcessorFactory;

impl ProcessorFactory {
    pub fn create() -> Result<BaseXsdProcessor, SchemaError> {
        Err(SchemaError::NotImplemented)
    }
}

pub fn create_cfdi_processor() -> Result<BaseXsdProcessor, SchemaError> {
    Err(SchemaError::NotImplemented)
}

pub fn create_catalog_processor() -> Result<BaseXsdProcessor, SchemaError> {
    Err(SchemaError::NotImplemented)
}

pub fn process_xsd(_input: &str) -> Result<ProcessingResult, SchemaError> {
    Err(SchemaError::NotImplemented)
}
