use super::theme_key::set_theme_key;

// Set theme replaces existing key.
#[test]
fn test_set_theme_replaces_existing_key() {
    let cfg = "{\n    \"ascii\": \"fox.txt\",\n    \"theme\": \"nord\", // current theme\n    \"show_colors\": true\n}\n";
    let out = set_theme_key(cfg, "dracula").unwrap();
    assert!(out.contains("\"theme\": \"dracula\""));
    assert!(out.contains("// current theme"), "comment must survive");
    assert!(out.contains("\"ascii\": \"fox.txt\""));
    assert!(out.contains("\"show_colors\": true"));
}

// Set theme inserts when missing.
#[test]
fn test_set_theme_inserts_when_missing() {
    let cfg = "{\n    // my config\n    \"ascii\": \"fox.txt\",\n    \"show_colors\": true\n}\n";
    let out = set_theme_key(cfg, "nord").unwrap();
    assert!(out.contains("\"theme\": \"nord\""));
    assert!(out.contains("// my config"), "comment must survive");
    assert!(out.contains("\"ascii\": \"fox.txt\""));
    // The inserted key is the first one (right after the root brace).
    assert!(out.starts_with("{\n    \"theme\": \"nord\","));
}

// Set theme handles single quotes.
#[test]
fn test_set_theme_handles_single_quotes() {
    let cfg = "{\n  'theme': 'nord',\n  'ascii': 'fox.txt'\n}\n";
    let out = set_theme_key(cfg, "dracula").unwrap();
    // The key keeps its original quoting; only the value is replaced.
    assert!(out.contains("'theme': \"dracula\""));
    assert!(out.contains("'ascii': 'fox.txt'"));
}

// Set theme missing root object.
#[test]
fn test_set_theme_missing_root_object() {
    assert_eq!(set_theme_key("not json at all", "dracula"), None);
}
