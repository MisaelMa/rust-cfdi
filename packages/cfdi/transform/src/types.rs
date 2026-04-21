use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttrRule {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChildRule {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Rule {
    Attr(AttrRule),
    Child(ChildRule),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTemplate {
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TemplateRegistry;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XsltParseResult {
    pub templates: Vec<ParsedTemplate>,
}
