use std::ffi::c_void;
use std::mem::size_of;
use std::path::Path;

use windows_sys::Wdk::System::Threading::{NtQueryInformationProcess, ProcessBasicInformation};
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_BASIC_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};

/// Identity of one process: parent id and executable file name.
pub(super) struct ProcessInfo {
    pub(super) parent_pid: u32,
    pub(super) name: String,
}

pub(super) fn current_pid() -> u32 {
    unsafe { GetCurrentProcessId() }
}

/// Reads parent id and executable name of a single process. Only ancestors
/// on the current process chain are queried, so shell detection costs a
/// couple of `OpenProcess` calls instead of walking the whole process table
/// (Toolhelp snapshots take milliseconds on busy systems).
pub(super) fn process_info(pid: u32) -> Option<ProcessInfo> {
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    let mut basic: PROCESS_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let mut returned = 0u32;
    let status = unsafe {
        NtQueryInformationProcess(
            handle,
            ProcessBasicInformation,
            (&mut basic as *mut PROCESS_BASIC_INFORMATION).cast::<c_void>(),
            size_of::<PROCESS_BASIC_INFORMATION>() as u32,
            &mut returned,
        )
    };
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let named = unsafe { QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len) };
    unsafe { CloseHandle(handle) };
    if status < 0 || named == 0 {
        return None;
    }
    let full = String::from_utf16_lossy(&buf[..len as usize]);
    let name = Path::new(&full).file_name()?.to_str()?.to_string();
    Some(ProcessInfo {
        parent_pid: basic.InheritedFromUniqueProcessId as u32,
        name,
    })
}
