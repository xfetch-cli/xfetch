use super::super::*;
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
