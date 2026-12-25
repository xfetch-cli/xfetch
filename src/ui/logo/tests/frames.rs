use super::super::*;
use crate::config::Config;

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
