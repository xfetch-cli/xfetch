use super::super::super::console::{
    console_hung_up, create_stop_event, daemon_files, remove_files, restore_terminal,
    setup_worker_console, stop_requested,
};
use super::super::super::render::{build_frame_buffer, daemon_state};
use super::super::block::LiveBlock;
use super::schedule::{refresh_interval, sleep_ms};
use crossterm::terminal::size;
use std::io::{Write, stdout};
use std::time::{Duration, Instant};

pub(super) fn run_live_worker(mut block: LiveBlock, config_path: Option<String>) {
    let files = daemon_files(true);
    setup_worker_console(&files);
    let event = create_stop_event();

    let mut out = stdout();
    let prepare = |block: &LiveBlock| {
        daemon_state(
            &block.frames,
            block.ascii_width,
            &block.content_lines,
            &block.config,
        )
    };
    let mut state = prepare(&block);
    let mut last_size = size().ok();
    let mut frame_index = 0usize;
    let mut last_refresh = Instant::now();
    let mut first = true;

    loop {
        if stop_requested(event) || console_hung_up() {
            break;
        }

        let cur_size = match size() {
            Ok(size) => size,
            Err(_) => break,
        };
        let resized = Some(cur_size) != last_size;
        if resized {
            last_size = Some(cur_size);
            state = prepare(&block);
        }

        let now = Instant::now();
        let interval = refresh_interval(&block);
        let refreshed = now.duration_since(last_refresh) >= interval;
        if refreshed {
            block.refresh_content();
            state = prepare(&block);
            last_refresh = now;
        }

        let reloaded = block.maybe_reload(config_path.as_deref());
        if reloaded {
            state = prepare(&block);
            frame_index = 0;
            last_refresh = now;
        }

        let animated = block.frames.len() > 1;
        if first || animated || resized || refreshed || reloaded {
            let frame = &block.frames[frame_index];
            let buffer = build_frame_buffer(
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

        let delay = sleep_ms(&block, frame_index, animated);
        std::thread::sleep(Duration::from_millis(delay));
    }

    remove_files(&files);
    restore_terminal();
    std::process::exit(0);
}
