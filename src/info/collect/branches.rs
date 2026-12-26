use std::collections::HashSet;
use std::thread;

use crate::info::extra;

use super::cpu_extras::{self, CpuPart};
use super::peripherals::{self, Peripheral};
use super::snapshot::Snapshot;

pub(super) fn collect(
    needed: &HashSet<String>,
    snapshot: &Snapshot,
    hardware_needed: bool,
) -> (CpuPart, Peripheral) {
    let needs_branch = extra::cpu_needed(needed)
        || hardware_needed
        || needed.contains("virtualization")
        || needed.contains("cgroup");
    if crate::info::platform::supports_parallel_branches() && needs_branch {
        thread::scope(|scope| {
            let cpu = scope.spawn(|| cpu_extras::collect(needed, snapshot.sys.as_ref()));
            let peripherals = peripherals::collect(needed, snapshot, hardware_needed);
            let cpu = cpu
                .join()
                .unwrap_or_else(|err| std::panic::resume_unwind(err));
            (cpu, peripherals)
        })
    } else {
        (
            cpu_extras::collect(needed, snapshot.sys.as_ref()),
            peripherals::collect(needed, snapshot, hardware_needed),
        )
    }
}
