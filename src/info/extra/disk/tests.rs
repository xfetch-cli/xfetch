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
