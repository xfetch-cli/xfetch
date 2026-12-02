//! Response conversion and stdio helpers for component guests.

use serde_json::Value;
use wasmtime_wasi::p2::pipe::MemoryOutputPipe;

/// Converts a response `headers` array into WIT tuples.
pub(super) fn headers_from_value(value: &Value) -> Vec<(String, String)> {
    value["headers"]
        .as_array()
        .map(|pairs| {
            pairs
                .iter()
                .filter_map(|pair| {
                    let pair = pair.as_array()?;
                    Some((
                        pair.first()?.as_str()?.to_string(),
                        pair.get(1)?.as_str()?.to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Decodes a base64 field from a host response; malformed data yields no bytes
/// (the host only emits valid base64).
pub(super) fn bytes_from_field(value: &Value, field: &str) -> Vec<u8> {
    use base64::Engine as _;
    value[field]
        .as_str()
        .and_then(|encoded| {
            base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .ok()
        })
        .unwrap_or_default()
}

/// Borrows the request as UTF-8 for the typed `run` export.
pub(super) fn request_json(request: &[u8]) -> &str {
    std::str::from_utf8(request).unwrap_or_default()
}

/// Forwards captured guest stderr to the terminal.
pub(super) fn forward_stderr(stderr: &MemoryOutputPipe) {
    let bytes = stderr.contents();
    if !bytes.is_empty() {
        eprint!("{}", String::from_utf8_lossy(&bytes));
    }
}
