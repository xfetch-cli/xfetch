use super::files::DaemonFiles;
use std::path::PathBuf;
use std::sync::OnceLock;
use windows_sys::Win32::System::Console::{
    CTRL_CLOSE_EVENT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetConsoleProcessList,
    GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleCtrlHandler, SetConsoleMode,
};

/// Pid/rows files of the running worker, removed on a console close.
static CLOSE_FILES: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();

/// Turns on VT sequence processing for the console so the raw escape
/// sequences used by the pinned frames are interpreted. Returns false when
/// stdout is not a console (older Windows without VT support included).
pub(in crate::ui::win_daemon) fn enable_vt() -> bool {
    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        if handle.is_null() {
            return false;
        }
        let mut mode = 0u32;
        if GetConsoleMode(handle, &mut mode) == 0 {
            return false;
        }
        SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    }
}

fn ignore_ctrl_c() {
    unsafe {
        let _ = SetConsoleCtrlHandler(None, 1);
    }
}

unsafe extern "system" fn close_handler(ctrl_type: u32) -> i32 {
    if ctrl_type == CTRL_CLOSE_EVENT
        && let Some((pid, rows)) = CLOSE_FILES.get()
    {
        let _ = std::fs::remove_file(pid);
        let _ = std::fs::remove_file(rows);
    }
    0
}

/// Shared worker console setup: ignore Ctrl+C (the shell keeps sending it and
/// the daemon must survive) and remove the pid files if the console is
/// closed, mirroring `remove_files` from the Unix shutdown path.
pub(in crate::ui::win_daemon) fn setup_worker_console(files: &DaemonFiles) {
    let _ = CLOSE_FILES.set((files.pid.clone(), files.rows.clone()));
    let _ = enable_vt();
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(close_handler), 1);
    }
    ignore_ctrl_c();
}

/// True when only this process is still attached to the console: the shell
/// (and everything else) left, so the pinned block has no surface left.
pub(in crate::ui::win_daemon) fn console_hung_up() -> bool {
    let mut pids = [0u32; 32];
    let count = unsafe { GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32) };
    count == 1
}
