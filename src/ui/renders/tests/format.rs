use super::super::*;
use crate::config::Config;
use console::strip_ansi_codes;

// Format line with keys.
#[test]
fn test_format_line_with_keys() {
    let config = Config {
        show_keys: true,
        key_width: Some(10),
        ..Config::default()
    };
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(line.contains("cpu"));
    assert!(line.contains("Apple M4"));
    let stripped = strip_ansi_codes(&line);
    assert!(stripped.contains("cpu       : "));
    assert!(stripped.contains("\u{f2db}"));
}

// Format line no keys by default.
#[test]
fn test_format_line_no_keys_by_default() {
    let config = Config::default();
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(!line.contains("cpu"));
}

// Format line label renames key.
#[test]
fn test_format_line_label_renames_key() {
    let config = Config {
        show_keys: true,
        labels: [("cpu".to_string(), "procesador".to_string())]
            .into_iter()
            .collect(),
        ..Config::default()
    };
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(line.contains("procesador:"));
    assert!(!line.contains("cpu:"));
}

// Format line empty label hides key.
#[test]
fn test_format_line_empty_label_hides_key() {
    let config = Config {
        show_keys: true,
        labels: [("cpu".to_string(), String::new())].into_iter().collect(),
        ..Config::default()
    };
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(line.contains("Apple M4"));
    assert!(!line.contains("cpu"));
}

// Format line label shows without show keys.
#[test]
fn test_format_line_label_shows_without_show_keys() {
    let config = Config {
        labels: [("cpu".to_string(), "cpu2".to_string())]
            .into_iter()
            .collect(),
        ..Config::default()
    };
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(line.contains("cpu2:"));
}
