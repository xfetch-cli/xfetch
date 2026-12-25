use xfetch_layer_api::{LayerOperation, LayerRequest, LayerResponse};

use crate::layers::find_layer_binary;

use super::env::{current_dir, layer_env};
use super::execute;
use super::timeout::hook_timeout;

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
    let timeout = hook_timeout(&path, timeout_secs);
    execute::execute(&path, &request, timeout)
}
