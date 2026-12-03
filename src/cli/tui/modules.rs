//! Core module plan shared by preview and save.
//!
//! The original module tree is kept intact. Only core entries are toggled for
//! the preview; plugin modules and anything added by extensions stay in the
//! saved config but are filtered out of the preview.

use crate::cli::modules as module_catalog;
use crate::config::{Config, ModuleConfig};
use std::collections::HashSet;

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

#[derive(Clone)]
pub(crate) struct ModulePlan {
    base: Vec<ModuleConfig>,
    enabled: HashSet<String>,
    plugin_enabled: HashSet<String>,
    order: Vec<String>,
}

impl ModulePlan {
    pub(crate) fn new(config: &Config) -> Self {
        let base = config.modules.clone();
        let enabled = flatten(&base)
            .into_iter()
            .filter(|key| is_core_key(key))
            .collect();
        let mut order = canonical_core_keys();
        for key in flatten(&base) {
            if is_core_key(&key) && !order.contains(&key) {
                order.push(key);
            }
        }
        let plugin_enabled = flatten(&base)
            .into_iter()
            .filter(|key| key.starts_with("plugin:"))
            .collect();
        Self {
            base,
            enabled,
            plugin_enabled,
            order,
        }
    }

    pub(crate) fn field_keys(&self, _share_hide: &[String]) -> Vec<String> {
        self.order.clone()
    }

    pub(crate) fn is_enabled(&self, key: &str) -> bool {
        self.enabled.contains(key)
    }

    pub(crate) fn toggle(&mut self, key: &str) {
        if self.enabled.contains(key) {
            self.enabled.remove(key);
        } else {
            self.enabled.insert(key.to_string());
        }
    }

    pub(crate) fn is_plugin_enabled(&self, key: &str) -> bool {
        self.plugin_enabled.contains(key)
    }

    pub(crate) fn set_plugin(&mut self, key: &str, enabled: bool) {
        if enabled {
            self.plugin_enabled.insert(key.to_string());
        } else {
            self.plugin_enabled.remove(key);
        }
    }

    pub(crate) fn preview_modules(&self) -> Vec<ModuleConfig> {
        self.append_extras(filter_tree(
            &self.base,
            &self.enabled,
            &self.plugin_enabled,
            true,
        ))
    }

    pub(crate) fn save_modules(&self) -> Vec<ModuleConfig> {
        self.append_extras(filter_tree(
            &self.base,
            &self.enabled,
            &self.plugin_enabled,
            false,
        ))
    }

    fn append_extras(&self, mut tree: Vec<ModuleConfig>) -> Vec<ModuleConfig> {
        let existing: HashSet<String> = flatten(&self.base).into_iter().collect();
        for key in &self.order {
            if self.enabled.contains(key) && !existing.contains(key) {
                tree.push(ModuleConfig::Simple(key.clone()));
            }
        }
        let mut plugins: Vec<&String> = self.plugin_enabled.iter().collect();
        plugins.sort();
        for key in plugins {
            if !existing.contains(key) {
                tree.push(ModuleConfig::Simple(key.clone()));
            }
        }
        tree
    }
}

fn filter_tree(
    nodes: &[ModuleConfig],
    enabled: &HashSet<String>,
    plugin_enabled: &HashSet<String>,
    preview: bool,
) -> Vec<ModuleConfig> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            ModuleConfig::Simple(key) if key.starts_with("plugin:") => {
                if !preview && plugin_enabled.contains(key) {
                    out.push(node.clone());
                }
            }
            ModuleConfig::Simple(key) => {
                if enabled.contains(key) {
                    out.push(node.clone());
                }
            }
            ModuleConfig::Group { title, modules } => {
                let children = filter_tree(modules, enabled, plugin_enabled, preview);
                if !children.is_empty() {
                    out.push(ModuleConfig::Group {
                        title: title.clone(),
                        modules: children,
                    });
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
