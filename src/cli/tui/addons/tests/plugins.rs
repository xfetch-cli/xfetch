use super::*;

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
