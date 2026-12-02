use super::*;

fn fixture_index() -> LogoIndex {
    serde_json::from_str(
        r#"{
            "defaults": { "linux": "defaults/linux/default.txt" },
            "logos": [
                { "id": "ubuntu", "aliases": ["ubuntu linux", "noble"], "file": "defaults/linux/ubuntu.txt" },
                { "id": "linux-mint", "aliases": ["linux mint", "linuxmint"], "file": "defaults/linux/linux-mint.txt" },
                { "id": "debian", "file": "defaults/linux/debian.txt" }
            ]
        }"#,
    )
    .unwrap()
}

// Resolve entry by id.
#[test]
fn test_resolve_entry_by_id() {
    let index = fixture_index();
    assert_eq!(
        resolve_entry(&index, "ubuntu", &[]).map(|e| e.file.as_str()),
        Some("defaults/linux/ubuntu.txt")
    );
    assert_eq!(
        resolve_entry(&index, "linuxmint", &[]).map(|e| e.id.as_str()),
        Some("linux-mint")
    );
}

// Resolve entry by id like.
#[test]
fn test_resolve_entry_by_id_like() {
    let index = fixture_index();
    assert_eq!(
        resolve_entry(&index, "linux", &["debian".to_string()]).map(|e| e.id.as_str()),
        Some("debian")
    );
    assert_eq!(resolve_entry(&index, "void", &[]), None);
}

// Resolve entry case insensitive.
#[test]
fn test_resolve_entry_case_insensitive() {
    let index = fixture_index();
    assert_eq!(
        resolve_entry(&index, "UBUNTU", &[]).map(|e| e.id.as_str()),
        Some("ubuntu")
    );
}

// Validate art.
#[test]
fn test_validate_art() {
    assert!(validate_art("███\n█ █\n"));
    assert!(validate_art("  tab\there\n"));
    assert!(!validate_art("a\0b"));
    assert!(!validate_art(&"x".repeat(MAX_ART_SIZE + 1)));
    assert!(!validate_art(&format!(
        "{}\n",
        "y".repeat(MAX_LINE_WIDTH + 1)
    )));
}

// Validate art rejects escape sequences.
#[test]
fn test_validate_art_rejects_escape_sequences() {
    assert!(!validate_art("\x1b[31mred\x1b[0m"));
    assert!(!validate_art("a\x07b"));
    assert!(!validate_art("\x1b]52;c;aGVsbG8=\x07"));
    assert!(!validate_art("\x0e shift-out\x0f"));
    assert!(!validate_art("del\x7f"));
}
