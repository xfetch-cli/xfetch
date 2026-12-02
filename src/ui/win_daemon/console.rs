use super::{ENV_WORKER, STOP_WAIT_MS, WORKER_ANIMATED, WORKER_LIVE};
use crate::config::config_dir;
use std::io::{Write, stdout};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Console::{
    CTRL_CLOSE_EVENT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetConsoleProcessList,
    GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleCtrlHandler, SetConsoleMode,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, OpenEventW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW, SetEvent, TerminateProcess,
    WaitForSingleObject,
};

/// Pid/rows files of the running worker, removed on a console close.
static CLOSE_FILES: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();

pub(super) struct DaemonFiles {
    pub(super) pid: PathBuf,
    pub(super) rows: PathBuf,
}

pub(super) fn daemon_files(live: bool) -> DaemonFiles {
    let dir = config_dir().join("xfetch");
    let name = if live { "daemon_live" } else { "daemon" };
    DaemonFiles {
        pid: dir.join(format!("{name}.pid")),
        rows: dir.join(format!("{name}.rows")),
    }
}

pub(super) fn write_pid_file(path: &Path, pid: u32) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, pid.to_string());
}

pub(super) fn write_rows_file(path: &Path, rows: u16) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, rows.to_string());
}

pub(super) fn remove_files(files: &DaemonFiles) {
    let _ = std::fs::remove_file(&files.pid);
    let _ = std::fs::remove_file(&files.rows);
}

pub(super) fn worker_mode() -> Option<&'static str> {
    match std::env::var(ENV_WORKER).ok()?.as_str() {
        WORKER_ANIMATED => Some(WORKER_ANIMATED),
        WORKER_LIVE => Some(WORKER_LIVE),
        _ => None,
    }
}

/// Turns on VT sequence processing for the console so the raw escape
/// sequences used by the pinned frames are interpreted. Returns false when
/// stdout is not a console (older Windows without VT support included).
pub(super) fn enable_vt() -> bool {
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
pub(super) fn setup_worker_console(files: &DaemonFiles) {
    let _ = CLOSE_FILES.set((files.pid.clone(), files.rows.clone()));
    let _ = enable_vt();
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(close_handler), 1);
    }
    ignore_ctrl_c();
}

pub(super) fn event_name(pid: u32) -> Vec<u16> {
    format!("Local\\xfetch-daemon-{pid}")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}

pub(super) fn create_stop_event() -> HANDLE {
    let name = event_name(std::process::id());
    unsafe { CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()) }
}

pub(super) fn stop_requested(event: HANDLE) -> bool {
    !event.is_null() && unsafe { WaitForSingleObject(event, 0) == WAIT_OBJECT_0 }
}

/// True when only this process is still attached to the console: the shell
/// (and everything else) left, so the pinned block has no surface left.
pub(super) fn console_hung_up() -> bool {
    let mut pids = [0u32; 32];
    let count = unsafe { GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32) };
    count == 1
}

fn is_xfetch_process(pid: u32) -> bool {
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return false;
    }
    let mut buf = [0u16; 260];
    let mut len = buf.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len) };
    unsafe { CloseHandle(handle) };
    if ok == 0 {
        return false;
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    Path::new(&path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .is_some_and(|stem| stem.eq_ignore_ascii_case("xfetch"))
}

/// Restores the terminal after a daemon exit: cursor visible, scroll region
/// reset to the full screen.
pub fn restore_terminal() {
    let mut out = stdout();
    let _ = out.write_all(b"\x1b[?25h\x1b[r");
    let _ = out.flush();
}

fn stop_impl(live: bool) -> bool {
    let files = daemon_files(live);
    let Ok(content) = std::fs::read_to_string(&files.pid) else {
        return false;
    };
    let Ok(pid) = content.trim().parse::<u32>() else {
        return false;
    };
    if !is_xfetch_process(pid) {
        remove_files(&files);
        return false;
    }

    let signal = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, event_name(pid).as_ptr()) };
    if !signal.is_null() {
        unsafe {
            SetEvent(signal);
            CloseHandle(signal);
        }
        let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
        if !process.is_null() {
            unsafe {
                WaitForSingleObject(process, STOP_WAIT_MS);
                CloseHandle(process);
            }
        }
    }
    if is_xfetch_process(pid) {
        let process = unsafe { OpenProcess(PROCESS_TERMINATE, 0, pid) };
        if !process.is_null() {
            unsafe {
                TerminateProcess(process, 0);
                CloseHandle(process);
            }
            // The worker could not clean up after itself: restore the console
            // from here (normally the worker does it on the stop event).
            restore_terminal();
        }
    }

    remove_files(&files);
    true
}

pub fn stop_daemon() -> bool {
    stop_impl(false)
}

pub fn stop_live_daemon() -> bool {
    stop_impl(true)
}

/// Spawns the detached worker with the parent's own arguments (so the CLI and
/// config routing resolve identically) plus the worker marker.
pub(super) fn spawn_worker(mode: &str) -> Option<u32> {
    let exe = std::env::current_exe().ok()?;
    let mut command = std::process::Command::new(exe);
    for arg in std::env::args_os().skip(1) {
        command.arg(arg);
    }
    command
        .env(ENV_WORKER, mode)
        .stdin(std::process::Stdio::null());
    command.spawn().ok().map(|child| child.id())
}
