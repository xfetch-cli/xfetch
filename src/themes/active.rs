use super::theme_key::{has_nested_theme, set_theme_key};
use crate::config::{Config, resolve_theme_path};
use std::fs;
use std::path::Path;

pub fn set_active_theme(config_path: &Path, theme_name: &str) -> Result<(), String> {
    if resolve_theme_path(theme_name).is_none() {
        return Err(format!("Theme '{}' not found", theme_name));
    }

    let content =
        fs::read_to_string(config_path).map_err(|e| format!("Failed to read config: {}", e))?;
    let encoded = serde_json::to_string(theme_name)
        .map_err(|e| format!("Failed to encode theme name: {}", e))?;
    let theme_path = [crate::cli::jsonc_edit::Segment::Key("theme".to_string())];

    let updated = if let Some(updated) =
        crate::cli::jsonc_edit::replace_value_preserving(&content, &theme_path, &encoded)
    {
        updated
    } else if let Ok(mut root) = crate::config::parse_jsonc_str_strict(&content) {
        if !has_nested_theme(&root) {
            set_theme_key(&content, theme_name)
                .ok_or_else(|| "Failed to update config: no root object found".to_string())?
        } else {
            let object = root
                .as_object_mut()
                .ok_or_else(|| "Failed to update config: root is not an object".to_string())?;
            object.insert(
                "theme".to_string(),
                serde_json::Value::String(theme_name.to_string()),
            );
            serde_json::to_string_pretty(&root)
                .map_err(|e| format!("Failed to serialize config: {}", e))?
        }
    } else {
        set_theme_key(&content, theme_name)
            .ok_or_else(|| "Failed to update config: no root object found".to_string())?
    };

    let parsed = crate::config::parse_jsonc_str_strict(&updated)
        .map_err(|e| format!("The updated config is invalid: {}", e))?;
    serde_json::from_value::<Config>(parsed)
        .map_err(|e| format!("The updated config is invalid: {}", e))?;

    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
    }
    crate::atomic_fs::write_atomic(config_path, updated.as_bytes())
        .map_err(|e| format!("Failed to write config: {}", e))
}
