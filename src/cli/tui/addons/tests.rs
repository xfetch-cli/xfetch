use super::*;

fn item(name: &str, kind: &str) -> AddonItem {
    AddonItem {
        name: name.to_string(),
        kind: kind.to_string(),
        description: None,
    }
}

// Plugins toggle info_plugins and logo animation entries.
#[test]
fn plugins_toggle_between_info_and_logo_animation() {
    let mut state = AddonState::new(&Config::default());
    let info = item("weather", "info_provider");
    state.toggle_plugin(&info);
    assert!(state.plugin_active("weather"));
    assert_eq!(state.info_plugins.len(), 1);
    state.toggle_plugin(&info);
    assert!(!state.plugin_active("weather"));
    assert!(state.info_plugins.is_empty());

    let logo = item("animate", "logo_animation");
    state.toggle_plugin(&logo);
    assert_eq!(
        state
            .logo_animation
            .as_ref()
            .and_then(|animation| animation.plugin.as_deref()),
        Some("animate")
    );
}

// Effects and extensions toggle their config lists.
#[test]
fn effects_and_extensions_toggle() {
    let mut state = AddonState::new(&Config::default());
    state.toggle_effect("glitch");
    assert!(state.effect_active("glitch"));
    state.toggle_extension("config-roulette");
    assert!(state.extension_active("config-roulette"));
    state.toggle_effect("glitch");
    state.toggle_extension("config-roulette");
    assert!(!state.effect_active("glitch"));
    assert!(!state.extension_active("config-roulette"));
}

// Changed addon values are offered to the JSONC save step.
#[test]
fn extras_only_include_changed_values() {
    let base = Config::default();
    let mut state = AddonState::new(&base);
    assert!(state.extras(&base).is_empty());
    state.toggle_effect("glitch");
    let extras = state.extras(&base);
    assert!(extras.iter().any(|(key, _)| *key == "effects"));
}

// A single configured effect keeps its single-object representation.
#[test]
fn single_effect_representation_is_preserved() {
    let base = Config {
        effects: Some(EffectConfigList::Single(EffectConfig {
            plugin: Some("glitch".to_string()),
            ..EffectConfig::default()
        })),
        ..Config::default()
    };
    let state = AddonState::new(&base);
    assert!(state.extras(&base).is_empty());
    assert!(matches!(
        state.effects_value(),
        Some(EffectConfigList::Single(_))
    ));
}

// Info plugin args and timeout are parsed and stored precisely.
#[test]
fn info_plugin_args_and_timeout_round_trip() {
    let base = Config::default();
    let mut state = AddonState::new(&base);
    let plugin = item("weather", "info_provider");
    state.plugins.push(plugin.clone());
    state.toggle_plugin(&plugin);
    let index = state
        .plugins
        .iter()
        .position(|item| item.name == "weather")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::Args, r#"{"city":"Paris"}"#)
        .unwrap();
    state
        .set_plugin_option(index, AddonField::TimeoutSecs, "15")
        .unwrap();
    let config = state.info_plugins.first().unwrap();
    assert_eq!(config.args, Some(serde_json::json!({"city":"Paris"})));
    assert_eq!(config.timeout_secs, Some(15));
    assert_eq!(
        state.plugin_option(index, AddonField::Args),
        r#"{"city":"Paris"}"#
    );
    assert!(
        state
            .extras(&base)
            .iter()
            .any(|(key, _)| *key == "info_plugins")
    );
}

// Logo animation plugins edit style, duration, fps, loop and timeout.
#[test]
fn logo_animation_options_round_trip() {
    let mut state = AddonState::new(&Config::default());
    let plugin = item("animate", "logo_animation");
    state.plugins.push(plugin.clone());
    state.toggle_plugin(&plugin);
    let index = state
        .plugins
        .iter()
        .position(|item| item.name == "animate")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::Style, "wave")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::DurationMs, "1200")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::Fps, "24")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::TimeoutSecs, "5")
        .unwrap();
    state.toggle_plugin_option(index, AddonField::Loop).unwrap();
    let config = state.logo_animation.as_ref().unwrap();
    assert_eq!(config.style.as_deref(), Some("wave"));
    assert_eq!(config.duration_ms, Some(1200));
    assert_eq!(config.fps, Some(24));
    assert_eq!(config.timeout_secs, Some(5));
    assert_eq!(config.loop_enabled, Some(true));
}

