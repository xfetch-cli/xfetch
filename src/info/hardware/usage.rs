use sinf::disk::{DiskIo, Disks, InodeUsage};

use crate::info::b_to_gib;

/// Lifetime I/O counters of the first disk (since boot or device reset).
pub fn get_disk_io(disks: &Disks) -> String {
    disks
        .iter()
        .find_map(|disk| disk.io())
        .map(|io| format_disk_io(&io))
        .unwrap_or_else(|| "N/A".to_string())
}

pub(super) fn format_disk_io(io: &DiskIo) -> String {
    format!(
        "{} read / {} written",
        format_bytes(io.read_bytes),
        format_bytes(io.write_bytes)
    )
}

fn format_bytes(bytes: u64) -> String {
    format!("{:.2} GiB", b_to_gib(bytes))
}

/// Inode usage of the first disk.
pub fn get_disk_inodes(disks: &Disks) -> String {
    disks
        .iter()
        .find_map(|disk| disk.inodes().filter(|usage| usage.total > 0))
        .map(|usage| format_inodes(&usage))
        .unwrap_or_else(|| "N/A".to_string())
}

pub(super) fn format_inodes(usage: &InodeUsage) -> String {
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

pub(super) fn format_count(value: u64) -> String {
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
