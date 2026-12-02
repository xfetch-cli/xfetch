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
}
