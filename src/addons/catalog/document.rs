use serde::{Deserialize, Serialize};

/// One ordered category route in a central layer catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogRoute {
    pub category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<u32>,
}

/// A repository catalog document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalog_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_category: Option<String>,
    #[serde(default)]
    pub routes: Vec<CatalogRoute>,
    #[serde(default)]
    pub entries: Vec<super::entry::CatalogEntry>,
}

fn default_schema_version() -> u32 {
    1
}
