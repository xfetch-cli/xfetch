use super::*;
use crate::config::{Config, ModuleConfig};

fn config_with_modules(modules: Vec<ModuleConfig>) -> Config {
    Config {
        modules,
        ..Config::default()
    }
}

// Info snippet includes module key.
#[test]
fn info_snippet_includes_module_key() {
    let snippet = config_snippet(AddonKind::Plugin, "weather", Some("info_provider"));
    let text = snippet.join("\n");
    assert!(text.contains("\"info_plugins\""));
    assert!(text.contains("\"plugin:weather\""));
}

// Logo snippet uses logo animation.
#[test]
fn logo_snippet_uses_logo_animation() {
    let snippet = config_snippet(AddonKind::Plugin, "animate-logo", Some("logo_animation"));
    let text = snippet.join("\n");
    assert!(text.contains("\"logo_animation\""));
    assert!(!text.contains("\"info_plugins\""));
}

// Effect and extension snippets use their keys.
#[test]
fn effect_and_extension_snippets_use_their_keys() {
    let effect = config_snippet(AddonKind::Effect, "matrix", None).join("\n");
    let extension = config_snippet(AddonKind::Extension, "night", None).join("\n");
    assert!(effect.contains("\"effects\""));
    assert!(extension.contains("\"config_providers\""));
}

// Layer snippets show the direct command and hook config.
#[test]
fn layer_snippet_shows_command_and_hooks() {
    let layer = config_snippet(AddonKind::Layer, "demo", None).join("\n");
    assert!(layer.contains("xfetch demo"));
    assert!(layer.contains("\"layers\""));
    assert!(layer.contains("\"pre_fetch\""));
    assert!(layer.contains("\"post_render\""));
}

// Info plugin enabled only when module is present.
#[test]
fn info_plugin_enabled_only_when_module_is_present() {
    let mut config = config_with_modules(vec![ModuleConfig::Simple("os".to_string())]);
    config.info_plugins.push(crate::config::InfoPluginConfig {
        plugin: "weather".to_string(),
        args: None,
        timeout_secs: None,
    });
    assert!(!is_enabled(AddonKind::Plugin, "weather", &config));

    config
        .modules
        .push(ModuleConfig::Simple("plugin:weather".to_string()));
    assert!(is_enabled(AddonKind::Plugin, "weather", &config));
}

// Wasm artifacts use the same name on every platform. Appending the native
// `.exe` suffix on Windows made installers, listers and runners disagree.
#[test]
fn wasm_names_do_not_include_the_windows_executable_suffix() {
    for (kind, prefix) in [
        (AddonKind::Plugin, "xfetch-plugin-"),
        (AddonKind::Effect, "xfetch-effect-"),
        (AddonKind::Extension, "xfetch-extension-"),
        (AddonKind::Command, "xfetch-command-"),
        (AddonKind::Layer, "xfetch-layer-"),
    ] {
        assert_eq!(
            kind.wasm_name("demo"),
            format!("{}demo.wasm", prefix),
            "{} wasm name",
            kind.label()
        );
        assert_eq!(
            kind.manifest_name("demo"),
            format!("{}demo.json", prefix),
            "{} manifest name",
            kind.label()
        );
    }
}
