//! Local guest artifact installation.

use std::path::Path;

use serde_json::json;

use crate::addons::runtime::operations::confirm::expect_installed;
use crate::addons::runtime::protocol::invoke;
use crate::addons::runtime::provider::provider_for_path;

/// Installs a local guest artifact through the provider that handles it.
pub fn install_file(
    artifact: &Path,
    sha256: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
    name: &str,
    label: &str,
) -> Result<(), String> {
    let provider = provider_for_path(artifact).ok_or_else(|| {
        format!(
            "No guest runtime layer is installed to handle '{}'. Install one with 'xfetch install wasm'.",
            artifact.display()
        )
    })?;
    let result = invoke(
        &provider,
        "install_file",
        json!({
            "artifact": artifact.display().to_string(),
            "sha256": sha256,
            "dest_dir": dest_dir.display().to_string(),
            "prefix": prefix,
            "name": name,
            "label": label,
        }),
    )?;
    expect_installed(&provider.layer, "install_file", &result)
}
