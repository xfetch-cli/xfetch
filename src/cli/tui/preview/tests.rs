use super::*;

// Compose without logo keeps content.
#[test]
fn compose_without_logo_keeps_content() {
    let content = vec!["one".to_string(), "two".to_string()];
    assert_eq!(
        compose(&content, 0, &[], 2, Arrangement::ContentOnly, 10, 4),
        vec!["one       ", "two       "]
    );
}

// Compose side by side when there is room.
#[test]
fn compose_side_by_side_when_there_is_room() {
    let content = vec!["content".to_string()];
    let logo = vec!["logo".to_string()];
    let lines = compose(&content, 4, &logo, 2, Arrangement::LogoLeft, 40, 3);
    assert!(lines[0].starts_with("logo  content"));
}

// Layout controls logo placement.
#[test]
fn layout_controls_logo_placement() {
    for (layout, expected) in [
        ("minimal", Arrangement::ContentOnly),
        ("right", Arrangement::LogoRight),
        ("horizontal", Arrangement::StackedFirst),
        ("bottom", Arrangement::StackedLast),
    ] {
        let config = Config {
            layout: Some(layout.to_string()),
            ..Config::default()
        };
        assert_eq!(
            PreviewStyle::from_config(&config).arrangement(4, 2, 80, true),
            expected
        );
    }
}

// Compose stacks when narrow.
#[test]
fn compose_stacks_when_narrow() {
    let content = vec!["content".to_string()];
    let logo = vec!["logo".to_string()];
    let lines = compose(&content, 12, &logo, 2, Arrangement::StackedFirst, 20, 4);
    assert_eq!(lines[0].trim(), "logo");
    assert_eq!(lines[2].trim(), "content");
}

// Preview never runs effects, animations or daemons, even with addons on.
#[test]
fn preview_policy_never_allows_effects_or_animations() {
    let mut config = Config {
        daemon: true,
        daemon_live: true,
        effects: Some(crate::config::EffectConfigList::Single(
            crate::config::EffectConfig {
                plugin: Some("glitch".to_string()),
                ..crate::config::EffectConfig::default()
            },
        )),
        logo_animation: Some(crate::config::LogoAnimationConfig {
            plugin: Some("animate".to_string()),
            ..crate::config::LogoAnimationConfig::default()
        }),
        info_plugins: vec![crate::config::InfoPluginConfig {
            plugin: "weather".to_string(),
            ..crate::config::InfoPluginConfig::default()
        }],
        config_providers: vec![crate::config::ConfigProviderConfig {
            extension: "roulette".to_string(),
            ..crate::config::ConfigProviderConfig::default()
        }],
        layers: vec![crate::config::LayerConfig {
            layer: "demo".to_string(),
            hooks: vec![crate::config::LayerHook::PostRender],
            ..crate::config::LayerConfig::default()
        }],
        ..Config::default()
    };
    apply_execution_policy(&mut config, true);
    assert!(config.effects.is_none());
    assert!(config.logo_animation.is_none());
    assert!(!config.daemon);
    assert!(!config.daemon_live);
    assert!(config.config_providers.is_empty());
    assert!(config.layers.is_empty());
    assert_eq!(config.info_plugins.len(), 1);
}

// With addon execution off, info plugins are cleared too.
#[test]
fn preview_policy_clears_plugins_when_addons_are_off() {
    let mut config = Config {
        info_plugins: vec![crate::config::InfoPluginConfig {
            plugin: "weather".to_string(),
            ..crate::config::InfoPluginConfig::default()
        }],
        ..Config::default()
    };
    apply_execution_policy(&mut config, false);
    assert!(config.info_plugins.is_empty());
}

// Animation frames_path can remain for a static preview while plugin execution is cleared.
#[test]
fn preview_policy_keeps_static_frames_without_plugin() {
    let mut config = Config {
        logo_animation: Some(crate::config::LogoAnimationConfig {
            plugin: Some("animate".to_string()),
            frames_path: Some(crate::config::FramePaths::Single("/tmp/f".to_string())),
            ..Default::default()
        }),
        ..Config::default()
    };
    apply_execution_policy(&mut config, false);
    let animation = config.logo_animation.expect("frames remain");
    assert!(animation.plugin.is_none());
    assert!(animation.frames_path.is_some());
}
