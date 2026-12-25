use super::super::live::{ReloadWatch, live_config, live_modules};
use crate::config::{Config, ModuleConfig};
use crate::info::platform::windows::live::LIVE_MODULES;
use std::time::Duration;

// Live modules default to windows policy.
#[test]
fn test_live_modules_default_to_windows_policy() {
    let config = Config::default();
    let modules = live_modules(&config);
    let expected: Vec<String> = LIVE_MODULES.iter().map(|m| m.to_string()).collect();
    assert_eq!(modules, expected);
}

// Live modules override.
#[test]
fn test_live_modules_override() {
    let config = Config {
        daemon_live_modules: Some(vec!["battery".to_string()]),
        ..Config::default()
    };
    assert_eq!(live_modules(&config), vec!["battery"]);
}

// Live config uses simple modules.
#[test]
fn test_live_config_uses_simple_modules() {
    let config = Config::default();
    let live = live_config(&config, &["cpu".to_string(), "battery".to_string()]);
    assert_eq!(live.modules.len(), 2);
    for (idx, expected) in ["cpu", "battery"].iter().enumerate() {
        match &live.modules[idx] {
            ModuleConfig::Simple(key) => assert_eq!(key, expected),
            _ => panic!("expected a Simple module"),
        }
    }
}

// Reload watch detects change.
#[test]
fn test_reload_watch_detects_change() {
    let dir = std::env::temp_dir().join(format!("xfetch_win_reload_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    std::fs::write(&path, "{\"show_colors\": true}").unwrap();

    let config = Config::default();
    let mut watch = ReloadWatch::default();
    let p = path.to_str().unwrap();
    watch.snapshot(&config, Some(p));
    assert!(
        !watch.changed(&config, Some(p)),
        "unchanged file must not reload"
    );

    std::thread::sleep(Duration::from_millis(30));
    std::fs::write(&path, "{\"show_colors\": false}").unwrap();
    assert!(watch.changed(&config, Some(p)), "edited file must reload");

    let _ = std::fs::remove_dir_all(&dir);
}
