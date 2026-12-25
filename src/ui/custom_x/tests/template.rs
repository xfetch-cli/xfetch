use super::super::*;

// Render template fill reaches width.
#[test]
fn test_render_template_fill_reaches_width() {
    let s = render_template("╭─ {title}{fill}╮", "Hardware", "─", 30);
    assert_eq!(visual_len(&s), 30);
    assert!(s.starts_with("╭─ Hardware"));
    assert!(s.ends_with("╮"));
}

// Render template short without fill extends.
#[test]
fn test_render_template_short_without_fill_extends() {
    let s = render_template("── {title} ──", "Hardware", "─", 25);
    assert_eq!(visual_len(&s), 25);
}
