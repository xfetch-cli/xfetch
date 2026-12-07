use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use xfetch_layer_api::{
    AdminInfo, LayerDescription as ApiLayerDescription, LayerOperation, LayerRequest, LayerResponse,
};

use crate::layers::find_layer_binary;
use crate::wasm::GuestKind;
use crate::wasm::manifest;

pub type LayerDescription = ApiLayerDescription;
pub type LayerOutput = LayerResponse;

/// Runs an installed layer command. The layer is resolved from its direct
/// path, the layers directory, `XFETCH_LAYER_DEV_DIR` or `PATH`.
pub fn run_layer_command(name: &str, argv: &[String]) -> Result<LayerOutput, String> {
    let path =
        find_layer_binary(name).ok_or_else(|| format!("Layer '{name}' is not installed."))?;
    let mut request = LayerRequest::command(name, name, argv.to_vec());
    request.cwd = current_dir();
    request.env = layer_env(name, LayerOperation::Command, name);
    let timeout = native_timeout(&path);
    execute(&path, &request, timeout)
}

/// Runs the layer `describe` operation and parses its metadata.
pub fn describe_layer(name: &str) -> Result<LayerDescription, String> {
    let path =
        find_layer_binary(name).ok_or_else(|| format!("Layer '{name}' is not installed."))?;
    let admin = manifest::load(&path).ok().map(|loaded| AdminInfo {
        name: loaded
            .manifest
            .name
            .clone()
            .unwrap_or_else(|| name.to_string()),
        version: loaded.manifest.version.clone().unwrap_or_default(),
        description: loaded.manifest.description.clone().unwrap_or_default(),
    });
    let mut request = LayerRequest::describe(name, admin);
    request.cwd = current_dir();
    request.env = layer_env(name, LayerOperation::Describe, name);
    let timeout = native_timeout(&path);
    let raw = execute_raw(&path, &request, timeout, &[])?;
    if !raw.success {
        return Err(raw.error());
    }
    serde_json::from_slice::<LayerDescription>(&raw.stdout)
        .map_err(|err| format!("Layer '{name}' returned invalid describe JSON: {err}"))
}

/// Runs one hook operation for `layer`. The caller decides how to apply the
/// response.
pub(crate) fn run_hook(
    layer: &str,
    operation: LayerOperation,
    args: Option<serde_json::Value>,
    config: Option<serde_json::Value>,
    lines: Option<Vec<String>>,
    timeout_secs: Option<u64>,
) -> Result<LayerResponse, String> {
    let path =
        find_layer_binary(layer).ok_or_else(|| format!("Layer '{layer}' is not installed."))?;
    let mut request = LayerRequest::hook(layer, operation, args, config, lines);
    request.cwd = current_dir();
    request.env = layer_env(layer, operation, "");
    // Wasm hooks keep their manifest `timeout_ms`; `timeout_secs` is the
    // native safety cap only.
    let timeout = if crate::wasm::is_wasm_file(&path) {
        None
    } else {
        crate::subprocess::guest_timeout(timeout_secs)
    };
    execute(&path, &request, timeout)
}

fn execute(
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

struct RawOutput {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    success: bool,
    code: Option<i32>,
}

impl RawOutput {
    fn status_code(&self) -> i32 {
        self.code.unwrap_or(if self.success { 0 } else { 1 })
    }

    fn error(&self) -> String {
        let stderr = String::from_utf8_lossy(&self.stderr).trim().to_string();
        if stderr.is_empty() {
            format!("layer exited with status {}", self.status_code())
        } else {
            stderr
        }
    }
}

fn execute_raw(
    path: &Path,
    request: &LayerRequest,
    timeout: Option<Duration>,
    argv: &[String],
) -> Result<RawOutput, String> {
    let payload = serde_json::to_vec(request)
        .map_err(|err| format!("Failed to serialize layer request: {err}"))?;

    if crate::wasm::is_wasm_file(path) {
        let stdout = crate::wasm::run_request(path, &payload, timeout, GuestKind::Layer)?;
        return Ok(RawOutput {
            stdout,
            stderr: Vec::new(),
            success: true,
            code: None,
        });
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let executable = path
            .metadata()
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false);
        if !executable {
            return Err(format!(
                "Layer '{}' is not executable: {}",
                request.layer,
                path.display()
            ));
        }
    }

    let env: Vec<(String, String)> = request
        .env
        .iter()
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let args: Vec<&str> = argv.iter().map(String::as_str).collect();
    let output =
        crate::subprocess::run_cmd_with_stdin_and_env(path, &args, &env, Some(&payload), timeout)
            .ok_or_else(|| match timeout {
            Some(duration) => format!(
                "Layer '{}' exceeded its timeout of {}s",
                request.layer,
                duration.as_secs()
            ),
            None => format!("Failed to run layer '{}'", request.layer),
        })?;

    Ok(RawOutput {
        stdout: output.stdout,
        stderr: output.stderr,
        success: output.status.success(),
        code: output.status.code(),
    })
}

fn native_timeout(path: &Path) -> Option<Duration> {
    manifest::load(path)
        .ok()
        .map(|loaded| Duration::from_millis(loaded.manifest.limits.timeout_ms))
        .or(Some(Duration::from_secs(
            crate::subprocess::DEFAULT_GUEST_TIMEOUT_SECS,
        )))
}

fn current_dir() -> Option<String> {
    std::env::current_dir()
        .ok()
        .map(|path| path.display().to_string())
}

fn layer_env(layer: &str, operation: LayerOperation, command: &str) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    env.insert("XFETCH_LAYER".to_string(), layer.to_string());
    env.insert(
        "XFETCH_LAYER_OPERATION".to_string(),
        operation.as_str().to_string(),
    );
    if !command.is_empty() {
        env.insert("XFETCH_LAYER_COMMAND".to_string(), command.to_string());
    }
    env.insert(
        "XFETCH_VERSION".to_string(),
        env!("CARGO_PKG_VERSION").to_string(),
    );
    env
}
