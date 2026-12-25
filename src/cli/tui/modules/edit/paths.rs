use crate::config::ModuleConfig;

pub(super) fn split_path(path: &[usize]) -> Option<(&[usize], usize)> {
    let (index, parent) = path.split_last()?;
    Some((parent, *index))
}

pub(super) fn node_mut<'a>(
    nodes: &'a mut [ModuleConfig],
    path: &[usize],
) -> Option<&'a mut ModuleConfig> {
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

pub(super) fn children_mut<'a>(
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

pub(super) fn remove_at(nodes: &mut Vec<ModuleConfig>, path: &[usize]) -> Option<ModuleConfig> {
    let (index, rest) = path.split_last()?;
    let parent = children_mut(nodes, rest)?;
    if *index < parent.len() {
        Some(parent.remove(*index))
    } else {
        None
    }
}
