use super::ProviderOutput;
use crate::addons::runtime::{self, GuestKind};
use crate::config::ConfigProviderConfig;
use crate::extensions::find_extension_binary;
use crate::extensions::types::{ConfigProviderRequest, ConfigProviderResponse, ProviderOperation};
use crate::subprocess::{guest_timeout, run_cmd_with_stdin_timeout};
use std::time::Duration;

/// Runs a provider with an explicit operation/resource. Used by the TUI to
/// discover editable resources (`describe`) and apply one (`apply` + id).
pub fn run_config_provider_with_operation(
    config: &ConfigProviderConfig,
    current_config: &serde_json::Value,
    operation: ProviderOperation,
    resource: Option<String>,
) -> Result<ProviderOutput, String> {
    let extension_path = find_extension_binary(&config.extension)
        .ok_or_else(|| format!("Extension not found: {}", config.extension))?;

    let request = ConfigProviderRequest::with_operation(
        current_config.clone(),
        config.args.clone(),
        operation,
        resource,
    );

    let payload = serde_json::to_vec(&request)
        .map_err(|err| format!("Failed to serialize extension request: {}", err))?;

    // Wasm guests reuse the JSON protocol through the sandboxed runtime; an
    // absent `timeout_secs` lets the manifest's own `timeout_ms` apply.
    if runtime::is_guest_artifact(&extension_path) {
        let timeout = config.timeout_secs.map(Duration::from_secs);
        let stdout = runtime::execute(&extension_path, GuestKind::Extension, &payload, timeout)?;
        let response: ConfigProviderResponse = serde_json::from_slice(&stdout)
            .map_err(|err| format!("Failed to parse extension output: {}", err))?;
        return Ok(ProviderOutput {
            config: response.config,
            resources: response.resources,
        });
    }

    let timeout = guest_timeout(config.timeout_secs);
    let output = run_cmd_with_stdin_timeout(&extension_path, &[], Some(&payload), timeout)
        .ok_or_else(|| match timeout {
            Some(d) => format!(
                "Extension '{}' exceeded its timeout of {}s",
                config.extension,
                d.as_secs()
            ),
            None => format!("Failed to run extension '{}'", config.extension),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = if stderr.trim().is_empty() {
            "Extension exited with error".to_string()
        } else {
            stderr.trim().to_string()
        };
        return Err(msg);
    }

    let response: ConfigProviderResponse = serde_json::from_slice(&output.stdout)
        .map_err(|err| format!("Failed to parse extension output: {}", err))?;

    Ok(ProviderOutput {
        config: response.config,
        resources: response.resources,
    })
}
