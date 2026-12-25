use super::insert::insert_top_level;
use super::segments::set_path_segments;
use crate::cli::jsonc_edit::{self, Segment};
use crate::config::parse_jsonc_str_strict;
use serde_json::Value;

pub(super) fn set_jsonc_path(
    content: &str,
    key: &str,
    value: &Value,
    preserve_array: bool,
) -> Result<String, String> {
    let encoded =
        serde_json::to_string(value).map_err(|err| format!("cannot serialize '{key}': {err}"))?;
    let path = jsonc_edit::parse_path(key);
    if (preserve_array || value.is_array())
        && let Some(updated) = jsonc_edit::replace_array_preserving(content, &path, value)
    {
        return Ok(updated);
    }
    if let Some(updated) = jsonc_edit::replace_value_preserving(content, &path, &encoded) {
        return Ok(updated);
    }
    if let Some(updated) = jsonc_edit::insert_object_key_preserving(content, &path, &encoded) {
        return Ok(updated);
    }
    let root = parse_jsonc_str_strict(content)?;
    let object = root
        .as_object()
        .ok_or_else(|| "config root is not an object".to_string())?;
    let Some(first) = path.first() else {
        return Err("empty config key".to_string());
    };
    let Segment::Key(first) = first else {
        return Err(format!("cannot create array index in '{key}'"));
    };
    if path.len() == 1 || !object.contains_key(first) {
        let nested = nested_value(&path[1..], value)?;
        return insert_top_level(content, first, &nested);
    }
    let mut root = root;
    set_path_segments(&mut root, &path, value.clone())?;
    serde_json::to_string_pretty(&root)
        .map_err(|err| format!("cannot serialize config after setting '{key}': {err}"))
}

fn nested_value(path: &[Segment], value: &Value) -> Result<Value, String> {
    let mut value = value.clone();
    for segment in path.iter().rev() {
        match segment {
            Segment::Key(key) => {
                let mut object = serde_json::Map::new();
                object.insert(key.clone(), value);
                value = Value::Object(object);
            }
            Segment::Index(_) => {
                return Err("cannot create an array index in a missing config path".to_string());
            }
        }
    }
    Ok(value)
}
