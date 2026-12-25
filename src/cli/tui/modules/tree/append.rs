use super::super::{ModulePlan, flatten};
use crate::config::ModuleConfig;
use std::collections::HashSet;

impl ModulePlan {
    pub(in crate::cli::tui::modules) fn append_extras(
        &self,
        mut tree: Vec<ModuleConfig>,
        include_plugins: bool,
    ) -> Vec<ModuleConfig> {
        let existing: HashSet<String> = flatten(&self.working).into_iter().collect();
        let mut appended: HashSet<String> = HashSet::new();
        for key in self.field_keys(&[]) {
            if self.enabled.contains(&key)
                && !existing.contains(&key)
                && !key.starts_with("plugin:")
                && appended.insert(key.clone())
            {
                tree.push(ModuleConfig::Simple(key));
            }
        }
        if include_plugins {
            let mut plugins: Vec<&String> = self.plugin_enabled.iter().collect();
            plugins.sort();
            for key in plugins {
                if !existing.contains(key) && appended.insert(key.clone()) {
                    tree.push(ModuleConfig::Simple(key.clone()));
                }
            }
        }
        tree
    }
}
