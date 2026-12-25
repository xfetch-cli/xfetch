use std::path::Path;
use std::time::Duration;

use xfetch_layer_api::{LayerRequest, LayerResponse};

use crate::addons::runtime::{self, GuestKind};

use super::native;
use super::raw::RawOutput;

pub(super) fn execute(
    path: &Path,
    request: &LayerRequest,
    timeout: Option<Duration>,
) -> Result<LayerResponse, String> {
    let raw = execute_raw(path, request, timeout, &request.argv)?;
    let fallback_code = raw.status_code();
    let mut response = serde_json::from_slice::<LayerResponse>(&raw.stdout).map_err(|err| {
        let stderr = String::from_utf8_lossy(&raw.stderr).trim().to_string();
        if stderr.is_empty() {
            format!("Layer '{}' returned invalid JSON: {err}", request.layer)
        } else {
            format!(
                "Layer '{}' returned invalid JSON: {err}\n{stderr}",
                request.layer
            )
        }
    })?;

    if response.exit_code == 0 && !raw.success {
        response.exit_code = fallback_code;
    }
    if response.stderr.is_empty() && !raw.stderr.is_empty() {
        response.stderr = String::from_utf8_lossy(&raw.stderr).trim().to_string();
    }
    Ok(response)
}

pub(super) fn execute_raw(
    path: &Path,
    request: &LayerRequest,
    timeout: Option<Duration>,
    argv: &[String],
) -> Result<RawOutput, String> {
    let payload = serde_json::to_vec(request)
        .map_err(|err| format!("Failed to serialize layer request: {err}"))?;

    if runtime::is_guest_artifact(path) {
        let stdout = runtime::execute(path, GuestKind::Layer, &payload, timeout)?;
        return Ok(RawOutput {
            stdout,
            stderr: Vec::new(),
            success: true,
            code: None,
        });
    }

    native::run(path, request, &payload, argv, timeout)
}
