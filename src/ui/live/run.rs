use super::process::{remove_files, stop_live_daemon, write_pid_file, write_rows_file};
use super::signal::{INTERRUPTED, install_signal_handlers};
use super::state::LiveBlock;
use crate::config::Config;
use crate::info::Info;
use crate::ui::print::{
    DaemonState, build_daemon_frame_buffer, daemon_move_to_prompt, daemon_prepare, restore_terminal,
};
use crossterm::terminal::size;
use std::io::{IsTerminal, Write, stdout};
use std::sync::atomic::Ordering;
use std::time::Duration;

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

    super::r#loop::print_live_output(&mut block, config_path.as_deref());

    remove_files();
    restore_terminal();
    std::process::exit(0);
}
