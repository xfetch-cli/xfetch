use super::super::super::WORKER_ANIMATED;
use super::super::super::console::{
    daemon_files, enable_vt, restore_terminal, spawn_worker, stop_daemon, worker_mode,
    write_pid_file, write_rows_file,
};
use super::super::{build_frame_buffer, daemon_state, move_to_prompt};
use super::frames::prepare_frames;
use super::worker::run_animated_worker;
use crate::config::Config;
use crate::info::Info;
use crossterm::terminal::size;
use std::io::{IsTerminal, Write, stdout};
use std::time::Duration;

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
