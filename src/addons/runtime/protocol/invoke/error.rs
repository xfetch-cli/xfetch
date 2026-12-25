/// Actionable error for a provider whose layer binary is not installed.
pub fn missing_layer_error(layer: &str) -> String {
    format!("Runtime layer '{layer}' is not installed. Install it with 'xfetch install {layer}'.")
}

pub(super) fn with_stderr(message: String, stderr: &str) -> String {
    if stderr.is_empty() {
        message
    } else {
        format!("{message}\n{stderr}")
    }
}
