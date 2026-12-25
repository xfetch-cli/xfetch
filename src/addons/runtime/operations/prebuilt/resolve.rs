//! Prebuilt artifact resolution through runtime providers.

use serde_json::{Value, json};

use super::external::PrebuiltExternal;
use crate::addons::runtime::protocol::invoke;
use crate::addons::runtime::provider::providers;

/// Resolves a prebuilt artifact through the installed runtime providers.
pub fn prebuilt_resolve(
    kind_label: &str,
    repo: &str,
    reference: &str,
    path: &str,
) -> Result<Option<PrebuiltExternal>, String> {
    for provider in providers() {
        let result = invoke(
            &provider,
            "prebuilt_resolve",
            json!({
                "kind": kind_label,
                "repo": repo,
                "reference": reference,
                "path": path,
            }),
        )?;
        let found = result
            .get("found")
            .and_then(Value::as_bool)
            .ok_or_else(|| {
                format!(
                    "Runtime layer '{}' returned an invalid prebuilt_resolve response",
                    provider.layer
                )
            })?;
        if !found {
            continue;
        }
        let artifact = result
            .get("artifact")
            .filter(|value| !value.is_null())
            .cloned()
            .ok_or_else(|| {
                format!(
                    "Runtime layer '{}' returned a prebuilt resolution without artifact data",
                    provider.layer
                )
            })?;
        return Ok(Some(PrebuiltExternal {
            runtime: provider.id.clone(),
            layer: provider.layer.clone(),
            data: artifact,
        }));
    }
    Ok(None)
}
