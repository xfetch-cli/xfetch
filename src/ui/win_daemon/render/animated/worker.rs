use super::super::super::console::{
    console_hung_up, create_stop_event, daemon_files, remove_files, restore_terminal,
    setup_worker_console, stop_requested,
};
use super::super::{build_frame_buffer, daemon_state};
use super::frames::prepare_frames;
use crate::config::Config;
use crate::info::Info;
use crossterm::terminal::size;
use std::io::{Write, stdout};
use std::time::Duration;

const MIN_FRAME_DELAY_MS: u64 = 1;

pub(super) fn run_animated_worker(info: &Info, config: &Config) {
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
