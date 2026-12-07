use super::*;
fn parse_jsonc_str(content: &str) -> Option<Value> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut stripped = StripComments::new(content.as_bytes());
    let mut clean = String::new();
    stripped.read_to_string(&mut clean).ok()?;
    serde_json::from_str(&clean).ok()
}

/// Guards the embedded config template and the default icon set against
/// broken Unicode: a replacement character (U+FFFD), a stray control
/// character or an emoji. Configs use Nerd Font glyphs (private use area)
/// and plain text; emoji must never be baked into generated configs.
// Generated config glyphs are valid.
#[test]
fn test_generated_config_glyphs_are_valid() {
    fn is_emoji(ch: char) -> bool {
        matches!(
            ch as u32,
            0x1F000..=0x1FAFF
                | 0xFE0F
                | 0x20E3
                | 0x231A..=0x231B
                | 0x23E9..=0x23EC
                | 0x23F0
                | 0x23F3
                | 0x25FD..=0x25FE
                | 0x2614..=0x2615
                | 0x2648..=0x2653
                | 0x267F
                | 0x2693
                | 0x26A1
                | 0x26AA..=0x26AB
                | 0x26BD..=0x26BE
                | 0x26C4..=0x26C5
                | 0x26CE
                | 0x26D4
                | 0x26EA
                | 0x26F2..=0x26F3
                | 0x26F5
                | 0x26FA
                | 0x26FD
                | 0x2705
                | 0x270A..=0x270B
                | 0x2728
                | 0x274C
                | 0x274E
                | 0x2753..=0x2755
                | 0x2757
                | 0x2795..=0x2797
                | 0x27B0
                | 0x27BF
                | 0x2B1B..=0x2B1C
                | 0x2B50
                | 0x2B55
        )
    }

    fn assert_clean(label: &str, text: &str) {
        for (index, ch) in text.chars().enumerate() {
            assert_ne!(
                ch, '\u{FFFD}',
                "{} contains the replacement character at offset {}",
                label, index
            );
            assert!(
                !ch.is_control() || matches!(ch, '\n' | '\r' | '\t'),
                "{} contains control character U+{:04X} at offset {}",
                label,
                ch as u32,
                index
            );
            assert!(
                !is_emoji(ch),
                "{} contains emoji U+{:04X} at offset {}",
                label,
                ch as u32,
                index
            );
        }
    }

    assert_clean("GEN_CONFIG_TEMPLATE", GEN_CONFIG_TEMPLATE);
    for (module, icon) in Config::default().icons {
        assert_clean(&format!("default icon '{}'", module), &icon);
    }
}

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

// Layers parse hooks, args and timeouts from jsonc.
#[test]
fn test_layers_parse_from_jsonc() {
    let jsonc = r#"{
        "layers": [
            {
                "layer": "demo",
                "hooks": ["pre_fetch", "post_render"],
                "args": { "mode": "compact" },
                "timeout_secs": 12
            }
        ]
    }"#;
    let parsed = parse_jsonc_str(jsonc).expect("parse jsonc");
    let config: Config = serde_json::from_value(parsed).expect("deserialize config");
    assert_eq!(config.layers.len(), 1);
    assert_eq!(config.layers[0].layer, "demo");
    assert!(config.layers[0].has_hook(LayerHook::PreFetch));
    assert!(config.layers[0].has_hook(LayerHook::PostRender));
    assert_eq!(config.layers[0].timeout_secs, Some(12));
    assert_eq!(config.layers[0].args.as_ref().unwrap()["mode"], "compact");
}

// Timeout secs defaults to none.
#[test]
fn test_timeout_secs_defaults_to_none() {
    let jsonc = r#"{ "info_plugins": [ { "plugin": "weather" } ] }"#;
    let parsed = parse_jsonc_str(jsonc).expect("parse jsonc");
    let config: Config = serde_json::from_value(parsed).expect("deserialize config");
    assert_eq!(config.info_plugins[0].timeout_secs, None);
}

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

// Config overrides apply after theme.
#[test]
fn test_config_overrides_apply_after_theme() {
    let mut config = Config::default();
    let overrides = ConfigOverrides {
        theme: None,
        layout: Some("right".to_string()),
        modules: Some(vec![ModuleConfig::Simple("os".to_string())]),
        no_color: true,
        offline: true,
        no_cache: true,
    };
    overrides.apply(&mut config);
    assert_eq!(config.layout.as_deref(), Some("right"));
    assert_eq!(config.modules.len(), 1);
    assert!(config.no_color);
    assert_eq!(config.disable_ip_fetching, Some(true));
    assert_eq!(config.disable_cache, Some(true));
}

// Config overrides apply theme before merge.
#[test]
fn test_config_overrides_apply_theme_before_merge() {
    let mut value = serde_json::json!({"theme": "old"});
    let overrides = ConfigOverrides {
        theme: Some("new".to_string()),
        ..ConfigOverrides::default()
    };
    overrides.apply_before_theme(&mut value);
    assert_eq!(value["theme"], "new");
}

// Strict jsonc reports line and column.
#[test]
fn test_strict_jsonc_reports_line_and_column() {
    let error = parse_jsonc_str_strict("{ \"layout\": ").expect_err("must fail");
    assert!(error.contains("line"), "{error}");
    assert!(error.contains("column"), "{error}");
}
// Parse jsonc strips utf8 bom.
#[test]
fn test_parse_jsonc_strips_utf8_bom() {
    // PowerShell 5.1 `Set-Content -Encoding UTF8` writes the BOM.
    let jsonc = "\u{feff}{ \"layout\": \"section\" }";
    let parsed = parse_jsonc_str(jsonc).expect("BOM-prefixed jsonc should parse");
    assert_eq!(parsed["layout"], "section");
}
