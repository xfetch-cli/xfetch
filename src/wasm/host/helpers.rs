//! Argument parsing and encoding helpers shared by host operations.

use super::types::{HostCallError, HostContext};
use serde_json::Value;
use std::time::Duration;

/// Reads a required string field.
pub(crate) fn require_str<'a>(args: &'a Value, field: &str) -> Result<&'a str, HostCallError> {
    args.get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| HostCallError::failed(format!("missing '{}' argument", field)))
}

/// Decodes a base64 field (`None` and empty strings decode to no bytes).
pub(crate) fn parse_bytes(args: &Value, field: &str) -> Result<Option<Vec<u8>>, HostCallError> {
    use base64::Engine as _;

    match args.get(field).and_then(Value::as_str) {
        None | Some("") => Ok(None),
        Some(encoded) => base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map(Some)
            .map_err(|err| {
                HostCallError::failed(format!("invalid base64 in '{}': {}", field, err))
            }),
    }
}

/// Encodes bytes as base64 for the JSON wire format.
pub(crate) fn to_base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Resolves an optional per-call timeout, clamped by the invocation deadline.
pub(crate) fn parse_timeout(args: &Value, ctx: &HostContext) -> Result<Duration, HostCallError> {
    let remaining = ctx.remaining();
    if remaining.is_zero() {
        return Err(HostCallError::timeout("guest budget exhausted"));
    }

    let requested = args
        .get("timeout_ms")
        .and_then(Value::as_u64)
        .map(Duration::from_millis)
        .unwrap_or(remaining);

    Ok(requested.min(remaining))
}
