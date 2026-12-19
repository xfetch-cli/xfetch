use super::*;

impl ModulePlan {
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

    pub(super) fn append_extras(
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

pub(super) fn filter_tree(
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
