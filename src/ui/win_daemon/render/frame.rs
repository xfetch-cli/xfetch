use super::state::{DaemonState, scale_index};
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crate::ui::print::{FrameGeometry, LOGO_INFO_GAP};
use console::strip_ansi_codes;
use std::io::Write;

const DEFAULT_LOGO_SGR: &str = "\x1b[38;2;128;128;128m";
const RESET_SGR: &str = "\x1b[0m";

fn visible_width(value: &str) -> usize {
    let stripped = console::strip_ansi_codes(value);
    console::measure_text_width(&stripped)
}

/// Copy of the Unix truncation in `ui/print.rs` (private there), so both
/// platforms cut ANSI-colored lines the same way.
pub(in crate::ui::win_daemon) fn truncate_line(line: &str, max_visible: usize) -> String {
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
pub(in crate::ui::win_daemon) fn build_frame_buffer(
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

pub(in crate::ui::win_daemon) fn move_to_prompt(out: &mut impl Write, state: &DaemonState) {
    let _ = write!(out, "\x1b[{};1H", state.block_height + 1);
}
