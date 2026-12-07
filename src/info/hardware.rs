use sinf::{
    disk::{DiskHealth, DiskIo, Disks, InodeUsage},
    system::System,
};

pub fn get_cpu_info(sys: &System) -> String {
    // sinf's CPU refresh opens a PDH query with one counter per logical
    // processor (~270 ms) even when CPU usage is never read; the Windows
    // probe reads brand/count/clock natively instead (see
    // `platform/windows/cpu.rs`). Other platforms keep the sinf path.
    #[cfg(target_os = "windows")]
    {
        let _ = sys;
        crate::info::platform::windows::cpu::get_cpu_info()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let cpus = sys.cpus();
        if cpus.is_empty() {
            return super::unknown();
        }
        let brand = cpus[0].brand();
        let freq = cpus[0].frequency();
        let cores = cpus.len();
        format!("{} ({}) @ {:.2} GHz", brand, cores, freq as f64 / 1000.0)
    }
}

/// Temperature and package power from one `cpu_details()` call, so users
/// asking for both modules do not pay the sysfs/hwmon probe twice.
pub fn get_cpu_details(sys: &System) -> (String, String) {
    #[cfg(target_os = "linux")]
    {
        let details = sys.cpu_details();
        let temperature = details
            .temperature_celsius
            .filter(|value| value.is_finite())
            .map(|value| format!("{value:.1} °C"))
            .unwrap_or_else(|| "N/A".to_string());
        let power = details
            .power_watts
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|value| format!("{value:.1} W"))
            .unwrap_or_else(|| "N/A".to_string());
        (temperature, power)
    }
    #[cfg(not(target_os = "linux"))]
    {
        // Windows exposes ACPI thermal zones only through sinf's `component`
        // feature (not enabled) and macOS returns no temperature; skip the
        // extra probe entirely.
        let _ = sys;
        ("N/A".to_string(), "N/A".to_string())
    }
}

pub fn get_memory_info(sys: &System) -> String {
    let total = super::b_to_gib(sys.total_memory());
    let used = super::b_to_gib(sys.used_memory());
    let percent = (used / total) * 100.0;
    format!("{:.2} GiB / {:.2} GiB ({:.0}%)", used, total, percent)
}

pub fn get_swap_info(sys: &System) -> String {
    let total = super::b_to_gib(sys.total_swap());
    let used = super::b_to_gib(sys.used_swap());
    if total == 0.0 {
        return "0 B / 0 B (0%)".to_string();
    }
    let percent = (used / total) * 100.0;
    format!("{:.2} GiB / {:.2} GiB ({:.0}%)", used, total, percent)
}

pub fn get_disk_info(disks: &Disks) -> Vec<String> {
    let mut disk_list = Vec::new();
    for disk in disks {
        let total = super::b_to_gib(disk.total_space());
        if total == 0.0 {
            continue;
        }
        let available = super::b_to_gib(disk.available_space());
        let used = total - available;
        let percent = (used / total) * 100.0;
        let fs = disk
            .file_system()
            .to_str()
            .map(|s| s.to_string())
            .unwrap_or_else(super::unknown);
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

fn format_disk_health(health: &DiskHealth) -> String {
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

/// Lifetime I/O counters of the first disk (since boot or device reset).
pub fn get_disk_io(disks: &Disks) -> String {
    disks
        .iter()
        .find_map(|disk| disk.io())
        .map(|io| format_disk_io(&io))
        .unwrap_or_else(|| "N/A".to_string())
}

fn format_disk_io(io: &DiskIo) -> String {
    format!(
        "{} read / {} written",
        format_bytes(io.read_bytes),
        format_bytes(io.write_bytes)
    )
}

fn format_bytes(bytes: u64) -> String {
    format!("{:.2} GiB", super::b_to_gib(bytes))
}

/// Inode usage of the first disk.
pub fn get_disk_inodes(disks: &Disks) -> String {
    disks
        .iter()
        .find_map(|disk| disk.inodes().filter(|usage| usage.total > 0))
        .map(|usage| format_inodes(&usage))
        .unwrap_or_else(|| "N/A".to_string())
}

fn format_inodes(usage: &InodeUsage) -> String {
    let percent = if usage.total == 0 {
        0.0
    } else {
        usage.used as f64 / usage.total as f64 * 100.0
    };
    format!(
        "{} / {} ({:.0}%)",
        format_count(usage.used),
        format_count(usage.total),
        percent
    )
}

fn format_count(value: u64) -> String {
    if value >= 1_000_000_000 {
        format!("{:.1}B", value as f64 / 1_000_000_000.0)
    } else if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.1}k", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests;
