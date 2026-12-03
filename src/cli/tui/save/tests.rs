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
        "tree",
        Some("nord"),
        true,
        false,
        Some(&[ModuleConfig::Simple("os".to_string())]),
        Some(&["hostname".to_string()]),
        &[],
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
    save(&path, "tree", None, true, false, None, None, &[]).expect("save");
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
    save(
        &path,
        "section",
        None,
        false,
        false,
        Some(&modules),
        None,
        &[],
    )
    .expect("save");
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
    let err = save(
        &path,
        "section",
        None,
        false,
        false,
        Some(&[]),
        Some(&[]),
        &[],
    )
    .expect_err("invalid config must be rejected");
    assert!(err.contains("invalid JSON") || err.contains("expected"));
    let _ = fs::remove_dir_all(&dir);
}
