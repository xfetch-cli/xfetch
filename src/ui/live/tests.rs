use super::*;

fn policy() -> LivePolicy {
    LivePolicy {
        modules: &["cpu", "memory"],
        default_refresh_secs: 2,
    }
}

fn temp_config(content: &str) -> (PathBuf, PathBuf) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("xfetch_live_test_{}_{}", std::process::id(), n));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    std::fs::write(&path, content).unwrap();
    (dir, path)
}

// Live modules defaults to policy.
#[test]
fn test_live_modules_defaults_to_policy() {
    let config = Config::default();
    assert_eq!(live_modules(&config, &policy()), vec!["cpu", "memory"]);
}

// Live modules override.
#[test]
fn test_live_modules_override() {
    let config = Config {
        daemon_live_modules: Some(vec!["battery".to_string()]),
        ..Config::default()
    };
    assert_eq!(live_modules(&config, &policy()), vec!["battery"]);
}

// Live config uses simple modules.
#[test]
fn test_live_config_uses_simple_modules() {
    let config = Config::default();
    let live = live_config(&config, &["cpu".to_string(), "battery".to_string()]);
    assert_eq!(live.modules.len(), 2);
    for (idx, expected) in ["cpu", "battery"].iter().enumerate() {
        match &live.modules[idx] {
            ModuleConfig::Simple(k) => assert_eq!(k, expected),
            _ => panic!("expected a Simple module"),
        }
    }
}

// Reload watch detects change.
#[test]
fn test_reload_watch_detects_change() {
    let (dir, path) = temp_config("{\"show_colors\": true}");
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

// Maybe reload disabled is noop.
#[test]
fn test_maybe_reload_disabled_is_noop() {
    let (dir, path) = temp_config("{\"show_colors\": true}");
    let mut block = LiveBlock::build(&Config::default(), Some(path.to_str().unwrap()), false);
    assert!(!block.maybe_reload(Some(path.to_str().unwrap())));
    let _ = std::fs::remove_dir_all(&dir);
}

// Maybe reload applies config.
#[test]
fn test_maybe_reload_applies_config() {
    let (dir, path) = temp_config("{\"daemon_live_modules\": [\"os\"]}");
    let p = path.to_str().unwrap().to_string();
    let mut block = LiveBlock::build(&Config::default(), Some(&p), true);
    assert!(!block.maybe_reload(Some(&p)));

    std::thread::sleep(Duration::from_millis(30));
    std::fs::write(&path, "{\"daemon_live_modules\": [\"cpu\"]}").unwrap();
    assert!(block.maybe_reload(Some(&p)), "edited config must reload");
    assert_eq!(
        block.config.daemon_live_modules,
        Some(vec!["cpu".to_string()])
    );
    assert_eq!(block.config.modules.len(), 1);
    match &block.config.modules[0] {
        ModuleConfig::Simple(k) => assert_eq!(k, "cpu"),
        _ => panic!("expected a Simple module"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}
