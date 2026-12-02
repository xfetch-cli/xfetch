use super::*;
use serde_json::json;

// Accepts known visual keys.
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

// Rejects execution keys.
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

// Drops schema without warning.
#[test]
fn drops_schema_without_warning() {
    let theme = json!({"$schema": "x", "layout": "minimal"});
    let (filtered, removed) = visual_subset(&theme).expect("subset");
    assert!(removed.is_empty());
    assert!(filtered.get("$schema").is_none());
}

// Validates safe names.
#[test]
fn validates_safe_names() {
    for name in ["dracula", "catppuccin-mocha", "gruvbox_dark", "v1.2"] {
        assert!(validate_name(name).is_ok(), "rejected {name}");
    }
    for name in ["", ".", "..", ".hidden", "a/b", "a\\b", "a b", "../x"] {
        assert!(validate_name(name).is_err(), "accepted {name}");
    }
}
