use super::model::{Config, ConfigOverrides};
use crate::extensions::run_config_provider;
use json_comments::StripComments;
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

fn parse_jsonc_file(path: &Path) -> Option<Value> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            if path.exists() {
                crate::runtime::warn(format!(
                    "Could not read config '{}': {}; using defaults.",
                    path.display(),
                    err
                ));
            }
            return None;
        }
    };
    match parse_jsonc_str_strict(&content) {
        Ok(value) => Some(value),
        Err(err) => {
            crate::runtime::warn(format!(
                "Config '{}' is invalid ({}); using defaults. Run 'xfetch config validate'.",
                path.display(),
                err
            ));
            None
        }
    }
}

/// Strict JSONC parsing used by `xfetch config validate`.
pub fn parse_jsonc_file_strict(path: &Path) -> Result<Value, String> {
    let content = fs::read_to_string(path)
        .map_err(|err| format!("cannot read {}: {}", path.display(), err))?;
    parse_jsonc_str_strict(&content)
}

pub fn parse_jsonc_str_strict(content: &str) -> Result<Value, String> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut stripped = StripComments::new(content.as_bytes());
    let mut clean = String::new();
    stripped
        .read_to_string(&mut clean)
        .map_err(|err| format!("failed to strip comments: {}", err))?;
    serde_json::from_str(&clean).map_err(|err| {
        format!(
            "invalid JSON at line {}, column {}: {}",
            err.line(),
            err.column(),
            err
        )
    })
}

fn deep_merge(base: &mut Value, overlay: &Value) {
    match (base, overlay) {
        (Value::Object(base), Value::Object(overlay)) => {
            for (key, value) in overlay {
                if let Some(existing) = base.get_mut(key) {
                    deep_merge(existing, value);
                } else {
                    base.insert(key.clone(), value.clone());
                }
            }
        }
        (Value::String(base_str), Value::String(overlay_str))
            if overlay_str.is_empty() && !base_str.is_empty() =>
        {
            // Don't replace a non-empty string with an empty one
        }
        (base, overlay) => *base = overlay.clone(),
    }
}

pub fn config_search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        dirs.push(xdg);
    }
    let legacy = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    if !dirs.contains(&legacy) {
        dirs.push(legacy);
    }
    dirs
}

pub fn config_dir() -> PathBuf {
    config_search_dirs()
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn resolve_theme_path(theme: &str) -> Option<PathBuf> {
    let theme_path = PathBuf::from(theme);
    if theme_path.is_file() {
        return Some(theme_path);
    }

    for config_dir in config_search_dirs() {
        let in_themes_dir = config_dir
            .join("xfetch")
            .join("themes")
            .join(format!("{}.jsonc", theme));
        if in_themes_dir.is_file() {
            return Some(in_themes_dir);
        }
    }

    None
}

pub fn load_config(path: Option<String>) -> Config {
    load_config_with_overrides(path, &ConfigOverrides::default())
}

pub fn load_config_with_overrides(path: Option<String>, overrides: &ConfigOverrides) -> Config {
    load_config_inner(path, overrides, true)
}

/// Loads the config file for read-only modes that must not execute add-ons.
/// Themes are applied, but config providers are not run and no runtime
/// overrides are applied. Used by `xfetch --share`.
pub fn load_config_file(path: Option<String>) -> Config {
    load_config_inner(path, &ConfigOverrides::default(), false)
}

/// Loads the file/defaults without applying the selected theme. The TUI uses
/// this as a base and applies the theme it is previewing itself.
pub fn load_config_raw(path: Option<String>) -> Config {
    let config_path = path.map(PathBuf::from).unwrap_or_else(default_config_path);
    let value = if config_path.exists() {
        parse_jsonc_file(&config_path)
            .unwrap_or_else(|| serde_json::to_value(Config::default()).unwrap_or_default())
    } else {
        serde_json::to_value(Config::default()).unwrap_or_default()
    };
    serde_json::from_value(value).unwrap_or_default()
}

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

fn load_config_inner(
    path: Option<String>,
    overrides: &ConfigOverrides,
    run_providers: bool,
) -> Config {
    let config_path = if let Some(p) = path {
        PathBuf::from(p)
    } else {
        default_config_path()
    };

    let mut config_value = if config_path.exists() {
        parse_jsonc_file(&config_path)
            .unwrap_or_else(|| serde_json::to_value(Config::default()).unwrap_or_default())
    } else {
        serde_json::to_value(Config::default()).unwrap_or_default()
    };

    overrides.apply_before_theme(&mut config_value);

    let mut config: Config = serde_json::from_value(config_value.clone()).unwrap_or_default();

    if let Some(ref theme_name) = config.theme.clone()
        && let Some(theme_path) = resolve_theme_path(theme_name)
        && let Some(theme_value) = parse_jsonc_file(&theme_path)
    {
        match crate::themes::policy::visual_subset(&theme_value) {
            Ok((theme_value, removed)) => {
                if !removed.is_empty() {
                    crate::runtime::warn(format!(
                        "Theme '{}' sets non-visual keys that will be ignored: {}",
                        theme_name,
                        removed.join(", ")
                    ));
                }
                let mut merged = serde_json::json!({});
                deep_merge(
                    &mut merged,
                    &serde_json::to_value(Config::default()).unwrap_or_default(),
                );
                deep_merge(&mut merged, &config_value);
                deep_merge(&mut merged, &theme_value);

                if let Ok(merged_config) = serde_json::from_value(merged) {
                    config = merged_config;
                }
            }
            Err(err) => {
                crate::runtime::warn(format!("Theme '{}' was ignored: {}", theme_name, err));
            }
        }
    }

    if run_providers {
        let config_providers = config.config_providers.clone();
        if !config_providers.is_empty() {
            let mut current = serde_json::to_value(&config).unwrap_or_default();
            for provider in &config_providers {
                if let Ok(modified) = run_config_provider(provider, &current) {
                    current = modified;
                }
            }
            config = serde_json::from_value(current).unwrap_or(config);
        }
    }

    overrides.apply(&mut config);
    config
}

pub fn default_config_path() -> PathBuf {
    config_dir().join("xfetch").join("config.jsonc")
}

pub fn default_themes_dir() -> PathBuf {
    config_dir().join("xfetch").join("themes")
}
