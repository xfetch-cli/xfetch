use super::*;
use image::{Rgba, RgbaImage};

// No logo when nothing is configured.
#[test]
fn no_logo_when_nothing_is_configured() {
    assert!(load(&Config::default()).is_none());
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
