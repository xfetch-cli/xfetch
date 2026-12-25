use super::support::parse_jsonc_str;
use crate::config::{Config, LayerHook};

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
