use super::inner::load_config_inner;
use super::parse::parse_jsonc_file;
use super::paths::default_config_path;
use crate::config::model::{Config, ConfigOverrides};
use std::path::PathBuf;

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
