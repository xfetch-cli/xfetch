use std::collections::HashSet;

use crate::info::extra;

use super::super::snapshot::Snapshot;

pub(super) fn platform_extras(
    needed: &HashSet<String>,
    snap: &Snapshot,
) -> (String, String, String) {
    let disk_partitions = if needed.contains("disk:partitions") {
        extra::disk_partitions(snap.disks.as_ref())
    } else {
        String::new()
    };
    let interface_links = if needed.contains("interfaces:link") {
        extra::interface_links(snap.networks.as_ref())
    } else {
        String::new()
    };
    let neighbors = if needed.contains("neighbors") {
        extra::neighbors(snap.networks.as_ref())
    } else {
        String::new()
    };
    (disk_partitions, interface_links, neighbors)
}
