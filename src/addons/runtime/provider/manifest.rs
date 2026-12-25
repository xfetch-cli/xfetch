//! Layer manifest parsing for providers that declare a `guest_runtime` block.

use serde_json::Value;

use super::hex::decode_hex;

const PROTOCOL_VERSION: u64 = 1;

/// One installed layer manifest that advertises a guest runtime provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestRuntimeProvider {
    pub layer: String,
    pub id: String,
    pub extensions: Vec<String>,
    pub magic: Vec<u8>,
}

impl GuestRuntimeProvider {
    /// True when `bytes` start with this provider's declared magic prefix.
    pub fn handles_magic(&self, bytes: &[u8]) -> bool {
        !self.magic.is_empty() && bytes.starts_with(&self.magic)
    }

    /// True when this provider declares `extension` (case-insensitive).
    pub fn handles_extension(&self, extension: &str) -> bool {
        self.extensions
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(extension))
    }
}

/// Parses the optional `guest_runtime` block of a layer manifest value.
///
/// Missing, malformed or incompatible blocks are ignored by returning `None`.
pub fn parse_manifest_value(value: &Value, fallback_layer: &str) -> Option<GuestRuntimeProvider> {
    let layer = value
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(fallback_layer)
        .to_string();
    let runtime = value.get("guest_runtime")?.as_object()?;
    if runtime.get("protocol").and_then(Value::as_u64) != Some(PROTOCOL_VERSION) {
        return None;
    }
    let id = runtime
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())?
        .to_string();
    let extensions = parse_extensions(runtime.get("extensions"))?;
    let magic = parse_magic(runtime.get("magic_hex"))?;
    Some(GuestRuntimeProvider {
        layer,
        id,
        extensions,
        magic,
    })
}

fn parse_extensions(value: Option<&Value>) -> Option<Vec<String>> {
    let Some(value) = value else {
        return Some(Vec::new());
    };
    if value.is_null() {
        return Some(Vec::new());
    }
    let mut extensions = Vec::new();
    for item in value.as_array()? {
        let extension = item
            .as_str()?
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase();
        if !extension.is_empty() && !extensions.contains(&extension) {
            extensions.push(extension);
        }
    }
    Some(extensions)
}

fn parse_magic(value: Option<&Value>) -> Option<Vec<u8>> {
    let Some(value) = value else {
        return Some(Vec::new());
    };
    if value.is_null() {
        return Some(Vec::new());
    }
    decode_hex(value.as_str()?)
}
