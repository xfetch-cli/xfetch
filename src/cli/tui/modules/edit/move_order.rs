use super::super::ModulePlan;
use super::paths::{children_mut, remove_at, split_path};

impl ModulePlan {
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
}
