use super::super::*;
use crate::config::Config;

// Get logo data default.
#[test]
fn test_get_logo_data_default() {
    let config = Config::default();
    let (ascii_lines, is_image, _width, _height) = get_logo_data(&config);

    assert!(!is_image);
    assert!(!ascii_lines.is_empty());
}

// Get logo data color.
#[test]
fn test_get_logo_data_color() {
    let config = Config {
        logo_color: Some("Cyan".to_string()),
        ..Config::default()
    };
    let (ascii_lines, _, _, _) = get_logo_data(&config);
    assert!(ascii_lines.iter().all(|l| l.starts_with("\x1b[36m")));
}

// Get logo data row colors cycle.
#[test]
fn test_get_logo_data_row_colors_cycle() {
    let config = Config {
        logo_colors: Some(vec!["Cyan".to_string(), "Red".to_string()]),
        ..Config::default()
    };
    let (ascii_lines, _, _, _) = get_logo_data(&config);
    assert!(ascii_lines.len() >= 3);
    assert!(ascii_lines[0].starts_with("\x1b[36m"), "row 0 cyan");
    assert!(ascii_lines[1].starts_with("\x1b[31m"), "row 1 red");
    assert!(
        ascii_lines[2].starts_with("\x1b[36m"),
        "row 2 cycles back to cyan"
    );
}

// Get logo data empty row colors falls back.
#[test]
fn test_get_logo_data_empty_row_colors_falls_back() {
    let config = Config {
        logo_color: Some("Cyan".to_string()),
        logo_colors: Some(Vec::new()),
        ..Config::default()
    };
    let (ascii_lines, _, _, _) = get_logo_data(&config);
    assert!(ascii_lines.iter().all(|l| l.starts_with("\x1b[36m")));
}

// Get logo data padding.
#[test]
fn test_get_logo_data_padding() {
    let config = Config {
        logo_padding: Some(3),
        ..Config::default()
    };
    let (ascii_lines, _, width, _) = get_logo_data(&config);
    assert!(ascii_lines.iter().all(|l| l.starts_with("   ")));
    assert!(width >= 3);
}
