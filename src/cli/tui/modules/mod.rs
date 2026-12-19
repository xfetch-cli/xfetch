//! Core module plan shared by preview and save.
//!
//! The working tree keeps plugins and extension-added entries intact. Core
//! entries are toggled for the preview; plugin modules stay in the saved
//! config and are filtered out of the preview unless addon execution is on.

mod edit;
mod tree;

use crate::cli::modules as module_catalog;
use crate::config::{Config, ModuleConfig};
use std::collections::HashSet;

use tree::filter_tree;

pub(crate) fn is_core_key(key: &str) -> bool {
    !key.starts_with("plugin:") && !key.contains('<')
}

pub(crate) fn flatten(nodes: &[ModuleConfig]) -> Vec<String> {
    let mut keys = Vec::new();
    for node in nodes {
        match node {
            ModuleConfig::Simple(key) => keys.push(key.clone()),
            ModuleConfig::Group { modules, .. } => keys.extend(flatten(modules)),
        }
    }
    keys
}

fn canonical_core_keys() -> Vec<String> {
    module_catalog::MODULES
        .iter()
        .filter(|info| is_core_key(info.key))
        .map(|info| info.key.to_string())
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModuleRow {
    pub key: Option<String>,
    pub title: Option<String>,
    pub depth: usize,
    pub path: Vec<usize>,
}

impl ModuleRow {
    pub(crate) fn is_group(&self) -> bool {
        self.title.is_some()
    }

    pub(crate) fn label(&self) -> &str {
        self.key
            .as_deref()
            .or(self.title.as_deref())
            .unwrap_or_default()
    }
}

#[derive(Clone)]
pub(crate) struct ModulePlan {
    working: Vec<ModuleConfig>,
    enabled: HashSet<String>,
    plugin_enabled: HashSet<String>,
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

#[cfg(test)]
mod tests;
