//! Cadena original / XSLT — stub alineado a `@cfdi/transform`.
pub mod cadena_engine;
pub mod transform;
pub mod types;
pub mod xslt_parser;

pub use cadena_engine::{generate_cadena_original, normalize_space, opcional, requerido};
pub use transform::Transform;
pub use types::{AttrRule, ChildRule, ParsedTemplate, Rule, TemplateRegistry, XsltParseResult};
pub use xslt_parser::parse_xslt;
