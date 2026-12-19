use super::*;

// Save preserves comments and writes arrays.
#[test]
fn save_preserves_comments_and_writes_arrays() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-save-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // keep\n  \"layout\": \"section\",\n  \"modules\": [\"os\"]\n}\n",
    )
    .unwrap();

    save(
        &path,
        &[
            ("layout", serde_json::json!("tree")),
            ("show_keys", serde_json::json!(true)),
            ("theme", serde_json::json!("nord")),
        ],
        Some(&[ModuleConfig::Simple("os".to_string())]),
        Some(&["hostname".to_string()]),
    )
    .expect("save");

    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// keep"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["layout"], serde_json::json!("tree"));
    assert_eq!(parsed["show_keys"], serde_json::json!(true));
    assert_eq!(parsed["theme"], serde_json::json!("nord"));
    assert_eq!(parsed["share_hide"], serde_json::json!(["hostname"]));
    assert_eq!(parsed["modules"], serde_json::json!(["os"]));
    let _ = fs::remove_dir_all(&dir);
}

// Save preserves a leading bom.
#[test]
fn save_preserves_a_leading_bom() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-bom-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(&path, "\u{feff}{\n  \"layout\": \"section\"\n}\n").unwrap();
    save(&path, &[("layout", serde_json::json!("tree"))], None, None).expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.starts_with('\u{feff}'));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["layout"], serde_json::json!("tree"));
    let _ = fs::remove_dir_all(&dir);
}

// Save serializes groups with the template marker.
#[test]
fn save_serializes_groups_with_the_template_marker() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-group-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(&path, "{\n}\n").unwrap();
    let modules = vec![ModuleConfig::Group {
        title: "Hardware".to_string(),
        modules: vec![ModuleConfig::Simple("cpu".to_string())],
    }];
    save(&path, &[], Some(&modules), None).expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"type\":\"group\""));
    assert!(text.contains("\"title\":\"Hardware\""));
    let _ = fs::remove_dir_all(&dir);
}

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

// Saving a missing file creates it, including parent directories.
#[test]
fn save_creates_a_missing_config() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-create-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let path = dir.join("nested").join("config.jsonc");
    save(
        &path,
        &[("layout", serde_json::json!("tree"))],
        Some(&[ModuleConfig::Simple("os".to_string())]),
        None,
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["layout"], serde_json::json!("tree"));
    assert_eq!(parsed["modules"], serde_json::json!(["os"]));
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

// Same-length array edits preserve comments inside the array.
#[test]
fn save_preserves_comments_inside_changed_arrays() {
    let dir =
        std::env::temp_dir().join(format!("xfetch-tui-array-comments-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // top\n  \"modules\": [\n    \"os\", // os note\n    \"cpu\" // cpu note\n  ],\n  \"share_hide\": [\n    \"hostname\" // hide note\n  ]\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[],
        Some(&[
            ModuleConfig::Simple("cpu".to_string()),
            ModuleConfig::Simple("os".to_string()),
        ]),
        Some(&["user".to_string()]),
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    for comment in ["// top", "// os note", "// cpu note", "// hide note"] {
        assert!(text.contains(comment), "missing {comment} in {text}");
    }
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["modules"], serde_json::json!(["cpu", "os"]));
    assert_eq!(parsed["share_hide"], serde_json::json!(["user"]));
    let _ = fs::remove_dir_all(&dir);
}

// Appending to an array keeps the existing tokens and comments.
#[test]
fn save_appending_to_an_array_keeps_comments() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-array-append-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  \"share_hide\": [\n    \"hostname\" // hide note\n  ]\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[],
        None,
        Some(&["hostname".to_string(), "user".to_string()]),
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// hide note"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(
        parsed["share_hide"],
        serde_json::json!(["hostname", "user"])
    );
    let _ = fs::remove_dir_all(&dir);
}

// Removing from an array may rewrite its inside, but comments outside survive.
#[test]
fn save_removing_from_an_array_keeps_outside_comments() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-array-remove-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // before array\n  \"modules\": [\"os\", \"cpu\"],\n  // after array\n  \"future\": true\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[],
        Some(&[ModuleConfig::Simple("os".to_string())]),
        None,
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// before array"));
    assert!(text.contains("// after array"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["modules"], serde_json::json!(["os"]));
    assert_eq!(parsed["future"], serde_json::json!(true));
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

// A no-op save leaves the file byte-for-byte unchanged.
#[test]
fn no_op_save_keeps_content_exactly() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-noop-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    let original = "{\n  // note\n  \"layout\": \"section\"\n}\n";
    fs::write(&path, original).unwrap();
    save(&path, &[], None, None).expect("save");
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    let _ = fs::remove_dir_all(&dir);
}

// Nested custom_x updates create the object without dropping root comments.
#[test]
fn save_creates_nested_custom_x_paths() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-custom-x-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // keep\n  \"layout\": \"custom-x\",\n  \"future\": true\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[("custom_x.top", serde_json::json!("X{fill}"))],
        None,
        None,
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// keep"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["custom_x"]["top"], serde_json::json!("X{fill}"));
    assert_eq!(parsed["future"], serde_json::json!(true));
    let _ = fs::remove_dir_all(&dir);
}

// Adding a field under an existing object preserves comments and siblings.
#[test]
fn save_updates_existing_custom_x_without_losing_comments() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-custom-x2-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // root note\n  \"custom_x\": {\n    \"top\": \"x\" // top note\n  },\n  \"future\": true\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[("custom_x.bottom", serde_json::json!("y"))],
        None,
        None,
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// root note"));
    assert!(text.contains("// top note"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["custom_x"]["top"], serde_json::json!("x"));
    assert_eq!(parsed["custom_x"]["bottom"], serde_json::json!("y"));
    assert_eq!(parsed["future"], serde_json::json!(true));
    let _ = fs::remove_dir_all(&dir);
}

// The TUI's raw loader accepts existing JSONC files with comments.
#[test]
fn tui_loads_existing_jsonc() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-load-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // comment\n  \"layout\": \"tree\",\n  \"key_width\": 7\n}\n",
    )
    .unwrap();
    let config = crate::config::load_config_raw(Some(path.display().to_string()));
    assert_eq!(config.layout.as_deref(), Some("tree"));
    assert_eq!(config.key_width, Some(7));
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
