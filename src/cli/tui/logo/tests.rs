use super::*;
use image::{Rgba, RgbaImage};

// Unconfigured logos fall back to the default ASCII art, matching the CLI.
#[test]
fn default_logo_when_nothing_is_configured() {
    match load(&Config::default()) {
        Some(ConfiguredLogo::Ascii { lines, width }) => {
            assert!(!lines.is_empty());
            assert!(width > 0);
        }
        _ => panic!("expected default ascii logo"),
    }
}

// Missing configured files show a placeholder instead of disappearing.
#[test]
fn missing_logo_file_is_reported() {
    let config = Config {
        ascii: Some("/nonexistent/xfetch-logo.txt".to_string()),
        ..Config::default()
    };
    assert!(matches!(load(&config), Some(ConfiguredLogo::Missing(_))));
}

// Configured animation frames are previewed statically without running a plugin.
#[test]
fn frames_path_loads_a_static_preview() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-frames-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("frames.txt");
    fs::write(&path, "first\nsecond\n").unwrap();
    let config = Config {
        logo_animation: Some(crate::config::LogoAnimationConfig {
            plugin: None,
            frames_path: Some(crate::config::FramePaths::Single(
                path.display().to_string(),
            )),
            ..Default::default()
        }),
        ..Config::default()
    };
    match load(&config) {
        Some(ConfiguredLogo::Ascii { lines, .. }) => assert_eq!(lines, vec!["first", "second"]),
        _ => panic!("expected static frame as ascii logo"),
    }
    let _ = fs::remove_dir_all(&dir);
}

// Ascii is only the configured file.
#[test]
fn ascii_is_only_the_configured_file() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-logo-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("logo.txt");
    fs::write(&path, "abc\n").unwrap();
    let config = Config {
        ascii: Some(path.display().to_string()),
        ..Config::default()
    };
    match load(&config) {
        Some(ConfiguredLogo::Ascii { lines, .. }) => assert_eq!(lines, vec!["abc"]),
        _ => panic!("expected ascii logo"),
    }
    let _ = fs::remove_dir_all(&dir);
}

// Half blocks put top and bottom colors in one cell.
#[test]
fn half_blocks_put_top_and_bottom_colors_in_one_cell() {
    let mut image = RgbaImage::new(1, 2);
    image.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
    image.put_pixel(0, 1, Rgba([0, 0, 255, 255]));
    let lines = rgba_to_half_blocks(&image);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("38;2;255;0;0"));
    assert!(lines[0].contains("48;2;0;0;255"));
    assert!(lines[0].contains('▀'));
}

// Transparent pixels composite over black.
#[test]
fn transparent_pixels_composite_over_black() {
    let image = RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 0]));
    assert_eq!(composite(image.get_pixel(0, 0)), [0, 0, 0]);
}

// Configured image paths are treated as images before decoding.
#[test]
fn image_path_is_selected_as_image() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-img-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("example.png");
    fs::write(&path, b"not-a-real-png").unwrap();
    let config = Config {
        logo_path: Some(path.display().to_string()),
        ..Config::default()
    };
    assert!(matches!(load(&config), Some(ConfiguredLogo::Image(_))));
    fs::remove_file(&path).unwrap();
    assert!(matches!(load(&config), Some(ConfiguredLogo::Missing(_))));
    let _ = fs::remove_dir_all(&dir);
}
