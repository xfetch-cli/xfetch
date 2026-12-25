use sinf::hardware::Hardware;

use crate::info::platform::shared::NA;

pub fn get_battery_info() -> String {
    let Ok(hardware) = Hardware::new() else {
        return NA.to_string();
    };
    let Some(battery) = hardware
        .batteries
        .iter()
        .find(|battery| battery.capacity.is_some())
    else {
        return NA.to_string();
    };
    let Some(capacity) = battery.capacity else {
        return NA.to_string();
    };
    let pct = capacity.round().clamp(0.0, 100.0) as u32;
    let status = match battery.status.as_deref() {
        Some("Discharging") => "Discharging",
        Some("Charging") => "Charging",
        Some("Full") | Some("Charged") => "Charged",
        _ => "Unknown",
    };
    format!("{}% [{}]", pct, status)
}
