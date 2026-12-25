use super::super::{ConfiguredLogo, load};
use crate::config::Config;
use std::fs;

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
