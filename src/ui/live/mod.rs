//! Live stats daemon (`daemon_live` in config).
//!
//! Sibling of `ui/daemon.rs` (the animated-logo daemon), kept in its own file
//! so the existing daemon stays untouched. It pins a fetch block at the top of
//! the terminal and re-probes a lightweight subset of modules every
//! `daemon_live_refresh` seconds, re-rendering the block with fresh values
//! (cpu/memory/battery/...). When `logo_animation` is configured, the logo
//! keeps animating while the content updates live; otherwise the logo is
//! static.
//!
//! With `daemon_live_reload` (or `--daemon-live-reload`) the block also
//! watches the config file (and the active theme) and re-applies changes —
//! modules, colors, layout, logo, refresh cadence — without restarting.
//!
//! The engine is platform-agnostic: it reuses the probes from
//! `info::platform` and the per-OS refresh cadence/module policy from
//! `platform/<os>/live.rs`.

mod r#loop;
mod render;
mod state;

use crate::config::{Config, config_dir};
use crate::info::Info;
use crate::ui::pidfile;
use crate::ui::print::{
    DaemonState, build_daemon_frame_buffer, daemon_move_to_prompt, daemon_prepare, restore_terminal,
};
use crossterm::terminal::size;
use state::LiveBlock;
use std::io::{IsTerminal, Write, stdout};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[cfg(test)]
pub(crate) use crate::config::ModuleConfig;
#[cfg(test)]
pub(crate) use crate::info::platform::LivePolicy;
#[cfg(test)]
pub(crate) use state::{ReloadWatch, live_config, live_modules};

pub static INTERRUPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_signal(_: i32) {
    INTERRUPTED.store(true, Ordering::SeqCst);
}

fn install_signal_handlers() {
    use libc::sighandler_t;
    unsafe {
        let handler = handle_signal as *const () as sighandler_t;
        libc::signal(libc::SIGINT, handler);
        libc::signal(libc::SIGTERM, handler);
        libc::signal(libc::SIGHUP, handler);
    }
}

fn pid_file_path() -> PathBuf {
    config_dir().join("xfetch").join("daemon_live.pid")
}

fn rows_file_path() -> PathBuf {
    config_dir().join("xfetch").join("daemon_live.rows")
}

fn write_pid_file(pid: i32) {
    pidfile::write(&pid_file_path(), pid);
}

fn write_rows_file(rows: u16) {
    if let Some(parent) = rows_file_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(rows_file_path(), rows.to_string());
}

fn remove_files() {
    pidfile::remove(&pid_file_path());
    let _ = std::fs::remove_file(rows_file_path());
}

/// Stops a running live daemon (`--daemon-live-stop`). Mirrors
/// `daemon::stop_daemon`, against the live pid file.
pub fn stop_live_daemon() -> bool {
    let Some(identity) = pidfile::read(&pid_file_path()) else {
        return false;
    };
    if !pidfile::matches(&identity) {
        remove_files();
        return false;
    }
    unsafe {
        libc::kill(identity.pid, libc::SIGTERM);
    }
    remove_files();
    true
}

/// Entry point for the live stats daemon (`daemon_live: true` in config, not
/// disabled by `--no-daemon-live`).
///
/// `config_path` is the config file the hot reload watches (when `reload` is
/// enabled); `reload` comes from `daemon_live_reload` or `--daemon-live-reload`.
///
/// Forks to the background the same way `daemon::draw_daemon` does: the parent
/// writes `daemon_live.pid` and returns immediately; the child re-probes and
/// re-renders forever. Stop it with `--daemon-live-stop`.
pub fn draw_live_daemon(_info: &Info, config: &Config, config_path: Option<String>, reload: bool) {
    if !stdout().is_terminal() {
        return;
    }
    // Guard against degenerate terminal sizes (e.g. size 0x0 in a scripted
    // pty), where the frame geometry math would divide by zero.
    if let Ok((w, h)) = size()
        && (w == 0 || h == 0)
    {
        return;
    }

    let mut block = LiveBlock::build(config, config_path.as_deref(), reload);

    stop_live_daemon();
    std::thread::sleep(Duration::from_millis(50));

    let state: DaemonState = daemon_prepare(
        &block.frames,
        block.ascii_width,
        &block.content_lines,
        &block.config,
    );
    let mut out = stdout();

    let buffer = build_daemon_frame_buffer(
        &block.frames[0],
        &state,
        &block.content_lines,
        &block.config,
        block.force_plain_logo,
    );
    let _ = out.write_all(buffer.as_bytes());
    daemon_move_to_prompt(&mut out, &state);
    let _ = out.flush();

    let pid = unsafe { libc::fork() };
    if pid < 0 {
        restore_terminal();
        return;
    }

    if pid > 0 {
        write_pid_file(pid);
        write_rows_file(state.block_height);
        return;
    }

    unsafe {
        libc::setsid();
    }
    INTERRUPTED.store(false, Ordering::SeqCst);
    install_signal_handlers();

    r#loop::print_live_output(&mut block, config_path.as_deref());

    remove_files();
    restore_terminal();
    std::process::exit(0);
}

#[cfg(test)]
mod tests;
