use super::super::terminal::SetScrollRegion;
use super::rows::append_daemon_row;
use super::state::DaemonState;
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crossterm::Command;
use crossterm::cursor::{Hide, MoveTo, RestorePosition, SavePosition};

/// Builds the entire pinned frame as one string buffer.
///
/// Emitted with a single `write_all` so it cannot interleave with the shell's
/// own output. It hides the cursor, saves the user's cursor, re-asserts the
/// scroll region (the shell may reset it), draws each pinned row with absolute
/// positioning, and finally restores the user's cursor — leaving it untouched
/// so typed input is never yanked away.
#[cfg(unix)]
pub fn build_daemon_frame_buffer(
    frame: &AnimationFrame,
    state: &DaemonState,
    content_lines: &[String],
    config: &Config,
    force_plain_logo: bool,
) -> String {
    let mut buf = String::new();

    let _ = Hide.write_ansi(&mut buf);
    let _ = SavePosition.write_ansi(&mut buf);
    let _ = SetScrollRegion(state.block_height + 1, state.term_height).write_ansi(&mut buf);

    for row in 0..state.block_height {
        let ascii_line = frame
            .lines
            .get(scale_index(row, frame.lines.len(), state))
            .map(|l| l.as_str())
            .unwrap_or("");
        let content_line = content_lines.get(scale_index(row, content_lines.len(), state));
        let _ = MoveTo(0, row).write_ansi(&mut buf);
        append_daemon_row(
            &mut buf,
            ascii_line,
            content_line.map(|l| l.as_str()),
            &state.geometry,
            config,
            force_plain_logo,
        );
    }

    let _ = RestorePosition.write_ansi(&mut buf);
    buf
}

#[cfg(unix)]
fn scale_index(row: u16, source_len: usize, state: &DaemonState) -> usize {
    if source_len == 0 {
        return usize::MAX;
    }
    if state.scale <= 1.0 {
        return row as usize;
    }
    let pos = (row as f64) * state.scale;
    (pos as usize).min(source_len - 1)
}
