use super::*;
use crate::config::Config;

// Svg is unsupported but not read as ascii.
#[test]
fn svg_is_unsupported_but_not_read_as_ascii() {
    assert!(is_image_file("logo.png"));
    assert!(!is_image_file("logo.svg"));
    assert!(is_svg_file("logo.SVG"));

    let config = Config {
        logo_path: Some("/tmp/logo.svg".to_string()),
        ..Config::default()
    };
    assert!(is_image_logo(&config));
}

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

// Build logo frames static fallback.
#[test]
fn test_build_logo_frames_static_fallback() {
    let config = Config::default();
    let lines = vec!["█".to_string(), "█".to_string()];
    let (frames, force_plain) = build_logo_frames(&config, &lines, false);
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].lines, lines);
    assert!(!force_plain);
}

// Build logo frames image forces plain.
#[test]
fn test_build_logo_frames_image_forces_plain() {
    let config = Config::default();
    let (frames, force_plain) = build_logo_frames(&config, &[], true);
    assert_eq!(frames.len(), 1);
    assert!(force_plain);
}

// Printed width matches viuer downscale only behaviour.
#[test]
fn printed_width_matches_viuer_downscale_only_behaviour() {
    assert_eq!(printed_image_width(10, 20, None), 10);
    assert_eq!(printed_image_width(120, 20, None), 20);
    assert_eq!(printed_image_width(10, 20, Some(5)), 20);
    assert_eq!(printed_image_width(120, 20, Some(5)), 20);
}

// Right layout uses the printed width for the offset.
#[test]
fn right_layout_uses_the_printed_width_for_the_offset() {
    let term_width = 80usize;
    let printed = printed_image_width(10, 20, None) as usize;
    let image_x = term_width.saturating_sub(printed);
    assert_eq!(image_x + printed, term_width);
    assert_eq!(image_x, 70);
}
