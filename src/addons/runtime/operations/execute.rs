//! Guest execution through runtime providers.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::addons::runtime::protocol::{decode_base64, encode_base64, invoke};
use crate::addons::runtime::provider::provider_for_path;
use crate::addons::runtime::types::GuestKind;

/// Runs a guest artifact through the provider that handles it.
pub fn execute(
    path: &Path,
    kind: GuestKind,
    request: &[u8],
    timeout: Option<Duration>,
) -> Result<Vec<u8>, String> {
    let provider = provider_for_path(path).ok_or_else(|| {
        format!(
            "No guest runtime layer is installed to handle '{}'. Install one with 'xfetch install wasm'.",
            path.display()
        )
    })?;
    let timeout_ms =
        timeout.map(|duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX));
    let result = invoke(
        &provider,
        "execute",
        json!({
            "path": path.display().to_string(),
            "kind": kind.as_str(),
            "request_base64": encode_base64(request),
            "timeout_ms": timeout_ms,
        }),
    )?;
    let stdout_base64 = result
        .get("stdout_base64")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!(
                "Runtime layer '{}' returned an invalid execute response",
                provider.layer
            )
        })?;
    decode_base64(stdout_base64)
}
