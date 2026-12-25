use crate::config::config_dir;
use crate::ui::pidfile;
use std::path::PathBuf;

fn pid_file_path() -> PathBuf {
    config_dir().join("xfetch").join("daemon.pid")
}

fn rows_file_path() -> PathBuf {
    config_dir().join("xfetch").join("daemon.rows")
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

pub(super) fn remove_pid_file() {
    pidfile::remove(&pid_file_path());
    let _ = std::fs::remove_file(rows_file_path());
}

pub fn stop_daemon() -> bool {
    let Some(identity) = pidfile::read(&pid_file_path()) else {
        return false;
    };
    if !pidfile::matches(&identity) {
        remove_pid_file();
        return false;
    }
    unsafe {
        libc::kill(identity.pid, libc::SIGTERM);
    }
    remove_pid_file();
    true
}
