//! JSONC persistence for the TUI.

use crate::cli::jsonc_edit::{self, Segment};
use crate::config::{Config, ModuleConfig, parse_jsonc_str_strict};
use serde_json::Value;
use std::fs;
use std::path::Path;

pub(crate) fn save(
    path: &Path,
    updates: &[(&str, Value)],
    modules: Option<&[ModuleConfig]>,
    share_hide: Option<&[String]>,
) -> Result<(), String> {
    let mut content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => "{\n}\n".to_string(),
        Err(err) => {
            return Err(format!("cannot read '{}': {err}", path.display()));
        }
    };
    let bom = content.starts_with('\u{feff}');
    if bom {
        content.remove(0);
    }
    for (key, value) in updates {
        content = set_jsonc_path(&content, key, value, false)?;
    }
    if let Some(modules) = modules {
        content = set_jsonc_path(&content, "modules", &modules_value(modules), true)?;
    }
    if let Some(share_hide) = share_hide {
        content = set_jsonc_path(&content, "share_hide", &strings_value(share_hide), true)?;
    }

    let parsed = parse_jsonc_str_strict(&content)?;
    serde_json::from_value::<Config>(parsed)
        .map_err(|err| format!("refusing to write an invalid config: {err}"))?;

    if bom {
        content.insert(0, '\u{feff}');
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("cannot create '{}': {err}", parent.display()))?;
    }
    crate::atomic_fs::write_atomic(path, content.as_bytes())
        .map_err(|err| format!("cannot write '{}': {err}", path.display()))?;
    Ok(())
}

fn modules_value(modules: &[ModuleConfig]) -> Value {
    Value::Array(modules.iter().map(module_value).collect())
}

fn strings_value(values: &[String]) -> Value {
    Value::Array(values.iter().cloned().map(Value::String).collect())
}

fn module_value(module: &ModuleConfig) -> Value {
    match module {
        ModuleConfig::Simple(key) => Value::String(key.clone()),
        ModuleConfig::Group { title, modules } => serde_json::json!({
            "type": "group",
            "title": title,
            "modules": modules.iter().map(module_value).collect::<Vec<_>>(),
        }),
    }
}

fn set_jsonc_path(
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

fn insert_top_level(content: &str, key: &str, value: &Value) -> Result<String, String> {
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

fn set_path_segments(
    current: &mut Value,
    segments: &[Segment],
    value: Value,
) -> Result<(), String> {
    let Some((segment, rest)) = segments.split_first() else {
        *current = value;
        return Ok(());
    };
    match segment {
        Segment::Key(name) => {
            if !current.is_object() {
                *current = Value::Object(serde_json::Map::new());
            }
            let object = current.as_object_mut().expect("object just ensured");
            let entry = object.entry(name.clone()).or_insert(Value::Null);
            set_path_segments(entry, rest, value)
        }
        Segment::Index(index) => {
            if !current.is_array() {
                *current = Value::Array(Vec::new());
            }
            let items = current.as_array_mut().expect("array just ensured");
            if *index > items.len() {
                return Err(format!(
                    "array index {index} is out of range (length {})",
                    items.len()
                ));
            }
            if *index == items.len() {
                items.push(Value::Null);
            }
            set_path_segments(&mut items[*index], rest, value)
        }
    }
}

#[cfg(test)]
mod tests;
