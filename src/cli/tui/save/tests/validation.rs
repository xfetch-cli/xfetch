use super::*;

// Save refuses invalid existing config.
#[test]
fn save_refuses_invalid_existing_config() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-bad-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(&path, "{ not json").unwrap();
    let err = save(&path, &[], Some(&[]), Some(&[])).expect_err("invalid config must be rejected");
    assert!(err.contains("invalid JSON") || err.contains("expected"));
    let _ = fs::remove_dir_all(&dir);
}

// Unknown top-level fields and comments survive precise updates.
#[test]
fn save_preserves_unknown_fields() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-unknown-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // root note\n  \"future_option\": { \"x\": 1 },\n  \"layout\": \"section\"\n}\n",
    )
    .unwrap();
    save(&path, &[("layout", serde_json::json!("tree"))], None, None).expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// root note"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["future_option"], serde_json::json!({"x": 1}));
    assert_eq!(parsed["layout"], serde_json::json!("tree"));
    let _ = fs::remove_dir_all(&dir);
}

// Unchanged saves do not add unrelated default fields.
#[test]
fn save_is_diff_precise() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-diff-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(&path, "{\n  \"layout\": \"section\",\n  \"future\": 1\n}\n").unwrap();
    save(&path, &[("key_width", serde_json::json!(10))], None, None).expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(!text.contains("show_keys"));
    assert!(!text.contains("show_colors"));
    assert!(!text.contains("\"modules\""));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["layout"], serde_json::json!("section"));
    assert_eq!(parsed["key_width"], serde_json::json!(10));
    assert_eq!(parsed["future"], serde_json::json!(1));
    let _ = fs::remove_dir_all(&dir);
}

// A null theme removes the key while keeping surrounding comments.
#[test]
fn save_can_clear_theme_with_null() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-theme-null-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // theme note\n  \"theme\": \"nord\",\n  \"layout\": \"section\"\n}\n",
    )
    .unwrap();
    save(&path, &[("theme", serde_json::Value::Null)], None, None).expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// theme note"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert!(parsed["theme"].is_null());
    let config: Config = serde_json::from_value(parsed).unwrap();
    assert!(config.theme.is_none());
    let _ = fs::remove_dir_all(&dir);
}
