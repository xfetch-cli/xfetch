use super::*;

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
