use super::merge::deep_merge;
use super::parse::parse_jsonc_file;
use super::paths::resolve_theme_path;
use crate::config::model::Config;

/// Applies a theme file on top of an in-memory config. Used by the TUI so
/// changing the selected theme updates the preview without touching disk.
pub fn apply_theme_to_config(config: &mut Config, theme_name: Option<&str>) {
    config.theme = theme_name.map(str::to_string);
    let Some(theme_name) = theme_name else {
        return;
    };
    let Some(theme_value) = resolve_theme_path(theme_name).and_then(|path| parse_jsonc_file(&path))
    else {
        return;
    };
    let (theme_value, _) = match crate::themes::policy::visual_subset(&theme_value) {
        Ok(value) => value,
        Err(_) => return,
    };
    let mut merged = serde_json::to_value(Config::default()).unwrap_or_default();
    if let Ok(current) = serde_json::to_value(&*config) {
        deep_merge(&mut merged, &current);
    }
    deep_merge(&mut merged, &theme_value);
    if let Ok(mut merged_config) = serde_json::from_value::<Config>(merged) {
        merged_config.no_color = config.no_color;
        *config = merged_config;
    }
    config.theme = Some(theme_name.to_string());
}
