use super::super::util::{human_bytes, join_limited, opt, sanitize};
use sinf::hardware::StorageDevice;

pub(crate) fn format(devices: &[StorageDevice]) -> String {
    if devices.is_empty() {
        return "N/A".to_string();
    }
    let items: Vec<String> = devices.iter().map(format_device).collect();
    join_limited(items, 6)
}

fn format_device(device: &StorageDevice) -> String {
    let mut parts = vec![sanitize(&device.name), human_bytes(device.size_bytes)];
    if let Some(model) = opt(device.model.as_deref()) {
        parts.push(model);
    }
    if let Some(vendor) = opt(device.vendor.as_deref()) {
        parts.push(vendor);
    }
    if let Some(firmware) = opt(device.firmware.as_deref()) {
        parts.push(format!("fw {firmware}"));
    }
    if device.removable {
        parts.push("removable".to_string());
    }
    parts.push(if device.rotational { "hdd" } else { "ssd" }.to_string());
    parts.join(" ")
}
