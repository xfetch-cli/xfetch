use super::console::event_name;
use super::live::{ReloadWatch, live_config, live_modules};
use super::render::{DaemonState, build_frame_buffer, scale_index, truncate_line};
use crate::config::{Config, ModuleConfig};
use crate::info::platform::windows::live::LIVE_MODULES;
use crate::plugins::AnimationFrame;
use crate::ui::print::{FrameGeometry, compute_frame_geometry};
use std::time::Duration;

// Event name is namespaced and null terminated.
#[test]
fn test_event_name_is_namespaced_and_null_terminated() {
    let name = event_name(4321);
    let text = String::from_utf16_lossy(&name[..name.len() - 1]);
    assert_eq!(text, "Local\\xfetch-daemon-4321");
    assert_eq!(*name.last().unwrap(), 0);
}

// Live modules default to windows policy.
#[test]
fn test_live_modules_default_to_windows_policy() {
    let config = Config::default();
    let modules = live_modules(&config);
    let expected: Vec<String> = LIVE_MODULES.iter().map(|m| m.to_string()).collect();
    assert_eq!(modules, expected);
}

// Live modules override.
#[test]
fn test_live_modules_override() {
    let config = Config {
        daemon_live_modules: Some(vec!["battery".to_string()]),
        ..Config::default()
    };
    assert_eq!(live_modules(&config), vec!["battery"]);
}

// Live config uses simple modules.
#[test]
fn test_live_config_uses_simple_modules() {
    let config = Config::default();
    let live = live_config(&config, &["cpu".to_string(), "battery".to_string()]);
    assert_eq!(live.modules.len(), 2);
    for (idx, expected) in ["cpu", "battery"].iter().enumerate() {
        match &live.modules[idx] {
            ModuleConfig::Simple(key) => assert_eq!(key, expected),
            _ => panic!("expected a Simple module"),
        }
    }
}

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

// Reload watch detects change.
#[test]
fn test_reload_watch_detects_change() {
    let dir = std::env::temp_dir().join(format!("xfetch_win_reload_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    std::fs::write(&path, "{\"show_colors\": true}").unwrap();

    let config = Config::default();
    let mut watch = ReloadWatch::default();
    let p = path.to_str().unwrap();
    watch.snapshot(&config, Some(p));
    assert!(
        !watch.changed(&config, Some(p)),
        "unchanged file must not reload"
    );

    std::thread::sleep(Duration::from_millis(30));
    std::fs::write(&path, "{\"show_colors\": false}").unwrap();
    assert!(watch.changed(&config, Some(p)), "edited file must reload");

    let _ = std::fs::remove_dir_all(&dir);
}
