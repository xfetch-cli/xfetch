use super::document::Catalog;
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

pub(super) fn load(kind: crate::addons::model::AddonKind) -> Result<Catalog, String> {
    load_source(&catalog_source(kind))
}

pub(super) fn load_source(source: &str) -> Result<Catalog, String> {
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

fn catalog_source(kind: crate::addons::model::AddonKind) -> String {
    use crate::addons::model::AddonKind;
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

pub(super) fn parse(body: &str) -> Result<Catalog, serde_json::Error> {
    serde_json::from_str(body)
}
