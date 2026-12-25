use xfetch_layer_api::{AdminInfo, LayerOperation, LayerRequest};

use crate::addons::runtime;
use crate::layers::find_layer_binary;

use super::env::{current_dir, layer_env};
use super::execute::{execute, execute_raw};
use super::timeout::native_timeout;
use super::{LayerDescription, LayerOutput};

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
    let info = runtime::describe_artifact(&path)
        .ok()
        .flatten()
        .and_then(|described| described.info);
    let admin = info.map(|info| AdminInfo {
        name: info.name.unwrap_or_else(|| name.to_string()),
        version: info.version.unwrap_or_default(),
        description: info.description.unwrap_or_default(),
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
