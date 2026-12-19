//! Core module plan shared by preview and save.
//!
//! The working tree keeps plugins and extension-added entries intact. Core
//! entries are toggled for the preview; plugin modules stay in the saved
//! config and are filtered out of the preview unless addon execution is on.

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

    pub(crate) fn rows(&self) -> Vec<ModuleRow> {
        let mut rows = Vec::new();
        collect_rows(&self.working, 0, &mut Vec::new(), &mut rows);
        let existing: HashSet<String> = flatten(&self.working).into_iter().collect();
        for key in canonical_core_keys() {
            if !existing.contains(&key) {
                rows.push(ModuleRow {
                    key: Some(key),
                    title: None,
                    depth: 0,
                    path: Vec::new(),
                });
            }
        }
        let mut plugins: Vec<&String> = self.plugin_enabled.iter().collect();
        plugins.sort();
        for key in plugins {
            if !existing.contains(key) {
                rows.push(ModuleRow {
                    key: Some(key.clone()),
                    title: None,
                    depth: 0,
                    path: Vec::new(),
                });
            }
        }
        rows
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

    pub(crate) fn move_up(&mut self, path: &[usize]) -> bool {
        let Some((parent_path, index)) = split_path(path) else {
            return false;
        };
        if index > 0 {
            let Some(parent) = children_mut(&mut self.working, parent_path) else {
                return false;
            };
            parent.swap(index, index - 1);
            return true;
        }
        if parent_path.is_empty() {
            return false;
        }
        let group_index = parent_path[parent_path.len() - 1];
        let parent_parent = &parent_path[..parent_path.len() - 1];
        let Some(node) = remove_at(&mut self.working, path) else {
            return false;
        };
        let Some(parent) = children_mut(&mut self.working, parent_parent) else {
            return false;
        };
        parent.insert(group_index, node);
        true
    }

    pub(crate) fn move_down(&mut self, path: &[usize]) -> bool {
        let Some((parent_path, index)) = split_path(path) else {
            return false;
        };
        let sibling_count = children_mut(&mut self.working, parent_path)
            .map(|parent| parent.len())
            .unwrap_or(0);
        if index + 1 < sibling_count {
            let Some(parent) = children_mut(&mut self.working, parent_path) else {
                return false;
            };
            parent.swap(index, index + 1);
            return true;
        }
        if parent_path.is_empty() {
            return false;
        }
        let group_index = parent_path[parent_path.len() - 1];
        let parent_parent = &parent_path[..parent_path.len() - 1];
        let Some(node) = remove_at(&mut self.working, path) else {
            return false;
        };
        let Some(parent) = children_mut(&mut self.working, parent_parent) else {
            return false;
        };
        parent.insert(group_index + 1, node);
        true
    }

    pub(crate) fn indent(&mut self, path: &[usize]) -> bool {
        let Some((parent_path, index)) = split_path(path) else {
            return false;
        };
        if index == 0 {
            return false;
        }
        let previous_is_group = children_mut(&mut self.working, parent_path)
            .and_then(|parent| parent.get(index - 1))
            .is_some_and(|node| matches!(node, ModuleConfig::Group { .. }));
        if !previous_is_group {
            return false;
        }
        let previous_path: Vec<usize> = parent_path
            .iter()
            .copied()
            .chain(std::iter::once(index - 1))
            .collect();
        let Some(node) = remove_at(&mut self.working, path) else {
            return false;
        };
        let Some(group) = children_mut(&mut self.working, &previous_path) else {
            return false;
        };
        group.push(node);
        true
    }

    pub(crate) fn outdent(&mut self, path: &[usize]) -> bool {
        let Some((parent_path, index)) = split_path(path) else {
            return false;
        };
        if parent_path.is_empty() {
            return false;
        }
        let group_index = parent_path[parent_path.len() - 1];
        let parent_parent = &parent_path[..parent_path.len() - 1];
        let Some(node) = remove_at(&mut self.working, path) else {
            return false;
        };
        let Some(parent) = children_mut(&mut self.working, parent_parent) else {
            return false;
        };
        parent.insert(group_index + 1, node);
        let _ = index;
        true
    }

    pub(crate) fn create_group(&mut self, path: &[usize], title: String) -> bool {
        let Some((parent_path, index)) = split_path(path) else {
            return false;
        };
        let Some(node) = remove_at(&mut self.working, path) else {
            return false;
        };
        let Some(parent) = children_mut(&mut self.working, parent_path) else {
            return false;
        };
        parent.insert(
            index,
            ModuleConfig::Group {
                title,
                modules: vec![node],
            },
        );
        true
    }

    pub(crate) fn rename_group(&mut self, path: &[usize], title: String) -> bool {
        let Some(ModuleConfig::Group { title: current, .. }) = node_mut(&mut self.working, path)
        else {
            return false;
        };
        *current = title;
        true
    }

    pub(crate) fn dissolve_group(&mut self, path: &[usize]) -> bool {
        let Some((parent_path, index)) = split_path(path) else {
            return false;
        };
        let Some(ModuleConfig::Group { modules, .. }) = remove_at(&mut self.working, path) else {
            return false;
        };
        let Some(parent) = children_mut(&mut self.working, parent_path) else {
            return false;
        };
        for (offset, module) in modules.into_iter().enumerate() {
            parent.insert(index + offset, module);
        }
        true
    }

    fn append_extras(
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

fn collect_rows(
    nodes: &[ModuleConfig],
    depth: usize,
    path: &mut Vec<usize>,
    rows: &mut Vec<ModuleRow>,
) {
    for (index, node) in nodes.iter().enumerate() {
        path.push(index);
        match node {
            ModuleConfig::Simple(key) => rows.push(ModuleRow {
                key: Some(key.clone()),
                title: None,
                depth,
                path: path.clone(),
            }),
            ModuleConfig::Group { title, modules } => {
                let before = rows.len();
                collect_rows(modules, depth + 1, path, rows);
                if rows.len() > before {
                    rows.insert(
                        before,
                        ModuleRow {
                            key: None,
                            title: Some(title.clone()),
                            depth,
                            path: path.clone(),
                        },
                    );
                }
            }
        }
        path.pop();
    }
}

fn split_path(path: &[usize]) -> Option<(&[usize], usize)> {
    let (index, parent) = path.split_last()?;
    Some((parent, *index))
}

fn node_mut<'a>(nodes: &'a mut [ModuleConfig], path: &[usize]) -> Option<&'a mut ModuleConfig> {
    let (index, rest) = path.split_first()?;
    let node = nodes.get_mut(*index)?;
    if rest.is_empty() {
        return Some(node);
    }
    match node {
        ModuleConfig::Group { modules, .. } => node_mut(modules, rest),
        ModuleConfig::Simple(_) => None,
    }
}

fn children_mut<'a>(
    nodes: &'a mut Vec<ModuleConfig>,
    path: &[usize],
) -> Option<&'a mut Vec<ModuleConfig>> {
    if path.is_empty() {
        return Some(nodes);
    }
    let (index, rest) = path.split_first()?;
    match nodes.get_mut(*index)? {
        ModuleConfig::Group { modules, .. } => children_mut(modules, rest),
        ModuleConfig::Simple(_) => None,
    }
}

fn remove_at(nodes: &mut Vec<ModuleConfig>, path: &[usize]) -> Option<ModuleConfig> {
    let (index, rest) = path.split_last()?;
    let parent = children_mut(nodes, rest)?;
    if *index < parent.len() {
        Some(parent.remove(*index))
    } else {
        None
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
