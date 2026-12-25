use super::super::*;
use crate::config::Config;

// Apply logo style colors frames.
#[test]
fn test_apply_logo_style_colors_frames() {
    use xfetch_plugin_api::AnimationFrame;
    let config = Config {
        logo_color: Some("196".to_string()),
        ..Config::default()
    };
    let mut frames = vec![AnimationFrame {
        delay_ms: 10,
        lines: vec!["  hello".to_string(), "\x1b[31mstyled\x1b[0m".to_string()],
    }];
    apply_logo_style(&mut frames, &config);
    assert!(frames[0].lines[0].starts_with("\x1b[38;5;196m"));
    assert!(frames[0].lines[0].ends_with("\x1b[0m"));
    assert_eq!(frames[0].lines[1], "\x1b[31mstyled\x1b[0m");
}

// Apply logo style row colors frames.
#[test]
fn test_apply_logo_style_row_colors_frames() {
    use xfetch_plugin_api::AnimationFrame;
    let config = Config {
        logo_colors: Some(vec!["Cyan".to_string(), "Magenta".to_string()]),
        ..Config::default()
    };
    let mut frames = vec![AnimationFrame {
        delay_ms: 10,
        lines: vec!["a".to_string(), "b".to_string(), "c".to_string()],
    }];
    apply_logo_style(&mut frames, &config);
    assert!(frames[0].lines[0].starts_with("\x1b[36m"));
    assert!(frames[0].lines[1].starts_with("\x1b[35m"));
    assert!(frames[0].lines[2].starts_with("\x1b[36m"), "cycles");
}
