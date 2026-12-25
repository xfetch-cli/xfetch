use serde_json::{Value, json};

use crate::addons::runtime::provider::GuestRuntimeProvider;

use super::envelope::{Envelope, PROTOCOL};
use super::error::{missing_layer_error, with_stderr};

/// Runs one provider operation and returns its `result` JSON value.
///
/// The layer enforces guest timeouts through `execute`'s `timeout_ms`; source
/// builds and downloads may legitimately take minutes, so the outer process
/// is not capped here.
pub fn invoke(
    provider: &GuestRuntimeProvider,
    operation: &str,
    args: Value,
) -> Result<Value, String> {
    let binary = crate::layers::find_layer_binary(&provider.layer)
        .ok_or_else(|| missing_layer_error(&provider.layer))?;
    let payload = serde_json::to_vec(&json!({
        "protocol": PROTOCOL,
        "operation": operation,
        "args": args,
    }))
    .map_err(|err| format!("Failed to serialize runtime request: {err}"))?;

    let output = crate::subprocess::run_cmd_with_stdin_timeout(&binary, &[], Some(&payload), None)
        .ok_or_else(|| {
            format!(
                "Failed to run runtime layer '{}' ({})",
                provider.layer,
                binary.display()
            )
        })?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stderr = stderr.trim();

    if !output.status.success() {
        let code = output
            .status
            .code()
            .map_or_else(|| "unknown".to_string(), |code| code.to_string());
        return Err(with_stderr(
            format!(
                "Runtime layer '{}' failed with exit code {} during '{}'",
                provider.layer, code, operation
            ),
            stderr,
        ));
    }

    let envelope: Envelope = serde_json::from_slice(&output.stdout).map_err(|err| {
        with_stderr(
            format!(
                "Runtime layer '{}' returned an invalid response for '{}': {}",
                provider.layer, operation, err
            ),
            stderr,
        )
    })?;
    if envelope.protocol != PROTOCOL {
        return Err(format!(
            "Runtime layer '{}' returned unsupported protocol '{}'",
            provider.layer, envelope.protocol
        ));
    }
    if !envelope.ok {
        return Err(envelope.error.unwrap_or_else(|| {
            format!(
                "Runtime layer '{}' reported an error during '{}'",
                provider.layer, operation
            )
        }));
    }
    Ok(envelope.result.unwrap_or(Value::Null))
}
