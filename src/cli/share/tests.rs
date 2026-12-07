use super::*;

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

// Share config disables addons and public ip.
#[test]
fn share_config_disables_addons_and_public_ip() {
    let config = Config {
        disable_ip_fetching: Some(false),
        info_plugins: vec![crate::config::InfoPluginConfig {
            plugin: "weather".to_string(),
            args: None,
            timeout_secs: None,
        }],
        effects: Some(crate::config::EffectConfigList::Single(
            crate::config::EffectConfig::default(),
        )),
        logo_animation: Some(crate::config::LogoAnimationConfig::default()),
        layers: vec![crate::config::LayerConfig {
            layer: "demo".to_string(),
            hooks: vec![crate::config::LayerHook::PreFetch],
            ..crate::config::LayerConfig::default()
        }],
        ..Config::default()
    };

    let shared = share_config(config);

    assert_eq!(shared.disable_ip_fetching, Some(true));
    assert!(shared.info_plugins.is_empty());
    assert!(shared.effects.is_none());
    assert!(shared.logo_animation.is_none());
    assert!(shared.layers.is_empty());
    assert_eq!(shared.layout.as_deref(), Some("minimal"));
    assert!(shared.no_color);
}

// Share arguments allow only the supported flags.
#[test]
fn share_arguments_allow_only_the_supported_flags() {
    assert!(allowed_args(["--share"]));
    assert!(allowed_args(["--share", "--json"]));
    assert!(allowed_args(["--config", "config.jsonc", "--share"]));
    assert!(allowed_args(["--share", "--config=config.jsonc"]));
    assert!(allowed_args(["--share", "-c", "config.jsonc"]));
    assert!(allowed_args(["--share", "-cconfig.jsonc"]));
    assert!(!allowed_args(["--share", "--get", "hostname"]));
    assert!(!allowed_args(["--share", "--layout", "minimal"]));
    assert!(!allowed_args(["--share", "--config"]));
}
