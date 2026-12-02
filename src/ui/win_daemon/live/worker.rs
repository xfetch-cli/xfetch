use super::super::WORKER_LIVE;
use super::super::console::{
    console_hung_up, create_stop_event, daemon_files, enable_vt, remove_files, restore_terminal,
    setup_worker_console, spawn_worker, stop_live_daemon, stop_requested, worker_mode,
    write_pid_file, write_rows_file,
};
use super::super::render::{build_frame_buffer, daemon_state, move_to_prompt};
use super::block::LiveBlock;
use crate::config::Config;
use crate::info::Info;
use crossterm::terminal::size;
use std::io::{IsTerminal, Write, stdout};
use std::time::{Duration, Instant};

const POLL_MS: u64 = 100;

fn run_live_worker(mut block: LiveBlock, config_path: Option<String>) {
    let files = daemon_files(true);
    setup_worker_console(&files);
    let event = create_stop_event();

    let mut out = stdout();
    let mut state = daemon_state(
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
            state = daemon_state(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
        }

        let now = Instant::now();
        let default_refresh = crate::info::platform::windows::live::DEFAULT_LIVE_REFRESH_SECS;
        let interval = Duration::from_secs(
            block
                .config
                .daemon_live_refresh
                .unwrap_or(default_refresh)
                .max(1),
        );
        let refreshed = now.duration_since(last_refresh) >= interval;
        if refreshed {
            block.refresh_content();
            state = daemon_state(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
            last_refresh = now;
        }

        let reloaded = block.maybe_reload(config_path.as_deref());
        if reloaded {
            state = daemon_state(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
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

        let sleep_ms = if animated {
            block.frames[frame_index].delay_ms.max(1)
        } else {
            POLL_MS
        };
        std::thread::sleep(Duration::from_millis(sleep_ms));
    }

    remove_files(&files);
    restore_terminal();
    std::process::exit(0);
}

/// Entry point for the live stats daemon (`daemon_live: true` in config).
pub fn draw_live_daemon(_info: &Info, config: &Config, config_path: Option<String>, reload: bool) {
    if worker_mode() == Some(WORKER_LIVE) {
        let block = LiveBlock::build(config, config_path.as_deref(), reload);
        run_live_worker(block, config_path);
        return;
    }
    if !stdout().is_terminal() {
        return;
    }
    if let Ok((w, h)) = size()
        && (w == 0 || h == 0)
    {
        return;
    }
    if !enable_vt() {
        eprintln!("xfetch: live daemon mode requires a terminal with ANSI support.");
        return;
    }

    let block = LiveBlock::build(config, config_path.as_deref(), reload);

    stop_live_daemon();
    std::thread::sleep(Duration::from_millis(50));

    let state = daemon_state(
        &block.frames,
        block.ascii_width,
        &block.content_lines,
        &block.config,
    );
    let mut out = stdout();
    let buffer = build_frame_buffer(
        &block.frames[0],
        &state,
        &block.content_lines,
        &block.config,
        block.force_plain_logo,
    );
    let _ = out.write_all(buffer.as_bytes());
    move_to_prompt(&mut out, &state);
    let _ = out.flush();

    let Some(pid) = spawn_worker(WORKER_LIVE) else {
        restore_terminal();
        return;
    };
    let files = daemon_files(true);
    write_pid_file(&files.pid, pid);
    write_rows_file(&files.rows, state.block_height);
}
