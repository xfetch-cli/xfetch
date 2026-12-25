use sinf::{disk::Disks, hardware::Hardware, network::Networks, system::System};
use std::collections::HashSet;
use std::thread;

use crate::info::types::{needs_disks, needs_network, needs_system, system_refresh_kind};

pub(super) struct Snapshot {
    pub sys: Option<System>,
    pub disks: Option<Disks>,
    pub networks: Option<Networks>,
    pub hardware: Option<Hardware>,
}

pub(super) fn snapshot(needed: &HashSet<String>, hardware_needed: bool) -> Snapshot {
    // The three sinf containers are independent: initialize them
    // concurrently instead of serially. Only CPU/memory/swap need a
    // `System` instance, and only those resources: `new_all() +
    // refresh_all()` also walks every process, which xfetch never reads
    // (measured ~40x slower on WSL).
    let (sys, disks, networks, hardware) = thread::scope(|s| {
        let sys_h = needs_system(needed)
            .then(|| s.spawn(|| System::new_with_specifics(system_refresh_kind())));
        let disks_h = needs_disks(needed).then(|| s.spawn(Disks::new_with_refreshed_list));
        let networks_h = needs_network(needed).then(|| s.spawn(Networks::new_with_refreshed_list));
        let hardware_h = hardware_needed.then(|| s.spawn(Hardware::new));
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
