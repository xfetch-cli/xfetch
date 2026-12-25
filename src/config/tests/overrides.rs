use crate::config::{Config, ConfigOverrides, ModuleConfig};

// Config overrides apply after theme.
#[test]
fn test_config_overrides_apply_after_theme() {
    let mut config = Config::default();
    let overrides = ConfigOverrides {
        theme: None,
        layout: Some("right".to_string()),
        modules: Some(vec![ModuleConfig::Simple("os".to_string())]),
        no_color: true,
        offline: true,
        no_cache: true,
    };
    overrides.apply(&mut config);
    assert_eq!(config.layout.as_deref(), Some("right"));
    assert_eq!(config.modules.len(), 1);
    assert!(config.no_color);
    assert_eq!(config.disable_ip_fetching, Some(true));
    assert_eq!(config.disable_cache, Some(true));
}

// Config overrides apply theme before merge.
#[test]
fn test_config_overrides_apply_theme_before_merge() {
    let mut value = serde_json::json!({"theme": "old"});
    let overrides = ConfigOverrides {
        theme: Some("new".to_string()),
        ..ConfigOverrides::default()
    };
    overrides.apply_before_theme(&mut value);
    assert_eq!(value["theme"], "new");
}
