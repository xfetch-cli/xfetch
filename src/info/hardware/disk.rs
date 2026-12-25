use sinf::disk::{DiskHealth, Disks};

use crate::info::{b_to_gib, unknown};

pub fn get_disk_info(disks: &Disks) -> Vec<String> {
    let mut disk_list = Vec::new();
    for disk in disks {
        let total = b_to_gib(disk.total_space());
        if total == 0.0 {
            continue;
        }
        let available = b_to_gib(disk.available_space());
        let used = total - available;
        let percent = (used / total) * 100.0;
        let fs = disk
            .file_system()
            .to_str()
            .map(|s| s.to_string())
            .unwrap_or_else(unknown);
        disk_list.push(format!(
            "{:.2} GiB / {:.2} GiB ({:.0}%) - {}",
            used, total, percent, fs
        ));
    }
    disk_list
}

/// SMART health of the first disk. Only fields the platform/driver exposes
/// are shown, so virtual and network disks fall back to `N/A`.
pub fn get_disk_health(disks: &Disks) -> String {
    disks
        .iter()
        .find_map(|disk| disk.health())
        .map(|health| format_disk_health(&health))
        .unwrap_or_else(|| "N/A".to_string())
}

pub(super) fn format_disk_health(health: &DiskHealth) -> String {
    let mut parts = Vec::new();
    if let Some(healthy) = health.healthy {
        parts.push(if healthy { "Healthy" } else { "Unhealthy" }.to_string());
    }
    if let Some(value) = health.temperature_celsius.filter(|v| v.is_finite()) {
        parts.push(format!("{value:.1} °C"));
    }
    if let Some(value) = health.wear_level_percent.filter(|v| v.is_finite()) {
        parts.push(format!("{value:.0}% wear"));
    }
    if let Some(hours) = health.power_on_hours {
        parts.push(format!("{hours} h"));
    }
    if parts.is_empty() {
        "N/A".to_string()
    } else {
        parts.join(" · ")
    }
}
