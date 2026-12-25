use super::super::filter::{is_hidden, visible_modules};
use crate::config::ModuleConfig;

// Sensitive core modules are hidden by default.
#[test]
fn sensitive_core_modules_are_hidden_by_default() {
    for key in [
        "user",
        "hostname",
        "host",
        "header",
        "local_ip",
        "local_ip:v6",
        "public_ip",
        "interfaces",
        "palette",
        "plugin:weather",
    ] {
        assert!(is_hidden(key, &[]), "{key} should be hidden");
    }
}

// Regular modules are visible by default.
#[test]
fn regular_modules_are_visible_by_default() {
    for key in [
        "os",
        "kernel",
        "cpu",
        "memory",
        "disk",
        "packages",
        "packages:pacman",
        "shell",
        "terminal",
    ] {
        assert!(!is_hidden(key, &[]), "{key} should be visible");
    }
}

// Share hide accepts exact and prefix keys.
#[test]
fn share_hide_accepts_exact_and_prefix_keys() {
    let hide = vec![
        "disk".to_string(),
        "packages".to_string(),
        "plugin:weather".to_string(),
        "custom:*".to_string(),
    ];
    assert!(is_hidden("disk", &hide));
    assert!(is_hidden("packages", &hide));
    assert!(is_hidden("packages:pacman", &hide));
    assert!(is_hidden("plugin:weather", &hide));
    assert!(is_hidden("custom:thing", &hide));
    assert!(!is_hidden("cpu", &hide));
}

// Groups are dropped when all children are hidden.
#[test]
fn groups_are_dropped_when_all_children_are_hidden() {
    let modules = vec![
        ModuleConfig::Simple("os".to_string()),
        ModuleConfig::Group {
            title: "Private".to_string(),
            modules: vec![
                ModuleConfig::Simple("user".to_string()),
                ModuleConfig::Simple("hostname".to_string()),
            ],
        },
    ];
    let visible = visible_modules(&modules, &[]);
    assert_eq!(visible.len(), 1);
    assert!(matches!(&visible[0], ModuleConfig::Simple(key) if key.as_str() == "os"));
}
