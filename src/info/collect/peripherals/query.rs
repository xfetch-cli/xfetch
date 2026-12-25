use sinf::disk::Disks;
use sinf::network::Networks;
use std::collections::HashSet;

pub(super) use crate::info::hardware::{get_disk_health, get_disk_inodes, get_disk_io};
pub(super) use crate::info::system::{get_dns_info, get_wifi_info};

pub(super) fn disk_value(
    needed: &HashSet<String>,
    key: &str,
    disks: Option<&Disks>,
    read: fn(&Disks) -> String,
) -> String {
    if needed.contains(key) {
        disks.map(read).unwrap_or_else(|| "N/A".to_string())
    } else {
        String::new()
    }
}

pub(super) fn network_value(
    needed: &HashSet<String>,
    key: &str,
    networks: Option<&Networks>,
    read: fn(&Networks) -> String,
) -> String {
    if needed.contains(key) {
        networks.map(read).unwrap_or_else(|| "N/A".to_string())
    } else {
        String::new()
    }
}
