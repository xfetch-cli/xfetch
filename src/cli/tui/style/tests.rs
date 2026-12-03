use super::*;

// Style values can be set, read and removed.
#[test]
fn set_and_remove_style_values() {
    let mut state = ModuleStyleState::new(&Config::default());
    state.set("os", StyleField::Label, "System");
    assert_eq!(state.get("os", StyleField::Label), "System");
    state.set("os", StyleField::Label, "");
    assert_eq!(state.get("os", StyleField::Label), "");
}

// Applying style state feeds the preview config.
#[test]
fn apply_updates_config_maps() {
    let mut state = ModuleStyleState::new(&Config::default());
    state.set("cpu", StyleField::Color, "#00FF00");
    state.set("cpu", StyleField::Format, "{value}!");
    let mut config = Config::default();
    state.apply(&mut config);
    assert_eq!(
        config.colors.get("cpu").map(String::as_str),
        Some("#00FF00")
    );
    assert_eq!(
        config.formats.get("cpu").map(String::as_str),
        Some("{value}!")
    );
}

// Only changed maps are returned for JSONC persistence.
#[test]
fn extras_only_include_changed_maps() {
    let base = Config::default();
    let mut state = ModuleStyleState::new(&base);
    assert!(state.extras(&base).is_empty());
    state.set("os", StyleField::Icon, "X");
    let extras = state.extras(&base);
    assert!(extras.iter().any(|(key, _)| *key == "icons"));
}
