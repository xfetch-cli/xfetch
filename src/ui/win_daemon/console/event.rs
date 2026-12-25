use windows_sys::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

pub(in crate::ui::win_daemon) fn event_name(pid: u32) -> Vec<u16> {
    format!("Local\\xfetch-daemon-{pid}")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}

pub(in crate::ui::win_daemon) fn create_stop_event() -> HANDLE {
    let name = event_name(std::process::id());
    unsafe { CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()) }
}

pub(in crate::ui::win_daemon) fn stop_requested(event: HANDLE) -> bool {
    !event.is_null() && unsafe { WaitForSingleObject(event, 0) == WAIT_OBJECT_0 }
}
