use crate::addons::model::AddonKind;
use std::fs;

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

// Infers the name from a directory path ending in a dot.
#[test]
fn infers_name_from_dot_directory() {
    let parent = std::env::temp_dir().join(format!(
        "xfetch-infer-dot-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let directory = parent.join("dev");
    fs::create_dir_all(&directory).expect("create temp layer");
    let source = format!("{}/", directory.display());
    assert_eq!(
        infer_name(AddonKind::Layer, &source, None).expect("name"),
        "dev"
    );
    let _ = fs::remove_dir_all(parent);
}

// Drops the host target triple from a downloaded layer release asset name.
#[cfg(windows)]
#[test]
fn infers_layer_name_from_target_asset() {
    let target = crate::addons::prebuilt::host_target_keys()
        .into_iter()
        .next()
        .expect("host target");
    let asset = format!("xfetch-layer-wasm-{target}");
    assert_eq!(
        infer_name(AddonKind::Layer, &asset, None).expect("name"),
        "wasm"
    );
    let path = format!("C:\\downloads\\{asset}");
    assert_eq!(
        infer_name(AddonKind::Layer, &path, None).expect("name"),
        "wasm"
    );
}
