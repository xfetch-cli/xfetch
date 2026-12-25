use crate::addons::model::AddonKind;

use super::super::query::entry_matches_kind;
use super::super::render::install_command;
use super::super::source::parse;

// Layers only see catalog entries explicitly marked as layers.
#[test]
fn layer_catalog_filters_by_kind() {
    let catalog = parse(
        r#"{
            "schema_version": 1,
            "entries": [
                { "name": "github", "kind": "command" },
                { "name": "demo", "kind": "layer" },
                { "name": "unknown" }
            ]
        }"#,
    )
    .expect("catalog");
    let layers: Vec<_> = catalog
        .entries
        .iter()
        .filter(|entry| entry_matches_kind(AddonKind::Layer, entry))
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(layers, vec!["demo"]);

    let commands: Vec<_> = catalog
        .entries
        .iter()
        .filter(|entry| entry_matches_kind(AddonKind::Command, entry))
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(commands, vec!["github", "unknown"]);
}

// Install commands match the command family.
#[test]
fn install_commands_match_the_command_family() {
    assert_eq!(
        install_command(AddonKind::Plugin, "weather"),
        "xfetch plugin install weather"
    );
    assert_eq!(
        install_command(AddonKind::Effect, "matrix"),
        "xfetch effects install matrix"
    );
    assert_eq!(
        install_command(AddonKind::Extension, "night"),
        "xfetch extension install night"
    );
    assert_eq!(
        install_command(AddonKind::Layer, "demo"),
        "xfetch layer install demo"
    );
}
