//! Partition details from the shared `Disks` snapshot.

use super::util::{human_bytes, join_limited, sanitize};
use sinf::disk::{Disks, Partition};

pub(crate) fn probe(disks: Option<&Disks>) -> String {
    let Some(disks) = disks else {
        return "N/A".to_string();
    };
    let partitions = disks.partitions();
    if partitions.is_empty() {
        return "N/A".to_string();
    }
    let items = partitions.iter().map(format_partition).collect();
    join_limited(items, 6)
}

fn format_partition(partition: &Partition) -> String {
    let mut parts = vec![sanitize(&partition.name), human_bytes(partition.size_bytes)];
    if let Some(mount) = &partition.mount_point {
        parts.push(format!(
            "mounted at {}",
            sanitize(&mount.display().to_string())
        ));
    }
    if let Some(fs) = partition.file_system.as_deref() {
        parts.push(sanitize(fs));
    }
    if partition.read_only {
        parts.push("ro".to_string());
    }
    if !partition.mount_options.is_empty() {
        parts.push(sanitize(&partition.mount_options.join(",")));
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests;
