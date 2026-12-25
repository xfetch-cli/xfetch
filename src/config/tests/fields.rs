use super::support::parse_jsonc_str;
use crate::config::Config;

// Share hide parses from jsonc.
#[test]
fn test_share_hide_parses_from_jsonc() {
    let jsonc = r#"{ "share_hide": ["disk", "battery"] }"#;
    let parsed = parse_jsonc_str(jsonc).expect("parse jsonc");
    let config: Config = serde_json::from_value(parsed).expect("deserialize config");
    assert_eq!(
        config.share_hide,
        vec!["disk".to_string(), "battery".to_string()]
    );
}

// Share hide defaults to empty.
#[test]
fn test_share_hide_defaults_to_empty() {
    assert!(Config::default().share_hide.is_empty());
}

// Logo kitty transfer parses from jsonc.
#[test]
fn test_logo_kitty_transfer_parses_from_jsonc() {
    let jsonc = r#"{ "logo_kitty_transfer": "file" }"#;
    let parsed = parse_jsonc_str(jsonc).expect("parse jsonc");
    let config: Config = serde_json::from_value(parsed).expect("deserialize config");
    assert_eq!(config.logo_kitty_transfer.as_deref(), Some("file"));
}

// Logo kitty transfer defaults to none.
#[test]
fn test_logo_kitty_transfer_defaults_to_none() {
    assert!(Config::default().logo_kitty_transfer.is_none());
}
