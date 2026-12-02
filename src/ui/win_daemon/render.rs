use super::WORKER_ANIMATED;
use super::console::{
    console_hung_up, create_stop_event, daemon_files, enable_vt, remove_files, restore_terminal,
    setup_worker_console, spawn_worker, stop_daemon, stop_requested, worker_mode, write_pid_file,
    write_rows_file,
};
use crate::config::Config;
use crate::info::Info;
use crate::plugins::{AnimationFrame, run_logo_animation_plugin};
use crate::ui::frames::load_animation_frames;
use crate::ui::layout;
use crate::ui::logo;
use crate::ui::nodes::prepare_render_tree;
use crate::ui::print::{FrameGeometry, LOGO_INFO_GAP, compute_frame_geometry};
use console::strip_ansi_codes;
use crossterm::terminal::size;
use std::io::{IsTerminal, Write, stdout};
use std::time::Duration;

const MIN_FRAME_DELAY_MS: u64 = 1;
const DEFAULT_LOGO_SGR: &str = "\x1b[38;2;128;128;128m";
const RESET_SGR: &str = "\x1b[0m";

pub(super) struct DaemonState {
    pub(super) geometry: FrameGeometry,
    pub(super) block_height: u16,
    pub(super) term_height: u16,
    pub(super) scale: f64,
}

pub(super) fn daemon_state(
    frames: &[AnimationFrame],
    ascii_width: usize,
    content_lines: &[String],
    config: &Config,
) -> DaemonState {
    let geometry = compute_frame_geometry(frames, ascii_width, content_lines, config);
    let term_height = size().map(|(_, h)| h).unwrap_or(24);
    let min_free_rows = config.daemon_min_rows.unwrap_or(6) as u16;

    let natural_height = geometry.scroll_margin.saturating_sub(4) as u16;
    let max_height = term_height.saturating_sub(min_free_rows).max(1);

    let (block_height, scale) = if natural_height > max_height {
        (max_height, natural_height as f64 / max_height as f64)
    } else {
        (natural_height, 1.0)
    };

    DaemonState {
        geometry,
        block_height: block_height.max(1),
        term_height,
        scale,
    }
}

fn visible_width(value: &str) -> usize {
    let stripped = console::strip_ansi_codes(value);
    console::measure_text_width(&stripped)
}

pub(super) fn scale_index(row: u16, source_len: usize, state: &DaemonState) -> usize {
    if source_len == 0 {
        return usize::MAX;
    }
    if state.scale <= 1.0 {
        return row as usize;
    }
    let pos = (row as f64) * state.scale;
    (pos as usize).min(source_len - 1)
}

/// Copy of the Unix truncation in `ui/print.rs` (private there), so both
/// platforms cut ANSI-colored lines the same way.
pub(super) fn truncate_line(line: &str, max_visible: usize) -> String {
    let stripped_len = console::measure_text_width(&strip_ansi_codes(line));
    if stripped_len <= max_visible {
        return line.to_string();
    }
    let mut result = String::new();
    let mut visible = 0;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            result.push(ch);
            if chars.next() == Some('[') {
                result.push('[');
                loop {
                    match chars.next() {
                        Some(c) if c.is_ascii_alphabetic() && c != '[' => {
                            result.push(c);
                            break;
                        }
                        Some(c) => result.push(c),
                        None => break,
                    }
                }
            }
        } else if visible < max_visible {
            result.push(ch);
            visible += 1;
        } else {
            result.push_str("...");
            break;
        }
    }
    result
}

fn append_logo_line(
    buf: &mut String,
    ascii_line: &str,
    ascii_width: usize,
    config: &Config,
    force_plain_logo: bool,
) {
    let is_custom_ascii =
        config.no_color || force_plain_logo || config.ascii.is_some() || config.logo_path.is_some();
    let padding = ascii_width.saturating_sub(visible_width(ascii_line));
    if is_custom_ascii {
        buf.push_str(ascii_line);
        buf.push_str(&" ".repeat(padding));
    } else {
        buf.push_str(DEFAULT_LOGO_SGR);
        buf.push_str(ascii_line);
        buf.push_str(&" ".repeat(padding));
        buf.push_str(RESET_SGR);
    }
}

fn append_daemon_row(
    buf: &mut String,
    ascii_line: &str,
    content_line: Option<&str>,
    geometry: &FrameGeometry,
    config: &Config,
    force_plain_logo: bool,
) {
    append_logo_line(
        buf,
        ascii_line,
        geometry.max_logo_width,
        config,
        force_plain_logo,
    );
    buf.push_str(LOGO_INFO_GAP);
    if let Some(line) = content_line {
        buf.push_str(&truncate_line(line, geometry.available_content_width));
    }
    buf.push_str("\x1b[K");
}

