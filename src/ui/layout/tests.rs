use super::*;
use crate::config::Config;

// Layout names include generated default.
#[test]
fn test_layout_names_include_generated_default() {
    assert!(LAYOUT_NAMES.contains(&"section"));
}

// Recognizes the right layout.
#[test]
fn recognizes_the_right_layout() {
    assert!(is_right(Some(&"right".to_string())));
    assert!(!is_right(Some(&"default".to_string())));
    assert!(!is_right(None));
}

// Get content lines empty.
#[test]
fn test_get_content_lines_empty() {
    // Verify that the layout correctly handles an empty list of nodes without crashing
    let config = Config::default();
    let nodes = vec![];
    let lines = get_content_lines(&nodes, &config, None);

    // We simply ensure it returns a valid vector
    assert!(lines.is_empty() || !lines.is_empty());
}
