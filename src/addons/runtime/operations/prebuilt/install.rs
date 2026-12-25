//! Prebuilt artifact installation through the resolving provider.

use std::path::Path;

use serde_json::json;

use super::external::PrebuiltExternal;
use crate::addons::runtime::operations::confirm::expect_installed;
use crate::addons::runtime::protocol::{invoke, missing_layer_error};
use crate::addons::runtime::provider::{GuestRuntimeProvider, providers};

/// Installs a prebuilt artifact through the provider that resolved it.
pub fn prebuilt_install(
    artifact: &PrebuiltExternal,
    name: &str,
    label: &str,
    sha256_override: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
) -> Result<(), String> {
    let provider =
        provider_for_prebuilt(artifact).ok_or_else(|| missing_prebuilt_layer(artifact))?;
    let result = invoke(
        &provider,
        "prebuilt_install",
        json!({
            "artifact": &artifact.data,
            "name": name,
            "label": label,
            "sha256_override": sha256_override,
            "dest_dir": dest_dir.display().to_string(),
            "prefix": prefix,
        }),
    )?;
    expect_installed(&provider.layer, "prebuilt_install", &result)
}

fn provider_for_prebuilt(artifact: &PrebuiltExternal) -> Option<GuestRuntimeProvider> {
    providers().into_iter().find(|provider| {
        if artifact.layer.is_empty() {
            provider.id == artifact.runtime
        } else {
            provider.layer == artifact.layer
        }
    })
}

fn missing_prebuilt_layer(artifact: &PrebuiltExternal) -> String {
    let layer = if artifact.layer.is_empty() {
        artifact.runtime.as_str()
    } else {
        artifact.layer.as_str()
    };
    if layer.is_empty() {
        "No guest runtime layer is installed. Install one with 'xfetch install wasm'.".to_string()
    } else {
        missing_layer_error(layer)
    }
}
