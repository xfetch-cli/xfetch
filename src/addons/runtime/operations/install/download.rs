//! Download-and-install operations routed by URL extension.

use std::path::Path;

use serde_json::{Value, json};

use crate::addons::runtime::operations::confirm::expect_installed;
use crate::addons::runtime::protocol::invoke;
use crate::addons::runtime::provider::{GuestRuntimeProvider, path_extension, providers};

/// Downloads and installs a guest artifact via the provider matching the URL.
pub fn download_install(
    url: &str,
    manifest: Option<Value>,
    sha256: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
    name: &str,
    label: &str,
) -> Result<(), String> {
    let provider = download_provider(url)?;
    let result = invoke(
        &provider,
        "download_install",
        json!({
            "url": url,
            "manifest": manifest,
            "sha256": sha256,
            "dest_dir": dest_dir.display().to_string(),
            "prefix": prefix,
            "name": name,
            "label": label,
        }),
    )?;
    expect_installed(&provider.layer, "download_install", &result)
}

fn download_provider(url: &str) -> Result<GuestRuntimeProvider, String> {
    let providers = providers();
    if let Some(extension) = path_extension(url)
        && let Some(provider) = providers
            .iter()
            .find(|provider| provider.handles_extension(&extension))
    {
        return Ok((*provider).clone());
    }
    if providers.len() == 1 {
        return Ok(providers[0].clone());
    }
    Err(format!(
        "No guest runtime layer is installed to handle '{url}'. Install one with 'xfetch install wasm'."
    ))
}
