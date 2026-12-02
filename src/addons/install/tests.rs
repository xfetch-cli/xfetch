use super::*;

// Infers plugin name from wasm file.
#[test]
fn infers_plugin_name_from_wasm_file() {
    assert_eq!(
        infer_name(AddonKind::Plugin, "/tmp/xfetch-plugin-weather.wasm", None).expect("name"),
        "weather"
    );
}

// Infers effect name from directory.
#[test]
fn infers_effect_name_from_directory() {
    assert_eq!(
        infer_name(AddonKind::Effect, "/tmp/effects/wasm-matrix", None).expect("name"),
        "wasm-matrix"
    );
}

// Infers name from url.
#[test]
fn infers_name_from_url() {
    assert_eq!(
        infer_name(
            AddonKind::Extension,
            "https://example.com/xfetch-extension-night-mode.wasm",
            None
        )
        .expect("name"),
        "night-mode"
    );
}

// Accepts remote shorthand.
#[test]
fn accepts_remote_shorthand() {
    assert_eq!(
        infer_name(AddonKind::Plugin, "weather", None).expect("name"),
        "weather"
    );
    assert_eq!(
        infer_name(AddonKind::Plugin, "plugins/weather", None).expect("name"),
        "weather"
    );
}

// Override wins.
#[test]
fn override_wins() {
    assert_eq!(
        infer_name(AddonKind::Plugin, "/tmp/plugin.wasm", Some("custom")).expect("name"),
        "custom"
    );
}
