use super::*;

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
