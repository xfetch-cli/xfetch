use crate::config::config_dir;
use std::path::{Path, PathBuf};

pub(in crate::ui::win_daemon) struct DaemonFiles {
    pub(in crate::ui::win_daemon) pid: PathBuf,
    pub(in crate::ui::win_daemon) rows: PathBuf,
}

pub(in crate::ui::win_daemon) fn daemon_files(live: bool) -> DaemonFiles {
    let dir = config_dir().join("xfetch");
    let name = if live { "daemon_live" } else { "daemon" };
    DaemonFiles {
        pid: dir.join(format!("{name}.pid")),
        rows: dir.join(format!("{name}.rows")),
    }
}

pub(in crate::ui::win_daemon) fn write_pid_file(path: &Path, pid: u32) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, pid.to_string());
}

pub(in crate::ui::win_daemon) fn write_rows_file(path: &Path, rows: u16) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, rows.to_string());
}

pub(in crate::ui::win_daemon) fn remove_files(files: &DaemonFiles) {
    let _ = std::fs::remove_file(&files.pid);
    let _ = std::fs::remove_file(&files.rows);
}
