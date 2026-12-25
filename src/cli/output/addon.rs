use crate::addons::model::{AddonEntry, AddonKind};
use crate::error::XFetchError;
use serde::Serialize;

use super::JSON_SCHEMA_VERSION;
use super::print::print_json;

#[derive(Debug, Serialize)]
pub struct AddonJson {
    pub kind: String,
    pub name: String,
    pub path: String,
    pub runtime: String,
    pub manifest_kind: String,
    pub version: Option<String>,
    pub description: Option<String>,
    pub enabled: bool,
    pub capabilities: Vec<String>,
    pub limits: Option<String>,
    pub config: Vec<String>,
    pub manifest_source: Option<String>,
    pub installed_source: Option<String>,
}

impl AddonJson {
    pub fn from_entry(entry: &AddonEntry) -> Self {
        Self {
            kind: entry.kind.label().to_string(),
            name: entry.name.clone(),
            path: entry.path.display().to_string(),
            runtime: entry.runtime.as_str().to_string(),
            manifest_kind: entry.manifest_kind().to_string(),
            version: entry.version().map(str::to_string),
            description: entry.description().map(str::to_string),
            enabled: entry.enabled,
            capabilities: entry.capability_lines(),
            limits: entry.limits_line(),
            config: entry.config_snippet(),
            manifest_source: entry.manifest_source.clone(),
            installed_source: entry.receipt.as_ref().map(|receipt| receipt.source.clone()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AddonListJson {
    pub schema_version: u32,
    pub kind: String,
    pub addons: Vec<AddonJson>,
}

#[derive(Debug, Serialize)]
pub struct AddonInfoJson {
    pub schema_version: u32,
    #[serde(flatten)]
    pub addon: AddonJson,
}

pub fn print_addon_list_json(kind: AddonKind, entries: &[AddonEntry]) -> Result<(), XFetchError> {
    print_json(&AddonListJson {
        schema_version: JSON_SCHEMA_VERSION,
        kind: kind.label().to_string(),
        addons: entries.iter().map(AddonJson::from_entry).collect(),
    })
}

pub fn print_addon_info_json(entry: &AddonEntry) -> Result<(), XFetchError> {
    print_json(&AddonInfoJson {
        schema_version: JSON_SCHEMA_VERSION,
        addon: AddonJson::from_entry(entry),
    })
}