/// Builds the pinned frame as one buffer: hide cursor, save position, assert
/// the scroll region, draw each row with absolute positioning and restore the
/// user's cursor. Emitted with a single `write_all` so it cannot interleave
/// with the shell's output.
pub(super) fn build_frame_buffer(
    frame: &AnimationFrame,
    state: &DaemonState,
    content_lines: &[String],
    config: &Config,
    force_plain_logo: bool,
) -> String {
    let mut buf = String::new();
    buf.push_str("\x1b[?25l");
    buf.push_str("\x1b7");
    buf.push_str(&format!(
        "\x1b[{};{}r",
        state.block_height + 1,
        state.term_height
    ));

    for row in 0..state.block_height {
        let ascii_line = frame
            .lines
            .get(scale_index(row, frame.lines.len(), state))
            .map(|line| line.as_str())
            .unwrap_or("");
        let content_line = content_lines.get(scale_index(row, content_lines.len(), state));
        buf.push_str(&format!("\x1b[{};1H", row + 1));
        append_daemon_row(
            &mut buf,
            ascii_line,
            content_line.map(|line| line.as_str()),
            &state.geometry,
            config,
            force_plain_logo,
        );
    }

    buf.push_str("\x1b8");
    buf
}

pub(super) fn move_to_prompt(out: &mut impl Write, state: &DaemonState) {
    let _ = write!(out, "\x1b[{};1H", state.block_height + 1);
}

fn prepare_frames(
    info: &Info,
    config: &Config,
) -> Option<(Vec<AnimationFrame>, usize, Vec<String>, bool)> {
    if !stdout().is_terminal() {
        return None;
    }

    let nodes = prepare_render_tree(info, &config.modules, config);
    let (ascii_lines, image_printed, ascii_width, _image_height) = logo::get_logo_data(config);

    let term_width = size().map(|(w, _)| w as usize).unwrap_or(80);
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap = console::measure_text_width(LOGO_INFO_GAP) + gap_base;
    let mut available_width = term_width.saturating_sub(ascii_width + gap);
    if available_width < 10 && term_width > 40 {
        available_width = term_width.saturating_sub(ascii_width.max(12));
    }

    let mut content_lines = layout::get_content_lines(&nodes, config, Some(available_width));
    if config.no_color {
        content_lines = content_lines
            .iter()
            .map(|line| strip_ansi_codes(line).to_string())
            .collect();
    }

    let animation_config = config.logo_animation.as_ref()?;
    let plugin_name = animation_config.plugin.as_deref()?;

    let frame_sets = load_animation_frames(animation_config);
    let Ok(mut frames) =
        run_logo_animation_plugin(plugin_name, animation_config, &ascii_lines, frame_sets)
    else {
        return None;
    };

    if frames.is_empty() {
        return None;
    }

    logo::apply_logo_style(&mut frames, config);

    if !config.show_colors || config.no_color {
        for frame in &mut frames {
            frame.lines = frame
                .lines
                .iter()
                .map(|line| strip_ansi_codes(line).to_string())
                .collect();
        }
    }

    Some((frames, ascii_width, content_lines, image_printed))
}

fn run_animated_worker(info: &Info, config: &Config) {
    let Some((frames, ascii_width, content_lines, force_plain_logo)) = prepare_frames(info, config)
    else {
        return;
    };
    let files = daemon_files(false);
    setup_worker_console(&files);
    let event = create_stop_event();

    let mut out = stdout();
    let mut state = daemon_state(&frames, ascii_width, &content_lines, config);
    let mut last_size = size().ok();
    let mut frame_index = 0usize;

    loop {
        if stop_requested(event) || console_hung_up() {
            break;
        }

        let cur_size = match size() {
            Ok(size) => size,
            Err(_) => break,
        };
        if Some(cur_size) != last_size {
            last_size = Some(cur_size);
            state = daemon_state(&frames, ascii_width, &content_lines, config);
        }

        let frame = &frames[frame_index];
        let buffer = build_frame_buffer(frame, &state, &content_lines, config, force_plain_logo);
        if out.write_all(buffer.as_bytes()).is_err() || out.flush().is_err() {
            break;
        }

        std::thread::sleep(Duration::from_millis(
            frame.delay_ms.max(MIN_FRAME_DELAY_MS),
        ));
        frame_index = (frame_index + 1) % frames.len();
    }

    remove_files(&files);
    restore_terminal();
    std::process::exit(0);
}

/// Entry point for `--daemon` (or `daemon: true` in config).
pub fn draw_daemon(info: &Info, config: &Config) {
    if worker_mode() == Some(WORKER_ANIMATED) {
        run_animated_worker(info, config);
        return;
    }
    if !stdout().is_terminal() {
        return;
    }
    let Some((frames, ascii_width, content_lines, force_plain_logo)) = prepare_frames(info, config)
    else {
        return;
    };

    stop_daemon();
    std::thread::sleep(Duration::from_millis(50));

    if !enable_vt() {
        eprintln!("xfetch: daemon mode requires a terminal with ANSI support.");
        return;
    }

    let state = daemon_state(&frames, ascii_width, &content_lines, config);
    let mut out = stdout();
    let buffer = build_frame_buffer(&frames[0], &state, &content_lines, config, force_plain_logo);
    let _ = out.write_all(buffer.as_bytes());
    move_to_prompt(&mut out, &state);
    let _ = out.flush();

    let Some(pid) = spawn_worker(WORKER_ANIMATED) else {
        restore_terminal();
        return;
    };
    let files = daemon_files(false);
    write_pid_file(&files.pid, pid);
    write_rows_file(&files.rows, state.block_height);
}
