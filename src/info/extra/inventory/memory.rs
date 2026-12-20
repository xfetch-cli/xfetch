use super::super::util::{human_bytes, join_limited, opt};
use sinf::hardware::MemoryDevice;

pub(crate) fn format(devices: &[MemoryDevice]) -> String {
    if devices.is_empty() {
        return "N/A".to_string();
    }
    let populated = devices.iter().filter(|device| device.is_populated).count();
    let mut items = vec![format!("{populated}/{} slots populated", devices.len())];
    let modules: Vec<String> = devices
        .iter()
        .filter(|device| device.is_populated)
        .map(format_device)
        .collect();
    if !modules.is_empty() {
        items.push(join_limited(modules, 4));
    }
    items.join(" · ")
}

fn format_device(device: &MemoryDevice) -> String {
    let mut parts = Vec::new();
    if let Some(locator) = opt(device.locator.as_deref()) {
        parts.push(locator);
    }
    if let Some(size) = device.size_bytes {
        parts.push(human_bytes(size));
    }
    if let Some(kind) = opt(device.memory_type.as_deref()) {
        parts.push(kind);
    }
    if let Some(speed) = device.configured_speed_mts.or(device.speed_mts) {
        parts.push(format!("{speed} MT/s"));
    }
    if let Some(form) = opt(device.form_factor.as_deref()) {
        parts.push(form);
    }
    if let Some(manufacturer) = opt(device.manufacturer.as_deref()) {
        parts.push(manufacturer);
    }
    if let Some(part) = opt(device.part_number.as_deref()) {
        parts.push(part);
    }
    if parts.is_empty() {
        "module".to_string()
    } else {
        parts.join(" ")
    }
}
