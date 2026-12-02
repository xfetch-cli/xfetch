//! JSONC persistence for the TUI.

use crate::cli::jsonc_edit;
use crate::config::{Config, ModuleConfig, parse_jsonc_str_strict};
use serde_json::Value;
use std::fs;
use std::path::Path;

pub(crate) fn save(
    path: &Path,
    layout: &str,
    theme: Option<&str>,
    show_keys: bool,
    show_colors: bool,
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
    content = set_jsonc_value(&content, "layout", &Value::String(layout.to_string()))?;
    content = set_jsonc_value(&content, "show_keys", &Value::Bool(show_keys))?;
    content = set_jsonc_value(&content, "show_colors", &Value::Bool(show_colors))?;
    if let Some(theme) = theme {
        content = set_jsonc_value(&content, "theme", &Value::String(theme.to_string()))?;
    }
    if let Some(modules) = modules {
        content = set_jsonc_value(&content, "modules", &modules_value(modules))?;
    }
    if let Some(share_hide) = share_hide {
        content = set_jsonc_value(
            &content,
            "share_hide",
            &Value::Array(
                share_hide
                    .iter()
                    .map(|key| Value::String(key.clone()))
                    .collect(),
            ),
        )?;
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

fn modules_value(modules: &[ModuleConfig]) -> Value {
    Value::Array(modules.iter().map(module_value).collect())
}

fn module_value(module: &ModuleConfig) -> Value {
    match module {
        ModuleConfig::Simple(key) => Value::String(key.clone()),
        ModuleConfig::Group { title, modules } => serde_json::json!({
            "type": "group",
            "title": title,
            "modules": modules.iter().map(module_value).collect::<Vec<_>>(),
        }),
    }
}

fn set_jsonc_value(content: &str, key: &str, value: &Value) -> Result<String, String> {
    let encoded =
        serde_json::to_string(value).map_err(|err| format!("cannot serialize '{key}': {err}"))?;
    let path = [jsonc_edit::Segment::Key(key.to_string())];
    if let Some(updated) = jsonc_edit::replace_value_preserving(content, &path, &encoded) {
        return Ok(updated);
    }
    let root = parse_jsonc_str_strict(content)?;
    let object = root
        .as_object()
        .ok_or_else(|| "config root is not an object".to_string())?;
    if object.contains_key(key) {
        return Err(format!("cannot update existing key '{key}'"));
    }
    let Some(brace) = content.find('{') else {
        return Err("config root has no object".to_string());
    };
    let mut updated = String::with_capacity(content.len() + encoded.len() + key.len() + 8);
    updated.push_str(&content[..=brace]);
    updated.push_str(&format!("\n  \"{key}\": {encoded}"));
    if !object.is_empty() {
        updated.push(',');
    }
    updated.push_str(&content[brace + 1..]);
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_preserves_comments_and_writes_arrays() {
        let dir = std::env::temp_dir().join(format!("xfetch-tui-save-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.jsonc");
        fs::write(
            &path,
            "{\n  // keep\n  \"layout\": \"section\",\n  \"modules\": [\"os\"]\n}\n",
        )
        .unwrap();

        save(
            &path,
            "tree",
            Some("nord"),
            true,
            false,
            Some(&[ModuleConfig::Simple("os".to_string())]),
            Some(&["hostname".to_string()]),
        )
        .expect("save");

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("// keep"));
        let parsed = parse_jsonc_str_strict(&text).unwrap();
        assert_eq!(parsed["layout"], serde_json::json!("tree"));
        assert_eq!(parsed["show_keys"], serde_json::json!(true));
        assert_eq!(parsed["theme"], serde_json::json!("nord"));
        assert_eq!(parsed["share_hide"], serde_json::json!(["hostname"]));
        assert_eq!(parsed["modules"], serde_json::json!(["os"]));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_preserves_a_leading_bom() {
        let dir = std::env::temp_dir().join(format!("xfetch-tui-bom-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.jsonc");
        fs::write(&path, "\u{feff}{\n  \"layout\": \"section\"\n}\n").unwrap();
        save(&path, "tree", None, true, false, None, None).expect("save");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.starts_with('\u{feff}'));
        let parsed = parse_jsonc_str_strict(&text).unwrap();
        assert_eq!(parsed["layout"], serde_json::json!("tree"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_serializes_groups_with_the_template_marker() {
        let dir = std::env::temp_dir().join(format!("xfetch-tui-group-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.jsonc");
        fs::write(&path, "{\n}\n").unwrap();
        let modules = vec![ModuleConfig::Group {
            title: "Hardware".to_string(),
            modules: vec![ModuleConfig::Simple("cpu".to_string())],
        }];
        save(&path, "section", None, false, false, Some(&modules), None).expect("save");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"type\":\"group\""));
        assert!(text.contains("\"title\":\"Hardware\""));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_refuses_invalid_existing_config() {
        let dir = std::env::temp_dir().join(format!("xfetch-tui-bad-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.jsonc");
        fs::write(&path, "{ not json").unwrap();
        let err = save(&path, "section", None, false, false, Some(&[]), Some(&[]))
            .expect_err("invalid config must be rejected");
        assert!(err.contains("invalid JSON") || err.contains("expected"));
        let _ = fs::remove_dir_all(&dir);
    }
}
