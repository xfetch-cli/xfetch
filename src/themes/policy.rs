//! Theme trust policy.
//!
//! Theme files are remote input that is merged into the live config, so they
//! are restricted to the visual keys that `theme export` emits. Anything else
//! (plugins, providers, effects, daemon flags, ...) is rejected on install and
//! dropped before the merge, which prevents a registry or a local theme file
//! from changing execution behavior.

use serde_json::{Map, Value};

/// Keys a theme may set. Keep this in sync with `export_current_theme`.
pub const VISUAL_KEYS: &[&str] = &[
    "layout",
    "colors",
    "palette_style",
    "header_icons",
    "footer_text",
    "logo_path",
    "logo_color",
    "logo_colors",
    "show_colors",
];

/// Registry names become file names, so they must be a single safe component.
pub fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("theme name must not be empty".to_string());
    }
    if name.len() > 64 {
        return Err("theme name is too long".to_string());
    }
    if name.starts_with('.') {
        return Err("theme name must not start with a dot".to_string());
    }
    if !name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
    {
        return Err(format!(
            "theme name '{}' contains unsupported characters",
            name
        ));
    }
    if name == "." || name == ".." {
        return Err("invalid theme name".to_string());
    }
    Ok(())
}

/// Returns the visual-only subset of a theme value plus the keys that were
/// removed. `$schema` is accepted and dropped.
pub fn visual_subset(value: &Value) -> Result<(Value, Vec<String>), String> {
    let Some(object) = value.as_object() else {
        return Err("theme file must contain a JSON object".to_string());
    };

    let mut filtered = Map::new();
    let mut removed = Vec::new();
    for (key, item) in object {
        if key == "$schema" {
            continue;
        }
        if VISUAL_KEYS.contains(&key.as_str()) {
            filtered.insert(key.clone(), item.clone());
        } else {
            removed.push(key.clone());
        }
    }
    Ok((Value::Object(filtered), removed))
}

/// Rejects a theme that carries non-visual keys.
pub fn validate(value: &Value) -> Result<(), String> {
    let (_, removed) = visual_subset(value)?;
    if removed.is_empty() {
        return Ok(());
    }
    Err(format!(
        "theme files may only contain visual keys; rejected: {}",
        removed.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn accepts_known_visual_keys() {
        let theme = json!({
            "colors": {"os": "red"},
            "layout": "section",
            "logo_color": "blue",
            "show_colors": true
        });
        assert!(validate(&theme).is_ok());
        let (filtered, removed) = visual_subset(&theme).expect("subset");
        assert!(removed.is_empty());
        assert!(filtered.get("logo_color").is_some());
    }

    #[test]
    fn rejects_execution_keys() {
        let theme = json!({
            "colors": {"os": "red"},
            "config_providers": [{"extension": "config-roulette"}],
            "daemon": true
        });
        let err = validate(&theme).expect_err("must reject");
        assert!(err.contains("config_providers"));
        assert!(err.contains("daemon"));
    }

    #[test]
    fn drops_schema_without_warning() {
        let theme = json!({"$schema": "x", "layout": "minimal"});
        let (filtered, removed) = visual_subset(&theme).expect("subset");
        assert!(removed.is_empty());
        assert!(filtered.get("$schema").is_none());
    }

    #[test]
    fn validates_safe_names() {
        for name in ["dracula", "catppuccin-mocha", "gruvbox_dark", "v1.2"] {
            assert!(validate_name(name).is_ok(), "rejected {name}");
        }
        for name in ["", ".", "..", ".hidden", "a/b", "a\\b", "a b", "../x"] {
            assert!(validate_name(name).is_err(), "accepted {name}");
        }
    }
}
