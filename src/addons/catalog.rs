//! Remote addon catalogs used by `search` and `available`.
//!
//! Each addon repository publishes an `index.json` at its root. The catalog is
//! intentionally small: it only carries the metadata needed to discover an
//! addon before installing it. Installation still uses the repository and
//! manifest, so the catalog cannot grant capabilities by itself.

use crate::addons::model::AddonKind;
use serde::{Deserialize, Serialize};
use std::fs;
use std::time::Duration;

/// Maximum catalog size accepted from a remote source.
const CATALOG_LIMIT: u64 = 2 * 1024 * 1024;

/// Default raw catalog URL for each repository.
const PLUGIN_CATALOG: &str = "https://raw.githubusercontent.com/xfetch-cli/plugins/main/index.json";
const EFFECT_CATALOG: &str = "https://raw.githubusercontent.com/xfetch-cli/effects/main/index.json";
const EXTENSION_CATALOG: &str =
    "https://raw.githubusercontent.com/xfetch-cli/extensions/main/index.json";
const COMMAND_CATALOG: &str =
    "https://raw.githubusercontent.com/xfetch-cli/commands/main/index.json";
// Central routing catalog for the xfetch-layers organization. The core reads
// the ordered routes and then each category index; flat catalogs with entries
// and no routes keep working for local testing.
const LAYER_CATALOG: &str =
    "https://raw.githubusercontent.com/xfetch-layers/catalog/main/index.json";

/// One addon advertised by a repository catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_runtime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<serde_json::Value>,
    /// Repository URL override; the installer falls back to its family default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Optional tag, branch or commit to build from.
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// SDK version used by the addon, for diagnostics and receipts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
    /// Minimum xfetch core version required by the addon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_xfetch_version: Option<String>,
    /// Category route that owns this layer when the catalog is routed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

impl CatalogEntry {
    pub fn install_name(&self) -> &str {
        self.install.as_deref().unwrap_or(&self.name)
    }

    fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let query = query.to_ascii_lowercase();
        let haystack = [
            self.name.as_str(),
            self.description.as_str(),
            self.kind.as_deref().unwrap_or_default(),
            self.runtime.as_deref().unwrap_or_default(),
            self.category.as_deref().unwrap_or_default(),
        ];
        haystack
            .iter()
            .any(|value| value.to_ascii_lowercase().contains(&query))
    }
}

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
    pub entries: Vec<CatalogEntry>,
}

fn default_schema_version() -> u32 {
    1
}

/// Fetches the catalog for `kind` and filters it by `query`.
pub fn search(kind: AddonKind, query: &str) -> Result<Vec<CatalogEntry>, String> {
    Ok(entries_for(kind)?
        .into_iter()
        .filter(|entry| entry.matches(query))
        .collect())
}

/// Returns every entry in the catalog for `kind`.
pub fn all(kind: AddonKind) -> Result<Vec<CatalogEntry>, String> {
    entries_for(kind)
}

/// Finds one catalog entry by its package name or install name.
pub fn find(kind: AddonKind, name: &str) -> Result<Option<CatalogEntry>, String> {
    if kind == AddonKind::Layer {
        return find_layer(name);
    }
    Ok(load(kind)?
        .entries
        .into_iter()
        .filter(|entry| entry_matches_kind(kind, entry))
        .find(|entry| entry.name == name || entry.install_name() == name))
}

fn entries_for(kind: AddonKind) -> Result<Vec<CatalogEntry>, String> {
    if kind == AddonKind::Layer {
        return layer_entries();
    }
    Ok(load(kind)?
        .entries
        .into_iter()
        .filter(|entry| entry_matches_kind(kind, entry))
        .collect())
}

fn layer_entries() -> Result<Vec<CatalogEntry>, String> {
    let central = load(AddonKind::Layer)?;
    if central.routes.is_empty() {
        return Ok(central
            .entries
            .into_iter()
            .filter(|entry| entry_matches_kind(AddonKind::Layer, entry))
            .collect());
    }

    let mut entries = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for route in &central.routes {
        let Some(index) = route.index.as_deref() else {
            crate::runtime::warn(format!(
                "Layer route '{}' has no index; skipped.",
                route.category
            ));
            continue;
        };
        let catalog = match load_source(index) {
            Ok(catalog) => catalog,
            Err(err) => {
                crate::runtime::warn(format!("Layer route '{}' skipped: {}", route.category, err));
                continue;
            }
        };
        for mut entry in catalog.entries {
            if !entry_matches_kind(AddonKind::Layer, &entry) {
                continue;
            }
            apply_route(route, &mut entry);
            if !seen.insert(entry.name.clone()) {
                return Err(format!(
                    "Duplicate layer '{}' across catalog routes.",
                    entry.name
                ));
            }
            entries.push(entry);
        }
    }
    Ok(entries)
}

