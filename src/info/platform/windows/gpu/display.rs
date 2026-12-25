use std::mem::zeroed;

use windows_sys::Win32::Graphics::Gdi::{DISPLAY_DEVICEW, EnumDisplayDevicesW};

pub(super) fn display_adapters() -> Vec<String> {
    let mut gpus = Vec::new();
    let mut index = 0u32;
    loop {
        let mut device: DISPLAY_DEVICEW = unsafe { zeroed() };
        device.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        let found = unsafe { EnumDisplayDevicesW(std::ptr::null(), index, &mut device, 0) };
        if found == 0 {
            break;
        }
        index += 1;
        let name = wide_to_string(&device.DeviceString);
        if !name.is_empty() && !gpus.contains(&name) {
            gpus.push(name);
        }
    }
    gpus
}

fn wide_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}
