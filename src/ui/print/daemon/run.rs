use super::super::frame::MIN_FRAME_DELAY_MS;
use super::super::terminal::terminal_hung_up;
use super::buffer::build_daemon_frame_buffer;
use super::state::daemon_prepare;
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crossterm::terminal::size;
use std::io::{Write, stdout};
use std::time::Duration;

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
