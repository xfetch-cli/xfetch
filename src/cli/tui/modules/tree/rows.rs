use super::super::keys::canonical_core_keys;
use super::super::{ModulePlan, ModuleRow, flatten};
use crate::config::ModuleConfig;
use std::collections::HashSet;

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
