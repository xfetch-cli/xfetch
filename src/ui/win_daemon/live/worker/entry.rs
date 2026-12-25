use super::super::super::WORKER_LIVE;
use super::super::super::console::{
    daemon_files, enable_vt, restore_terminal, spawn_worker, stop_live_daemon, worker_mode,
    write_pid_file, write_rows_file,
};
use super::super::super::render::{build_frame_buffer, daemon_state, move_to_prompt};
use super::super::block::LiveBlock;
use super::run::run_live_worker;
use crate::config::Config;
use crate::info::Info;
use crossterm::terminal::size;
use std::io::{IsTerminal, Write, stdout};
use std::time::Duration;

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
