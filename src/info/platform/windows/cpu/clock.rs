use std::ffi::c_void;

use windows_sys::Win32::System::Power::{
    CallNtPowerInformation, PROCESSOR_POWER_INFORMATION, ProcessorInformation,
};

/// Current clock of the first logical processor, matching sinf's
/// `frequency()` (which also samples `CallNtPowerInformation`).
pub(super) fn current_mhz(count: usize) -> Option<u32> {
    if count == 0 {
        return None;
    }
    let mut infos: Vec<PROCESSOR_POWER_INFORMATION> = Vec::with_capacity(count);
    let size = (count * std::mem::size_of::<PROCESSOR_POWER_INFORMATION>()) as u32;
    let status = unsafe {
        CallNtPowerInformation(
            ProcessorInformation,
            std::ptr::null(),
            0,
            infos.as_mut_ptr().cast::<c_void>(),
            size,
        )
    };
    if status != 0 {
        return None;
    }
    unsafe { infos.set_len(count) };
    infos
        .first()
        .map(|info| info.CurrentMhz)
        .filter(|mhz| *mhz > 0)
}
