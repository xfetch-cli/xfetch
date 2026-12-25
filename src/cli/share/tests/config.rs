use super::super::config::share_config;
use crate::config::Config;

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
