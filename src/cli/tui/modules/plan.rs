use super::keys::{canonical_core_keys, flatten};
use super::tree::filter_tree;
use crate::config::{Config, ModuleConfig};
use std::collections::HashSet;

#[derive(Clone)]
pub(crate) struct ModulePlan {
    pub(super) working: Vec<ModuleConfig>,
    pub(super) enabled: HashSet<String>,
    pub(super) plugin_enabled: HashSet<String>,
}

impl ModulePlan {
    pub(crate) fn new(config: &Config) -> Self {
        let working = config.modules.clone();
        let all_keys = flatten(&working);
        let enabled = all_keys.iter().cloned().collect();
        let plugin_enabled = all_keys
            .into_iter()
            .filter(|key| key.starts_with("plugin:"))
            .collect();
        Self {
            working,
            enabled,
            plugin_enabled,
        }
    }

    pub(crate) fn field_keys(&self, _share_hide: &[String]) -> Vec<String> {
        let mut keys: Vec<String> = flatten(&self.working);
        for key in canonical_core_keys() {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        keys
    }

    pub(crate) fn is_enabled(&self, key: &str) -> bool {
        self.enabled.contains(key)
    }

    pub(crate) fn toggle(&mut self, key: &str) {
        if self.enabled.contains(key) {
            self.enabled.remove(key);
            if key.starts_with("plugin:") {
                self.plugin_enabled.remove(key);
            }
        } else {
            self.enabled.insert(key.to_string());
            if key.starts_with("plugin:") {
                self.plugin_enabled.insert(key.to_string());
            }
        }
    }

    pub(crate) fn is_plugin_enabled(&self, key: &str) -> bool {
        self.plugin_enabled.contains(key)
    }

    pub(crate) fn set_plugin(&mut self, key: &str, enabled: bool) {
        if enabled {
            self.plugin_enabled.insert(key.to_string());
            self.enabled.insert(key.to_string());
        } else {
            self.plugin_enabled.remove(key);
            self.enabled.remove(key);
        }
    }

    pub(crate) fn preview_modules_with_plugins(&self, include_plugins: bool) -> Vec<ModuleConfig> {
        self.append_extras(
            filter_tree(
                &self.working,
                &self.enabled,
                &self.plugin_enabled,
                !include_plugins,
            ),
            include_plugins,
        )
    }

    pub(crate) fn save_modules(&self) -> Vec<ModuleConfig> {
        self.append_extras(
            filter_tree(&self.working, &self.enabled, &self.plugin_enabled, false),
            true,
        )
    }
}
