//! Source-directory installation routed to runtime providers.

use std::path::Path;

use serde_json::{Value, json};

use crate::addons::runtime::protocol::invoke;
use crate::addons::runtime::provider::providers;

/// Installs a source directory when any runtime provider claims it.
pub fn install_source(
    dir: &Path,
    label: &str,
    name: &str,
    sha256: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
) -> Result<bool, String> {
    for provider in providers() {
        let result = invoke(
            &provider,
            "install_source",
            json!({
                "dir": dir.display().to_string(),
                "label": label,
                "name": name,
                "sha256": sha256,
                "dest_dir": dest_dir.display().to_string(),
                "prefix": prefix,
            }),
        )?;
        let handled = result
            .get("handled")
            .and_then(Value::as_bool)
            .ok_or_else(|| {
                format!(
                    "Runtime layer '{}' returned an invalid install_source response",
                    provider.layer
                )
            })?;
        if handled {
            return Ok(true);
        }
    }
    Ok(false)
}