// Effects edit args and all effect-specific options.
#[test]
fn effect_options_round_trip() {
    let mut state = AddonState::new(&Config::default());
    state.effects.push(item("glitch", "effect"));
    let index = state
        .effects
        .iter()
        .position(|item| item.name == "glitch")
        .unwrap();
    state
        .set_effect_option(index, AddonField::Args, r#"["x"]"#)
        .unwrap();
    state
        .set_effect_option(index, AddonField::Style, "fast")
        .unwrap();
    state
        .set_effect_option(index, AddonField::DurationMs, "900")
        .unwrap();
    state
        .set_effect_option(index, AddonField::Fps, "30")
        .unwrap();
    state
        .set_effect_option(index, AddonField::TimeoutSecs, "3")
        .unwrap();
    let config = state
        .effect_configs
        .iter()
        .find(|effect| effect.plugin.as_deref() == Some("glitch"))
        .unwrap();
    assert_eq!(config.args, Some(serde_json::json!(["x"])));
    assert_eq!(config.style.as_deref(), Some("fast"));
    assert_eq!(config.duration_ms, Some(900));
    assert_eq!(config.fps, Some(30));
    assert_eq!(config.timeout_secs, Some(3));
}

// Extensions edit args and timeout.
#[test]
fn extension_options_round_trip() {
    let mut state = AddonState::new(&Config::default());
    state.extensions.push(item("roulette", "config_provider"));
    let index = state
        .extensions
        .iter()
        .position(|item| item.name == "roulette")
        .unwrap();
    state
        .set_extension_option(index, AddonField::Args, r#"{"seed":1}"#)
        .unwrap();
    state
        .set_extension_option(index, AddonField::TimeoutSecs, "7")
        .unwrap();
    let config = state
        .providers
        .iter()
        .find(|provider| provider.extension == "roulette")
        .unwrap();
    assert_eq!(config.args, Some(serde_json::json!({"seed":1})));
    assert_eq!(config.timeout_secs, Some(7));
}

// Invalid JSON args never reach the config.
#[test]
fn invalid_args_are_rejected() {
    let mut state = AddonState::new(&Config::default());
    state.effects.push(item("glitch", "effect"));
    let index = state
        .effects
        .iter()
        .position(|item| item.name == "glitch")
        .unwrap();
    assert!(
        state
            .set_effect_option(index, AddonField::Args, "{not json}")
            .is_err()
    );
    assert!(
        !state
            .effect_configs
            .iter()
            .any(|effect| effect.plugin.as_deref() == Some("glitch"))
    );
}

// Empty option values clear the field instead of writing an empty string.
#[test]
fn empty_options_clear_fields() {
    let base = Config {
        info_plugins: vec![InfoPluginConfig {
            plugin: "weather".to_string(),
            args: Some(serde_json::json!({"city":"Paris"})),
            timeout_secs: Some(9),
        }],
        ..Config::default()
    };
    let mut state = AddonState::new(&base);
    state.plugins.push(item("weather", "info_provider"));
    let index = state
        .plugins
        .iter()
        .position(|item| item.name == "weather")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::Args, "")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::TimeoutSecs, "")
        .unwrap();
    let config = state
        .info_plugins
        .iter()
        .find(|plugin| plugin.plugin == "weather")
        .unwrap();
    assert!(config.args.is_none());
    assert!(config.timeout_secs.is_none());
}

// Layer hooks, args and timeout are draft-editable and offered to save.
#[test]
fn layer_hooks_and_options_round_trip() {
    let base = Config::default();
    let mut state = AddonState::new(&base);
    state.layers.push(item("dev", "layer"));
    let index = 0;
    assert_eq!(state.layer_option(index, LayerField::PreFetch), "off");
    state
        .toggle_layer_field(index, LayerField::PreFetch)
        .unwrap();
    assert_eq!(state.layer_option(index, LayerField::PreFetch), "on");
    state
        .set_layer_option(index, LayerField::Args, r#"{"mode":"x"}"#)
        .unwrap();
    state
        .set_layer_option(index, LayerField::TimeoutSecs, "12")
        .unwrap();
    let extras = state.extras(&base);
    let layers = extras
        .iter()
        .find(|(key, _)| *key == "layers")
        .map(|(_, value)| value.clone())
        .expect("layers extra");
    assert_eq!(layers[0]["layer"], "dev");
    assert_eq!(layers[0]["hooks"][0], "pre_fetch");
    assert_eq!(layers[0]["timeout_secs"], 12);
    state
        .toggle_layer_field(index, LayerField::PreFetch)
        .unwrap();
    state.set_layer_option(index, LayerField::Args, "").unwrap();
    state
        .set_layer_option(index, LayerField::TimeoutSecs, "")
        .unwrap();
    assert!(state.layer_configs.is_empty());
}

// Logo animation frames_path round-trips as a single path or array.
#[test]
fn logo_animation_frames_path_round_trip() {
    let mut state = AddonState::new(&Config::default());
    let plugin = item("animate", "logo_animation");
    state.plugins.push(plugin.clone());
    state.toggle_plugin(&plugin);
    let index = state
        .plugins
        .iter()
        .position(|item| item.name == "animate")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::FramesPath, "/tmp/frames.txt")
        .unwrap();
    assert_eq!(
        state.plugin_option(index, AddonField::FramesPath),
        "/tmp/frames.txt"
    );
    state
        .set_plugin_option(index, AddonField::FramesPath, r#"["/a","/b"]"#)
        .unwrap();
    assert_eq!(
        state
            .logo_animation
            .as_ref()
            .and_then(|a| a.frames_path.as_ref()),
        Some(&FramePaths::Multiple(vec![
            "/a".to_string(),
            "/b".to_string()
        ]))
    );
    state
        .set_plugin_option(index, AddonField::FramesPath, "")
        .unwrap();
    assert!(
        state
            .logo_animation
            .as_ref()
            .and_then(|a| a.frames_path.as_ref())
            .is_none()
    );
}
