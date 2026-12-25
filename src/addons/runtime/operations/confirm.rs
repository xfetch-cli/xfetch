//! Shared confirmation check for provider install responses.

use serde_json::Value;

/// Ensures a provider reported `{"installed": true}` for an install operation.
pub(super) fn expect_installed(layer: &str, operation: &str, result: &Value) -> Result<(), String> {
    if result.get("installed").and_then(Value::as_bool) == Some(true) {
        Ok(())
    } else {
        Err(format!(
            "Runtime layer '{layer}' returned an invalid '{operation}' response: install was not confirmed"
        ))
    }
}
