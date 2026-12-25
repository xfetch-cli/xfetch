//! Base64 codec for binary payloads crossing the JSON boundary.

use base64::Engine as _;

/// Standard base64 encoding.
pub fn encode_base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Decodes a standard base64 payload.
pub fn decode_base64(text: &str) -> Result<Vec<u8>, String> {
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .map_err(|err| format!("invalid base64 payload: {err}"))
}
