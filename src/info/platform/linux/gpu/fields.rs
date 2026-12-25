use std::collections::HashMap;

use crate::info::platform::shared::gpu::{bracket_content, fields_from_name};

/// Structured fields for a stored GPU line: `lspci` device descriptions
/// wrap the readable name in brackets (`"GP106 [GeForce GTX 1060 6GB]"`),
/// so `{name}` uses the bracketed part and the rest of the fields are
/// derived from it.
pub fn gpu_fields(line: &str) -> HashMap<String, String> {
    let name = bracket_content(line)
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| line.trim().to_string());
    fields_from_name(&name)
}
