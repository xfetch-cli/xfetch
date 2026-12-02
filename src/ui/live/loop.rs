use super::INTERRUPTED;
use super::state::LiveBlock;
use crate::info::platform::live_policy;
use crate::ui::print::{build_daemon_frame_buffer, daemon_prepare, terminal_hung_up};
use crossterm::terminal::size;
use std::io::{Write, stdout};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// Poll cadence (ms) when the logo is static: we re-render only on resize,
/// refresh or reload ticks, so this only controls how quickly those are
/// noticed.
const POLL_MS: u64 = 100;

/// Child loop: polls for resize/stop, refreshes the live subset on the cadence
/// set by `daemon_live_refresh` (or the platform policy), hot-reloads the
/// config when enabled, and re-renders the pinned block (animating the logo
/// when `frames.len() > 1`).
pub(super) fn print_live_output(block: &mut LiveBlock, config_path: Option<&str>) {
    let mut out = stdout();
    let mut state = daemon_prepare(
        &block.frames,
        block.ascii_width,
        &block.content_lines,
        &block.config,
    );
    let mut last_size = size().ok();
    let mut frame_index = 0usize;
    let mut last_refresh = Instant::now();
    let mut first = true;

    loop {
        if INTERRUPTED.load(Ordering::SeqCst) {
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
        let resized = Some(cur_size) != last_size;
        if resized {
            last_size = Some(cur_size);
            state = daemon_prepare(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
        }

        let now = Instant::now();
        let policy = live_policy();
        let interval = Duration::from_secs(
            block
                .config
                .daemon_live_refresh
                .unwrap_or(policy.default_refresh_secs)
                .max(1),
        );
        let refreshed = now.duration_since(last_refresh) >= interval;
        if refreshed {
            block.refresh_content();
            state = daemon_prepare(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
            last_refresh = now;
        }

        let reloaded = block.maybe_reload(config_path);
        if reloaded {
            state = daemon_prepare(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
            frame_index = 0;
            last_refresh = now;
        }

        // With a static logo only re-render on resize/refresh/reload ticks;
        // animated logos re-render on every frame.
        let animated = block.frames.len() > 1;
        if first || animated || resized || refreshed || reloaded {
            let frame = &block.frames[frame_index];
            let buffer = build_daemon_frame_buffer(
                frame,
                &state,
                &block.content_lines,
                &block.config,
                block.force_plain_logo,
            );
            if out.write_all(buffer.as_bytes()).is_err() || out.flush().is_err() {
                break;
            }
            frame_index = (frame_index + 1) % block.frames.len();
            first = false;
        }

        let sleep_ms = if animated {
            block.frames[frame_index].delay_ms.max(1)
        } else {
            POLL_MS
        };
        std::thread::sleep(Duration::from_millis(sleep_ms));
    }
}
