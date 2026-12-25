use super::super::render::{DaemonState, build_frame_buffer, scale_index, truncate_line};
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crate::ui::print::{FrameGeometry, compute_frame_geometry};

// Truncate line preserves ansi and appends ellipsis.
#[test]
fn test_truncate_line_preserves_ansi_and_appends_ellipsis() {
    let line = "\u{1b}[32mabcdef\u{1b}[0m";
    assert_eq!(truncate_line(line, 10), line);
    assert_eq!(truncate_line(line, 3), "\u{1b}[32mabc...");
}

// Scale index handles scale and empty sources.
#[test]
fn test_scale_index_handles_scale_and_empty_sources() {
    let state = DaemonState {
        geometry: compute_frame_geometry(&[], 0, &[], &Config::default()),
        block_height: 10,
        term_height: 30,
        scale: 2.0,
    };
    assert_eq!(scale_index(0, 0, &state), usize::MAX);
    assert_eq!(scale_index(0, 10, &state), 0);
    assert_eq!(scale_index(5, 10, &state), 9);
    let unscaled = DaemonState {
        geometry: compute_frame_geometry(&[], 0, &[], &Config::default()),
        block_height: 10,
        term_height: 30,
        scale: 1.0,
    };
    assert_eq!(scale_index(7, 10, &unscaled), 7);
}

// Build frame buffer pins rows and restores cursor.
#[test]
fn test_build_frame_buffer_pins_rows_and_restores_cursor() {
    let frame = AnimationFrame::new(50, vec!["LOGO".to_string()]);
    let config = Config::default();
    let state = DaemonState {
        geometry: FrameGeometry {
            max_logo_width: 4,
            max_lines: 1,
            available_content_width: 20,
            scroll_margin: 8,
        },
        block_height: 2,
        term_height: 24,
        scale: 1.0,
    };
    let content = vec!["info".to_string()];
    let buffer = build_frame_buffer(&frame, &state, &content, &config, true);
    assert!(buffer.starts_with("\x1b[?25l\x1b7"), "hide + save cursor");
    assert!(
        buffer.contains("\x1b[3;24r"),
        "scroll region starts below the block"
    );
    assert!(buffer.contains("\x1b[1;1H"), "first pinned row");
    assert!(buffer.contains("\x1b[2;1H"), "second pinned row");
    assert!(buffer.contains("LOGO") && buffer.contains("info"));
    assert!(buffer.ends_with("\x1b8"), "cursor restored last");
}
