use sysinfo::{Disks, System};

pub fn get_cpu_info(sys: &System) -> String {
    // sysinfo's CPU refresh opens a PDH query with one counter per logical
    // processor (~270 ms) even when CPU usage is never read; the Windows
    // probe reads brand/count/clock natively instead (see
    // `platform/windows/cpu.rs`). Other platforms keep the sysinfo path.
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

pub fn get_memory_info(sys: &System) -> String {
    format_memory(sys.total_memory(), sys.used_memory())
}

#[cfg(all(target_os = "linux", feature = "sinf-memory"))]
pub(super) fn sinf_memory_bytes() -> Option<(u64, u64)> {
    let mut system = sinf::system::System::new().ok()?;
    system.refresh_memory_specifics(sinf::system::MemoryRefreshKind::nothing().with_ram());
    let total = system.total_memory();
    let used = total.checked_sub(system.available_memory())?;
    (total > 0).then_some((total, used))
}

pub(super) fn format_memory(total: u64, used: u64) -> String {
    let total = super::b_to_gib(total);
    let used = super::b_to_gib(used);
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

#[cfg(test)]
mod tests;
