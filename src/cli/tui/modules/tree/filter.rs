use crate::config::ModuleConfig;
use std::collections::HashSet;

pub(in crate::cli::tui::modules) fn filter_tree(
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
