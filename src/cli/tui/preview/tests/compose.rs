use super::*;

// Compose without logo keeps content.
#[test]
fn compose_without_logo_keeps_content() {
    let content = vec!["one".to_string(), "two".to_string()];
    assert_eq!(
        compose(&content, 0, &[], 2, Arrangement::ContentOnly, 10, 4),
        vec!["one       ", "two       "]
    );
}

// Compose side by side when there is room.
#[test]
fn compose_side_by_side_when_there_is_room() {
    let content = vec!["content".to_string()];
    let logo = vec!["logo".to_string()];
    let lines = compose(&content, 4, &logo, 2, Arrangement::LogoLeft, 40, 3);
    assert!(lines[0].starts_with("logo  content"));
}

// Layout controls logo placement.
#[test]
fn layout_controls_logo_placement() {
    for (layout, expected) in [
        ("minimal", Arrangement::ContentOnly),
        ("right", Arrangement::LogoRight),
        ("horizontal", Arrangement::StackedFirst),
        ("bottom", Arrangement::StackedLast),
    ] {
        let config = Config {
            layout: Some(layout.to_string()),
            ..Config::default()
        };
        assert_eq!(
            PreviewStyle::from_config(&config).arrangement(4, 2, 80, true),
            expected
        );
    }
}

// Compose stacks when narrow.
#[test]
fn compose_stacks_when_narrow() {
    let content = vec!["content".to_string()];
    let logo = vec!["logo".to_string()];
    let lines = compose(&content, 12, &logo, 2, Arrangement::StackedFirst, 20, 4);
    assert_eq!(lines[0].trim(), "logo");
    assert_eq!(lines[2].trim(), "content");
}
