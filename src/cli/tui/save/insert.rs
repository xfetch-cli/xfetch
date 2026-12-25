use crate::config::parse_jsonc_str_strict;
use serde_json::Value;

pub(super) fn insert_top_level(content: &str, key: &str, value: &Value) -> Result<String, String> {
    let encoded =
        serde_json::to_string(value).map_err(|err| format!("cannot serialize '{key}': {err}"))?;
    let root = parse_jsonc_str_strict(content)?;
    let object = root
        .as_object()
        .ok_or_else(|| "config root is not an object".to_string())?;
    if object.contains_key(key) {
        return Err(format!("cannot update existing key '{key}'"));
    }
    let Some(brace) = content.find('{') else {
        return Err("config root has no object".to_string());
    };
    let mut updated = String::with_capacity(content.len() + encoded.len() + key.len() + 8);
    updated.push_str(&content[..=brace]);
    updated.push_str(&format!("\n  \"{key}\": {encoded}"));
    if !object.is_empty() {
        updated.push(',');
    }
    updated.push_str(&content[brace + 1..]);
    Ok(updated)
}
