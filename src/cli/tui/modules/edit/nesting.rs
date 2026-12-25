use super::super::ModulePlan;
use super::paths::{children_mut, remove_at, split_path};
use crate::config::ModuleConfig;

impl ModulePlan {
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
}
