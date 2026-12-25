use super::config::{config_with_modules, is_special_key};
use crate::config::Config;

// Special keys are not probed.
#[test]
fn special_keys_are_not_probed() {
    assert!(is_special_key("header"));
    assert!(is_special_key("palette"));
    assert!(!is_special_key("os"));
    assert!(!is_special_key("packages:pacman"));
}

// Collect config only keeps module keys.
#[test]
fn collect_config_only_keeps_module_keys() {
    let config = Config::default();
    let keys = vec!["os".to_string(), "header".to_string(), "cpu".to_string()];
    let collected = config_with_modules(&config, &keys);
    assert_eq!(collected.modules.len(), 2);
}
