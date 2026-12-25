use super::frames::prepare_frames;
use super::process::{remove_pid_file, stop_daemon, write_pid_file, write_rows_file};
use super::signal::{INTERRUPTED, install_signal_handlers};
use crate::config::Config;
use crate::info::Info;
use crate::ui::print::{
    DaemonState, build_daemon_frame_buffer, daemon_move_to_prompt, daemon_prepare,
    print_daemon_output, restore_terminal,
};
use std::io::{Write, stdout};
use std::sync::atomic::Ordering;

/// Entry point for `--daemon` (or `daemon: true` in config).
///
/// Forks to the background: the parent writes its PID to
/// `~/.config/xfetch/daemon.pid` and exits immediately, so the shell prompt
/// returns instantly. The child keeps rendering the animation loop pinned at
/// the top of the terminal. Stop it with `--daemon-stop`.
pub fn draw_daemon(info: &Info, config: &Config) {
    let Some((frames, ascii_width, content_lines, force_plain_logo)) = prepare_frames(info, config)
    else {
        return;
    };

    stop_daemon();
    std::thread::sleep(std::time::Duration::from_millis(50));

    let state: DaemonState = daemon_prepare(&frames, ascii_width, &content_lines, config);

    let mut out = stdout();

    let buffer =
        build_daemon_frame_buffer(&frames[0], &state, &content_lines, config, force_plain_logo);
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

    print_daemon_output(
        &frames,
        ascii_width,
        &content_lines,
        config,
        force_plain_logo,
    );

    remove_pid_file();
    restore_terminal();
    std::process::exit(0);
}
