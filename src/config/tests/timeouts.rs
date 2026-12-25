use super::support::parse_jsonc_str;
use crate::config::Config;

// Timeout secs parses from jsonc.
#[test]
fn test_timeout_secs_parses_from_jsonc() {
    let jsonc = r#"{
        // plugins declare their own budget via with_timeout; the core
        // safety net is opt-in per plugin:
        "info_plugins": [
            { "plugin": "weather", "timeout_secs": 30 }
        ],
        "config_providers": [
            { "extension": "layout-override", "timeout_secs": 5 }
        ],
        "logo_animation": {
            "plugin": "animate-logo",
            "timeout_secs": 10
        }
    }"#;
    let parsed = parse_jsonc_str(jsonc).expect("parse jsonc");
    let config: Config = serde_json::from_value(parsed).expect("deserialize config");
    assert_eq!(config.info_plugins[0].timeout_secs, Some(30));
    assert_eq!(config.config_providers[0].timeout_secs, Some(5));
    let anim = config.logo_animation.as_ref().expect("logo animation");
    assert_eq!(anim.timeout_secs, Some(10));
}

// Timeout secs defaults to none.
#[test]
fn test_timeout_secs_defaults_to_none() {
    let jsonc = r#"{ "info_plugins": [ { "plugin": "weather" } ] }"#;
    let parsed = parse_jsonc_str(jsonc).expect("parse jsonc");
    let config: Config = serde_json::from_value(parsed).expect("deserialize config");
    assert_eq!(config.info_plugins[0].timeout_secs, None);
}
