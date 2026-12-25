use super::edit::set_jsonc_path;
use super::values::{modules_value, strings_value};
use crate::config::{Config, ModuleConfig, parse_jsonc_str_strict};
use serde_json::Value;
use std::fs;
use std::path::Path;

pub(crate) fn save(
    path: &Path,
    updates: &[(&str, Value)],
    modules: Option<&[ModuleConfig]>,
    share_hide: Option<&[String]>,
) -> Result<(), String> {
    let mut content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => "{\n}\n".to_string(),
        Err(err) => {
            return Err(format!("cannot read '{}': {err}", path.display()));
        }
    };
    let bom = content.starts_with('\u{feff}');
    if bom {
        content.remove(0);
    }
    for (key, value) in updates {
        content = set_jsonc_path(&content, key, value, false)?;
    }
    if let Some(modules) = modules {
        content = set_jsonc_path(&content, "modules", &modules_value(modules), true)?;
    }
    if let Some(share_hide) = share_hide {
        content = set_jsonc_path(&content, "share_hide", &strings_value(share_hide), true)?;
    }

    let parsed = parse_jsonc_str_strict(&content)?;
    serde_json::from_value::<Config>(parsed)
        .map_err(|err| format!("refusing to write an invalid config: {err}"))?;

    if bom {
        content.insert(0, '\u{feff}');
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("cannot create '{}': {err}", parent.display()))?;
    }
    crate::atomic_fs::write_atomic(path, content.as_bytes())
        .map_err(|err| format!("cannot write '{}': {err}", path.display()))?;
    Ok(())
}
