use crate::cli::modules as module_catalog;
use crate::config::ModuleConfig;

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

pub(super) fn canonical_core_keys() -> Vec<String> {
    module_catalog::MODULES
        .iter()
        .filter(|info| is_core_key(info.key))
        .map(|info| info.key.to_string())
        .collect()
}
