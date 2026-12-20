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
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn formats_partition_details() {
        let partition = Partition {
            name: "nvme0n1p1".to_string(),
            device: PathBuf::from("/dev/nvme0n1p1"),
            parent: Some("nvme0n1".to_string()),
            number: Some(1),
            start_sector: Some(2048),
            size_bytes: 512 * 1024 * 1024 * 1024,
            read_only: false,
            mount_point: Some(PathBuf::from("/boot")),
            file_system: Some("vfat".to_string()),
            mount_options: vec!["rw".to_string(), "relatime".to_string()],
        };
        assert_eq!(
            format_partition(&partition),
            "nvme0n1p1 512.00 GiB mounted at /boot vfat rw,relatime"
        );
    }
}
