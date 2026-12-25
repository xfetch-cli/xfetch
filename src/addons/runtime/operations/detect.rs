//! Artifact detection and description through runtime providers.

use std::path::Path;

use serde_json::json;

use crate::addons::runtime::protocol::invoke;
use crate::addons::runtime::provider::provider_for_path;
use crate::addons::runtime::types::DescribedArtifact;

/// True when `path` starts with the magic bytes of an installed provider.
pub fn is_guest_artifact(path: &Path) -> bool {
    provider_for_path(path).is_some()
}

/// Provider id (for example `wasm`) for a guest artifact.
///
/// Solved from provider manifests alone, so it works even when the provider
/// binary is missing.
pub fn artifact_runtime(path: &Path) -> Option<String> {
    provider_for_path(path).map(|provider| provider.id)
}

/// Display metadata reported by the provider that handles `path`.
pub fn describe_artifact(path: &Path) -> Result<Option<DescribedArtifact>, String> {
    let Some(provider) = provider_for_path(path) else {
        return Ok(None);
    };
    let result = invoke(
        &provider,
        "describe",
        json!({ "path": path.display().to_string() }),
    )?;
    let described: DescribedArtifact = serde_json::from_value(result).map_err(|err| {
        format!(
            "Runtime layer '{}' returned an invalid describe response: {err}",
            provider.layer
        )
    })?;
    if described.handles {
        Ok(Some(described))
    } else {
        Ok(None)
    }
}

/// Manifest version of a guest artifact; errors are swallowed into `None`.
pub fn artifact_version(path: &Path) -> Option<String> {
    describe_artifact(path)
        .ok()
        .flatten()
        .and_then(|described| described.info)
        .and_then(|info| info.version)
}
