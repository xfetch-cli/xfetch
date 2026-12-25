use super::merge::deep_merge;
use super::parse::parse_jsonc_file;
use super::paths::{default_config_path, resolve_theme_path};
use crate::config::model::{Config, ConfigOverrides};
use crate::extensions::run_config_provider;
use std::path::PathBuf;

pub(super) fn load_config_inner(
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
