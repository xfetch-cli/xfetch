use super::*;

fn item(name: &str, kind: &str) -> AddonItem {
    AddonItem {
        name: name.to_string(),
        kind: kind.to_string(),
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
