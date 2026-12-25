use sinf::system::System;
use std::collections::HashSet;

use crate::info::extra::{self, CpuExtras};

pub(super) struct CpuPart {
    pub temperature: String,
    pub power: String,
    pub vendor: String,
    pub microcode: String,
    pub topology: String,
    pub caches: String,
    pub virtualization: String,
    pub cgroup: String,
}

pub(super) fn collect(needed: &HashSet<String>, sys: Option<&System>) -> CpuPart {
    // Extended probes are opt-in: only run the extra sinf calls when the
    // corresponding module is present in the config.
    let cpu_extras = if extra::cpu_needed(needed) {
        sys.map(|sys| extra::cpu_probe(sys, needed))
            .unwrap_or_else(|| CpuExtras::unavailable(needed))
    } else {
        CpuExtras::default()
    };
    let temperature = cpu_extras.temperature.clone();
    let power = cpu_extras.power.clone();
    let virtualization = if needed.contains("virtualization") {
        extra::virtualization_info()
    } else {
        String::new()
    };
    let cgroup = if needed.contains("cgroup") {
        extra::cgroup_info(sys)
    } else {
        String::new()
    };
    CpuPart {
        temperature,
        power,
        vendor: cpu_extras.vendor,
        microcode: cpu_extras.microcode,
        topology: cpu_extras.topology,
        caches: cpu_extras.caches,
        virtualization,
        cgroup,
    }
}
