use super::super::ModulePlan;
use super::paths::{children_mut, node_mut, remove_at, split_path};
use crate::config::ModuleConfig;

impl ModulePlan {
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
}