fn find_layer(name: &str) -> Result<Option<CatalogEntry>, String> {
    let central = load(AddonKind::Layer)?;
    if central.routes.is_empty() {
        return Ok(central
            .entries
            .into_iter()
            .filter(|entry| entry_matches_kind(AddonKind::Layer, entry))
            .find(|entry| entry.name == name || entry.install_name() == name));
    }

    for route in &central.routes {
        let Some(index) = route.index.as_deref() else {
            continue;
        };
        let catalog = match load_source(index) {
            Ok(catalog) => catalog,
            Err(err) => {
                crate::runtime::warn(format!("Layer route '{}' skipped: {}", route.category, err));
                continue;
            }
        };
        if let Some(mut entry) = catalog
            .entries
            .into_iter()
            .filter(|entry| entry_matches_kind(AddonKind::Layer, entry))
            .find(|entry| entry.name == name || entry.install_name() == name)
        {
            apply_route(route, &mut entry);
            return Ok(Some(entry));
        }
    }
    Ok(None)
}

fn apply_route(route: &CatalogRoute, entry: &mut CatalogEntry) {
    if entry.category.is_none() {
        entry.category = Some(route.category.clone());
    }
    if entry.repo.is_none() {
        entry.repo = route.repo.clone();
    }
}

/// Prints search results as a readable list or JSON.
pub fn print_search(kind: AddonKind, query: Option<&str>, json: bool) -> Result<(), String> {
    let query = query.unwrap_or("");
    let entries = search(kind, query)?;

    if json {
        let body = serde_json::to_string_pretty(&entries)
            .map_err(|err| format!("Failed to serialize catalog results: {}", err))?;
        println!("{}", body);
        return Ok(());
    }

    if entries.is_empty() {
        if query.is_empty() {
            println!("No {} available in the catalog.", kind.plural_label());
        } else {
            println!("No {} matched '{}'.", kind.plural_label(), query);
        }
        return Ok(());
    }

    println!("Available {}:", kind.plural_label());
    for entry in entries {
        let version = entry.version.as_deref().unwrap_or("-");
        let entry_kind = entry.kind.as_deref().unwrap_or(kind.label());
        let runtime = entry.runtime.as_deref().unwrap_or("unknown");
        println!(
            "  {}  ({}, {}, v{})",
            entry.name, entry_kind, runtime, version
        );
        if !entry.description.is_empty() {
            println!("    {}", entry.description);
        }
        if let Some(category) = &entry.category {
            println!("    category: {}", category);
        }
        println!(
            "    install: {}",
            install_command(kind, entry.install_name())
        );
    }
    Ok(())
}

fn entry_matches_kind(kind: AddonKind, entry: &CatalogEntry) -> bool {
    match kind {
        AddonKind::Layer => entry.kind.as_deref() == Some("layer"),
        AddonKind::Command => entry.kind.as_deref() != Some("layer"),
        _ => true,
    }
}

fn install_command(kind: AddonKind, name: &str) -> String {
    match kind {
        AddonKind::Plugin => format!("xfetch plugin install {}", name),
        AddonKind::Effect => format!("xfetch effects install {}", name),
        AddonKind::Extension => format!("xfetch extension install {}", name),
        AddonKind::Command => format!("xfetch command install {}", name),
        AddonKind::Layer => format!("xfetch layer install {}", name),
    }
}

fn load(kind: AddonKind) -> Result<Catalog, String> {
    load_source(&catalog_source(kind))
}

fn load_source(source: &str) -> Result<Catalog, String> {
    let body = if source.starts_with("http://") || source.starts_with("https://") {
        fetch_remote(source)?
    } else {
        fs::read_to_string(source)
            .map_err(|err| format!("Failed to read catalog '{}': {}", source, err))?
    };
    let catalog = parse(&body).map_err(|err| format!("Invalid catalog '{}': {}", source, err))?;
    if catalog.schema_version != 1 {
        return Err(format!(
            "Unsupported catalog schema version {} in '{}'",
            catalog.schema_version, source
        ));
    }
    Ok(catalog)
}

fn catalog_source(kind: AddonKind) -> String {
    let (env_name, default) = match kind {
        AddonKind::Plugin => ("XFETCH_PLUGIN_INDEX", PLUGIN_CATALOG),
        AddonKind::Effect => ("XFETCH_EFFECT_INDEX", EFFECT_CATALOG),
        AddonKind::Extension => ("XFETCH_EXTENSION_INDEX", EXTENSION_CATALOG),
        AddonKind::Command => ("XFETCH_COMMAND_INDEX", COMMAND_CATALOG),
        AddonKind::Layer => ("XFETCH_LAYER_INDEX", LAYER_CATALOG),
    };
    std::env::var(env_name).unwrap_or_else(|_| default.to_string())
}

fn fetch_remote(source: &str) -> Result<String, String> {
    if crate::runtime::offline() {
        return Err("network access is disabled by --offline".to_string());
    }
    crate::net::require_secure_url(source)?;
    let mut response = ureq::get(source)
        .config()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .call()
        .map_err(|err| format!("Failed to fetch catalog '{}': {}", source, err))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!(
            "Failed to fetch catalog '{}': HTTP {}",
            source, status
        ));
    }
    response
        .body_mut()
        .with_config()
        .limit(CATALOG_LIMIT)
        .read_to_string()
        .map_err(|err| format!("Failed to read catalog '{}': {}", source, err))
}

fn parse(body: &str) -> Result<Catalog, serde_json::Error> {
    serde_json::from_str(body)
}

#[cfg(test)]
mod tests;
