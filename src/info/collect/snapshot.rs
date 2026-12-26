use sinf::disk::{DiskRefreshKind, Disks};
use sinf::{hardware::Hardware, network::Networks, system::System};
use std::collections::HashSet;
use std::thread;

use crate::info::extra;
use crate::info::types::{
    needs_disks, needs_network, needs_network_snapshot, needs_system, system_refresh_kind,
};

pub(super) struct Snapshot {
    pub sys: Option<System>,
    pub disks: Option<Disks>,
    pub networks: Option<Networks>,
    pub hardware: Option<Hardware>,
}

fn disk_refresh_kind(needed: &HashSet<String>) -> DiskRefreshKind {
    #[cfg(target_os = "macos")]
    {
        let _ = needed;
        // sinf fast storage path: AvailableCapacity instead of ImportantUsage.
        DiskRefreshKind::nothing()
            .with_storage()
            .with_fast_storage()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let kind = DiskRefreshKind::nothing().with_storage();
        if needed.contains("disk:io") {
            kind.with_io_usage()
        } else {
            kind
        }
    }
}

pub(super) fn snapshot(needed: &HashSet<String>, hardware_needed: bool) -> Snapshot {
    // The sinf containers are independent: initialize them concurrently
    // instead of serially. Only CPU/memory/swap need a `System` instance, and
    // only those resources: `new_all() + refresh_all()` also walks every
    // process, which xfetch never reads (measured ~40x slower on WSL).
    let disk_kind = disk_refresh_kind(needed);
    let hardware_kind = extra::hardware_refresh_kind(needed);
    let (sys, disks, networks, hardware) = thread::scope(|s| {
        let sys_h = needs_system(needed)
            .then(|| s.spawn(|| System::new_with_specifics(system_refresh_kind())));
        let disks_h = needs_disks(needed)
            .then(|| s.spawn(move || Disks::new_with_refreshed_list_specifics(disk_kind)));
        let networks_h = needs_network(needed).then(|| {
            let full = needs_network_snapshot(needed);
            s.spawn(move || {
                if full {
                    Networks::new_with_refreshed_list()
                } else {
                    Networks::new_with_refreshed_addresses()
                }
            })
        });
        let hardware_h =
            hardware_needed.then(|| s.spawn(move || Hardware::new_with_specifics(hardware_kind)));
        (
            sys_h.and_then(|h| h.join().ok()).and_then(|r| r.ok()),
            disks_h.and_then(|h| h.join().ok()).and_then(|r| r.ok()),
            networks_h.and_then(|h| h.join().ok()).and_then(|r| r.ok()),
            hardware_h.and_then(|h| h.join().ok()).and_then(|r| r.ok()),
        )
    });
    Snapshot {
        sys,
        disks,
        networks,
        hardware,
    }
}
