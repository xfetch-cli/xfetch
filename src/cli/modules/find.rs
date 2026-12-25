use super::{MODULES, ModuleInfo};

pub fn find(key: &str) -> Option<&'static ModuleInfo> {
    if let Some(info) = MODULES.iter().find(|info| info.key == key) {
        return Some(info);
    }
    if key.starts_with("packages:") && key.len() > "packages:".len() {
        return MODULES.iter().find(|info| info.key == "packages:<manager>");
    }
    if key.starts_with("plugin:") && key.len() > "plugin:".len() {
        return MODULES.iter().find(|info| info.key == "plugin:<name>");
    }
    None
}

pub fn is_known(key: &str) -> bool {
    find(key).is_some()
}
