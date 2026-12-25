use super::*;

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
