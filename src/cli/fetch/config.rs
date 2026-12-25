use crate::config::{Config, ModuleConfig};

pub(super) fn config_with_modules(config: &Config, keys: &[String]) -> Config {
    let mut config = config.clone();
    config.modules = keys
        .iter()
        .filter(|key| !is_special_key(key))
        .map(|key| {
            let probe = if key == "packages_breakdown" {
                "packages"
            } else {
                key
            };
            ModuleConfig::Simple(probe.to_string())
        })
        .collect();
    config
}

pub(super) fn is_special_key(key: &str) -> bool {
    matches!(key, "palette" | "header" | "sep" | "version" | "name")
}
