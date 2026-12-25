use crate::config::{Config, default_themes_dir};
use crate::themes::policy;
use std::fs;
use std::path::PathBuf;

pub fn export_current_theme(config: &Config, name: &str) -> Result<PathBuf, String> {
    policy::validate_name(name)?;
    let mut theme = serde_json::Map::new();

    if let Some(ref layout) = config.layout {
        theme.insert(
            "layout".to_string(),
            serde_json::Value::String(layout.clone()),
        );
    }

    if !config.colors.is_empty() {
        let colors: serde_json::Value = serde_json::to_value(&config.colors)
            .map_err(|e| format!("Failed to serialize colors: {}", e))?;
        theme.insert("colors".to_string(), colors);
    }

    // Icons are intentionally not exported: they are a per-user font choice,
    // not part of a theme's identity. The merge fills them from the defaults.

    if let Some(ref style) = config.palette_style {
        theme.insert(
            "palette_style".to_string(),
            serde_json::Value::String(style.clone()),
        );
    }

    if let Some(ref hdr) = config.header_icons {
        let hdr_val: serde_json::Value = serde_json::to_value(hdr)
            .map_err(|e| format!("Failed to serialize header_icons: {}", e))?;
        theme.insert("header_icons".to_string(), hdr_val);
    }

    if let Some(ref footer) = config.footer_text {
        theme.insert(
            "footer_text".to_string(),
            serde_json::Value::String(footer.clone()),
        );
    }

    if let Some(ref logo) = config.logo_path {
        theme.insert(
            "logo_path".to_string(),
            serde_json::Value::String(logo.clone()),
        );
    }

    if let Some(ref color) = config.logo_color {
        theme.insert(
            "logo_color".to_string(),
            serde_json::Value::String(color.clone()),
        );
    }

    if let Some(ref colors) = config.logo_colors {
        theme.insert(
            "logo_colors".to_string(),
            serde_json::to_value(colors)
                .map_err(|e| format!("Failed to serialize logo colors: {}", e))?,
        );
    }

    if config.show_colors {
        theme.insert("show_colors".to_string(), serde_json::Value::Bool(true));
    }

    let theme_json = serde_json::to_string_pretty(&theme)
        .map_err(|e| format!("Failed to serialize theme: {}", e))?;

    let themes_dir = default_themes_dir();
    fs::create_dir_all(&themes_dir)
        .map_err(|e| format!("Failed to create themes directory: {}", e))?;

    let theme_path = themes_dir.join(format!("{}.jsonc", name));
    fs::write(&theme_path, theme_json).map_err(|e| format!("Failed to write theme file: {}", e))?;

    Ok(theme_path)
}
