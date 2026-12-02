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

pub(crate) struct ModulePlan {
    base: Vec<ModuleConfig>,
    enabled: HashSet<String>,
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
        Self {
            base,
            enabled,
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

    pub(crate) fn preview_modules(&self) -> Vec<ModuleConfig> {
        self.append_extras(filter_tree(&self.base, &self.enabled, true))
    }

    pub(crate) fn save_modules(&self) -> Vec<ModuleConfig> {
        self.append_extras(filter_tree(&self.base, &self.enabled, false))
    }

    fn append_extras(&self, mut tree: Vec<ModuleConfig>) -> Vec<ModuleConfig> {
        let existing: HashSet<String> = flatten(&self.base).into_iter().collect();
        for key in &self.order {
            if self.enabled.contains(key) && !existing.contains(key) {
                tree.push(ModuleConfig::Simple(key.clone()));
            }
        }
        tree
    }
}

fn filter_tree(
    nodes: &[ModuleConfig],
    enabled: &HashSet<String>,
    preview: bool,
) -> Vec<ModuleConfig> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            ModuleConfig::Simple(key) if key.starts_with("plugin:") => {
                if !preview {
                    out.push(node.clone());
                }
            }
            ModuleConfig::Simple(key) => {
                if enabled.contains(key) {
                    out.push(node.clone());
                }
            }
            ModuleConfig::Group { title, modules } => {
                let children = filter_tree(modules, enabled, preview);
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
mod tests {
    use super::*;

    fn config(modules: Vec<ModuleConfig>) -> Config {
        Config {
            modules,
            ..Config::default()
        }
    }

    #[test]
    fn preview_drops_plugins_and_disabled_modules() {
        let plan = ModulePlan::new(&config(vec![
            ModuleConfig::Simple("os".to_string()),
            ModuleConfig::Simple("plugin:weather".to_string()),
        ]));
        let preview = plan.preview_modules();
        assert_eq!(flatten(&preview), vec!["os"]);
    }

    #[test]
    fn save_preserves_plugins_and_groups() {
        let plan = ModulePlan::new(&config(vec![ModuleConfig::Group {
            title: "System".to_string(),
            modules: vec![
                ModuleConfig::Simple("os".to_string()),
                ModuleConfig::Simple("plugin:weather".to_string()),
            ],
        }]));
        let saved = plan.save_modules();
        assert_eq!(flatten(&saved), vec!["os", "plugin:weather"]);
        assert!(matches!(&saved[0], ModuleConfig::Group { title, .. } if title == "System"));
    }

    #[test]
    fn toggling_a_disabled_module_adds_it_to_save() {
        let mut plan = ModulePlan::new(&config(vec![ModuleConfig::Simple("os".to_string())]));
        plan.toggle("os");
        plan.toggle("cpu");
        assert_eq!(flatten(&plan.preview_modules()), vec!["cpu"]);
        assert_eq!(flatten(&plan.save_modules()), vec!["cpu"]);
    }
}
