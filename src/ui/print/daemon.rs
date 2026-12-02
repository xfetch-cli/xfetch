use super::frame::{FrameGeometry, MIN_FRAME_DELAY_MS, compute_frame_geometry};
use super::terminal::{SetScrollRegion, terminal_hung_up};
use super::{DEFAULT_LOGO_COLOR, LOGO_INFO_GAP, truncate_line, visible_width};
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crossterm::Command;
use crossterm::cursor::{Hide, MoveTo, RestorePosition, SavePosition};
use crossterm::execute;
use crossterm::style::{Print, ResetColor, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType, size};
use std::io::{Stdout, Write, stdout};
use std::time::Duration;

#[cfg(unix)]
pub struct DaemonState {
    pub geometry: FrameGeometry,
    pub block_height: u16,
    pub term_height: u16,
    pub scale: f64,
}

#[cfg(unix)]
pub fn daemon_prepare(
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

#[cfg(unix)]
pub fn daemon_move_to_prompt(out: &mut Stdout, state: &DaemonState) {
    let _ = execute!(out, MoveTo(0, state.block_height));
}

#[cfg(unix)]
fn append_logo_line(
    buf: &mut String,
    ascii_line: &str,
    ascii_width: usize,
    config: &Config,
    force_plain_logo: bool,
) {
    let is_custom_ascii =
        config.no_color || force_plain_logo || config.ascii.is_some() || config.logo_path.is_some();
    let visible_len = visible_width(ascii_line);
    let padding = ascii_width.saturating_sub(visible_len);
    let text = format!("{}{}", ascii_line, " ".repeat(padding));

    if is_custom_ascii {
        let _ = Print(text).write_ansi(buf);
    } else {
        let _ = SetForegroundColor(DEFAULT_LOGO_COLOR).write_ansi(buf);
        let _ = Print(text).write_ansi(buf);
        let _ = ResetColor.write_ansi(buf);
    }
}

#[cfg(unix)]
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
    let _ = Print(LOGO_INFO_GAP).write_ansi(buf);
    if let Some(line) = content_line {
        let line = truncate_line(line, geometry.available_content_width);
        let _ = Print(line).write_ansi(buf);
    }
    let _ = Clear(ClearType::UntilNewLine).write_ansi(buf);
}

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

#[cfg(unix)]
pub fn print_daemon_output(
    frames: &[AnimationFrame],
    ascii_width: usize,
    content_lines: &[String],
    config: &Config,
    force_plain_logo: bool,
) {
    if frames.is_empty() {
        return;
    }

    let mut out = stdout();
    let mut state = daemon_prepare(frames, ascii_width, content_lines, config);
    let mut last_size = size().ok();
    let mut frame_index = 0usize;

    loop {
        if crate::ui::daemon::INTERRUPTED.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
        // The terminal window may have closed under the detached daemon; a
        // hangup or a failed write means the pinned block is gone for good.
        if terminal_hung_up() {
            break;
        }

        let cur_size = match size() {
            Ok(s) => s,
            Err(_) => break,
        };

        if Some(cur_size) != last_size {
            last_size = Some(cur_size);
            state = daemon_prepare(frames, ascii_width, content_lines, config);
        }

        let frame = &frames[frame_index];
        let buffer =
            build_daemon_frame_buffer(frame, &state, content_lines, config, force_plain_logo);
        if out.write_all(buffer.as_bytes()).is_err() || out.flush().is_err() {
            break;
        }

        let delay = std::cmp::max(MIN_FRAME_DELAY_MS, frame.delay_ms);
        std::thread::sleep(Duration::from_millis(delay));

        frame_index = (frame_index + 1) % frames.len();
    }
}
