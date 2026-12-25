use super::*;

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
