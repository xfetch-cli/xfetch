use super::{detect_vendor, model_from_name, trailing_vram};
use std::collections::HashMap;

/// Content of the last `[...]` group in a line (lspci device descriptions
/// like `"GP106 [GeForce GTX 1060 6GB]"`), when present.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn bracket_content(line: &str) -> Option<&str> {
    let start = line.find('[')?;
    let end = line[start + 1..].find(']')? + start + 1;
    Some(&line[start + 1..end])
}

/// Builds the standard GPU field set from a device name: `{name}`, plus
/// `{vendor}`, `{model}` and `{vram}` when detectable.
pub fn fields_from_name(name: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    fields.insert("name".to_string(), name.trim().to_string());
    if let Some(vram) = trailing_vram(name) {
        fields.insert("vram".to_string(), vram);
    }
    let vendor = detect_vendor(name);
    if let Some(vendor) = vendor {
        fields.insert("vendor".to_string(), vendor.to_string());
        let model = model_from_name(name, Some(vendor));
        if !model.is_empty() && model != name.trim() {
            fields.insert("model".to_string(), model);
        }
    }
    fields
}
