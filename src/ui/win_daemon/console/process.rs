use super::super::STOP_WAIT_MS;
use super::event::event_name;
use super::files::{daemon_files, remove_files};
use std::io::{Write, stdout};
use std::path::Path;
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{
    EVENT_MODIFY_STATE, OpenEventW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW, SetEvent, TerminateProcess,
    WaitForSingleObject,
};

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
