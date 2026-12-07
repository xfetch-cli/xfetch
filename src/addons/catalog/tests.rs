use super::*;

const SAMPLE: &str = r#"
{
  "schema_version": 1,
  "catalog_version": "1.0.2",
  "entries": [
    {
      "name": "wasm-crypto",
      "description": "Crypto prices over HTTP",
      "version": "0.2.0",
      "kind": "info_provider",
      "runtime": "wasm",
      "path": "plugins/wasm-crypto",
      "install": "wasm-crypto"
    },
    {
      "name": "weather",
      "description": "Current weather",
      "version": "0.2.0",
      "kind": "info_provider",
      "runtime": "native",
      "path": "plugins/weather",
      "repo": "https://github.com/xfetch-cli/plugins.git",
      "ref": "v0.2.0",
      "sdk_version": "0.3.0",
      "min_xfetch_version": "1.0.3"
    }
  ]
}
"#;

// Parses catalog and filters entries.
#[test]
fn parses_catalog_and_filters_entries() {
    let catalog = parse(SAMPLE).expect("catalog");
    assert_eq!(catalog.entries.len(), 2);
    assert!(catalog.entries[0].matches("crypto"));
    assert!(catalog.entries[0].matches("WASM"));
    assert!(!catalog.entries[0].matches("weather"));
    assert_eq!(catalog.entries[1].install_name(), "weather");
    assert_eq!(
        catalog.entries[1].repo.as_deref(),
        Some("https://github.com/xfetch-cli/plugins.git")
    );
    assert_eq!(catalog.entries[1].reference.as_deref(), Some("v0.2.0"));
    assert_eq!(catalog.entries[1].sdk_version.as_deref(), Some("0.3.0"));
    assert_eq!(
        catalog.entries[1].min_xfetch_version.as_deref(),
        Some("1.0.3")
    );
}

// Routed layer catalogs inherit repo and category from the route.
#[test]
fn routes_fill_layer_repo_and_category() {
    let central = parse(
        r#"{
            "schema_version": 1,
            "catalog_version": "0.1.0",
            "default_category": "dev",
            "routes": [
                {
                    "category": "dev",
                    "priority": 0,
                    "repo": "https://github.com/xfetch-layers/dev.git",
                    "index": "https://raw.githubusercontent.com/xfetch-layers/dev/main/index.json"
                }
            ],
            "entries": []
        }"#,
    )
    .expect("central catalog");
    assert_eq!(central.default_category.as_deref(), Some("dev"));
    assert_eq!(central.routes[0].category, "dev");

    let route_index = parse(
        r#"{
            "schema_version": 1,
            "entries": [
                {
                    "name": "git-context",
                    "description": "Git context",
                    "version": "0.1.0",
                    "kind": "layer",
                    "runtime": "native",
                    "path": "layers/git-context",
                    "install": "git-context"
                }
            ]
        }"#,
    )
    .expect("route index");
    let mut entry = route_index.entries.into_iter().next().expect("entry");
    apply_route(&central.routes[0], &mut entry);
    assert_eq!(
        entry.repo.as_deref(),
        Some("https://github.com/xfetch-layers/dev.git")
    );
    assert_eq!(entry.category.as_deref(), Some("dev"));
    assert!(entry.matches("dev"));
}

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
