use super::super::state::{DaemonState, scale_index};
use super::row::append_daemon_row;
use crate::config::Config;
use crate::plugins::AnimationFrame;
use std::io::Write;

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
