use serde::Deserialize;
use std::collections::BTreeMap;
use std::time::Duration;

const MANIFEST_LIMIT: u64 = 256 * 1024;
const MANIFEST_TIMEOUT_SECS: u64 = 15;

/// One target's native artifact as published by the addon repository.
#[derive(Debug, Clone, Deserialize)]
pub(super) struct NativeArtifact {
    pub(super) url: String,
    pub(super) sha256: String,
}

/// `xfetch-artifacts.json` document.
#[derive(Debug, Clone, Deserialize)]
pub(super) struct NativeArtifacts {
    #[serde(default = "default_schema_version")]
    pub(super) schema_version: u32,
    #[serde(default)]
    pub(super) artifacts: BTreeMap<String, NativeArtifact>,
}

fn default_schema_version() -> u32 {
    1
}

pub(super) fn fetch_layer_manifest(url: &str) -> Result<Option<serde_json::Value>, String> {
    let Some(body) = crate::net::fetch_bytes_optional(
        url,
        MANIFEST_LIMIT,
        Duration::from_secs(MANIFEST_TIMEOUT_SECS),
    )?
    else {
        return Ok(None);
    };
    let manifest: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|err| format!("Invalid manifest '{}': {}", url, err))?;
    Ok(Some(manifest))
}

pub(super) fn fetch_artifacts(url: &str) -> Result<Option<NativeArtifacts>, String> {
    let Some(body) = crate::net::fetch_bytes_optional(
        url,
        MANIFEST_LIMIT,
        Duration::from_secs(MANIFEST_TIMEOUT_SECS),
    )?
    else {
        return Ok(None);
    };
    let artifacts: NativeArtifacts = serde_json::from_slice(&body)
        .map_err(|err| format!("Invalid artifact index '{}': {}", url, err))?;
    Ok(Some(artifacts))
}
