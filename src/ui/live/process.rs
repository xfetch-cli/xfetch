use crate::config::config_dir;
use crate::ui::pidfile;
use std::path::PathBuf;

fn pid_file_path() -> PathBuf {
    config_dir().join("xfetch").join("daemon_live.pid")
}

fn rows_file_path() -> PathBuf {
    config_dir().join("xfetch").join("daemon_live.rows")
}

pub(super) fn write_pid_file(pid: i32) {
    pidfile::write(&pid_file_path(), pid);
}

pub(super) fn write_rows_file(rows: u16) {
    if let Some(parent) = rows_file_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(rows_file_path(), rows.to_string());
}

pub(super) fn remove_files() {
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
