use super::*;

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
