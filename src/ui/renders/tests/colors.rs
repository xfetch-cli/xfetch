use super::super::colors::is_known_color;
use super::super::*;
use crate::config::Config;

// Color sgr accepts names indexes and hex.
#[test]
fn test_color_sgr_accepts_names_indexes_and_hex() {
    assert_eq!(color_sgr("Cyan"), "36");
    assert_eq!(color_sgr("cyan"), "36");
    assert_eq!(color_sgr("darkred"), "31");
    assert_eq!(color_sgr("196"), "38;5;196");
    assert_eq!(color_sgr("0"), "38;5;0");
    assert_eq!(color_sgr("#FF8800"), "38;2;255;136;0");
    assert_eq!(color_sgr("  #ff8800  "), "38;2;255;136;0");
}

// Color sgr falls back for invalid values.
#[test]
fn test_color_sgr_falls_back_for_invalid_values() {
    assert_eq!(color_sgr("#F00"), "37");
    assert_eq!(color_sgr("#GG0000"), "37");
    assert_eq!(color_sgr("256"), "37");
    assert_eq!(color_sgr("nonsense"), "37");
}

// Module colors use the full color parser.
#[test]
fn test_module_colors_use_the_full_color_parser() {
    let mut config = Config::default();
    config
        .colors
        .insert("os".to_string(), "#FF8800".to_string());
    config.colors.insert("cpu".to_string(), "196".to_string());
    config
        .colors
        .insert("memory".to_string(), "Cyan".to_string());

    assert_eq!(get_color_code("os", &config), "38;2;255;136;0");
    assert_eq!(get_color_code("cpu", &config), "38;5;196");
    assert_eq!(get_color_code("memory", &config), "36");
    assert_eq!(get_color_code("unknown", &config), "37");
}

// Known color detection matches the parser.
#[test]
fn test_known_color_detection_matches_the_parser() {
    assert!(is_known_color("Cyan"));
    assert!(is_known_color("DARKGRAY"));
    assert!(is_known_color("196"));
    assert!(is_known_color("#FF8800"));
    assert!(!is_known_color("nonsense"));
    assert!(!is_known_color("#F00"));
    assert!(!is_known_color("256"));
}
