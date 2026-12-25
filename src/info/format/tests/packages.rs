use super::super::*;
use std::collections::HashMap;

// Format packages fields.
#[test]
fn test_format_packages_fields() {
    let breakdown = vec![
        ("pacman".to_string(), "1234".to_string()),
        ("aur".to_string(), "25".to_string()),
    ];
    let mut formats = HashMap::new();
    formats.insert(
        "packages".to_string(),
        "pacman: {pacman} · AUR: {aur}".to_string(),
    );
    assert_eq!(
        format_packages("1234 + 25", &breakdown, &formats),
        "pacman: 1234 · AUR: 25"
    );
    let formats = HashMap::new();
    assert_eq!(
        format_packages("1234 + 25", &breakdown, &formats),
        "1234 + 25"
    );
    assert_eq!(
        format_packages("1234 + 25", &breakdown, &formats),
        format_packages("1234 + 25", &breakdown, &formats)
    );
}
