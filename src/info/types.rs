use super::extra::ExtraInfo;
use crate::config::ModuleConfig;
#[cfg(not(target_os = "windows"))]
use sinf::system::CpuRefreshKind;
use sinf::system::{MemoryRefreshKind, RefreshKind};
use std::collections::{HashMap, HashSet};

const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;

pub(crate) fn unknown() -> String {
    "Unknown".to_string()
}

pub(crate) fn b_to_gib(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_GIB
}

pub(super) fn collect_module_keys(modules: &[ModuleConfig]) -> HashSet<String> {
    let mut keys = HashSet::new();
    for module in modules {
        match module {
            ModuleConfig::Simple(key) => {
                keys.insert(key.clone());
            }
            ModuleConfig::Group {
                modules: children, ..
            } => {
                keys.extend(collect_module_keys(children));
            }
        }
    }
    keys
}

/// Whether a `System` instance is needed: CPU/memory/swap, extended CPU
/// details, cgroup details and virtualization all read from it or its
/// statics.
pub(super) fn needs_system(keys: &HashSet<String>) -> bool {
    keys.contains("cpu")
        || keys.contains("memory")
        || keys.contains("swap")
        || keys.contains("cgroup")
        || needs_cpu_details(keys)
}

/// Whether any extended CPU detail key is requested.
pub(super) fn needs_cpu_details(keys: &HashSet<String>) -> bool {
    [
        "cpu:temp",
        "cpu:power",
        "cpu:vendor",
        "cpu:microcode",
        "cpu:topology",
        "cpu:caches",
    ]
    .iter()
    .any(|key| keys.contains(*key))
}

/// Whether the disk container is needed. All `disk*` keys share one
/// `Disks` snapshot.
pub(super) fn needs_disks(keys: &HashSet<String>) -> bool {
    keys.contains("disk")
        || keys.contains("disk:health")
        || keys.contains("disk:io")
        || keys.contains("disk:inodes")
        || keys.contains("disk:partitions")
}

/// Refresh policy for the shared `System`. On Windows the CPU values are
/// probed natively (`platform/windows/cpu.rs`) and sinf's CPU refresh
/// opens PDH counters (~270 ms) whenever a `CpuRefreshKind` is requested,
/// even with all its flags off — so the CPU refresh is omitted entirely
/// there. Other platforms keep the full refresh.
pub(super) fn system_refresh_kind() -> RefreshKind {
    #[cfg(target_os = "windows")]
    {
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything())
    }
    #[cfg(not(target_os = "windows"))]
    {
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything())
    }
}

pub(super) fn needs_network(keys: &HashSet<String>) -> bool {
    keys.contains("local_ip")
        || keys.contains("local_ip:v6")
        || keys.contains("interfaces")
        || keys.contains("interfaces:link")
        || keys.contains("neighbors")
        || keys.contains("dns")
        || keys.contains("wifi")
}

pub(super) fn needs_any_packages(keys: &HashSet<String>) -> bool {
    keys.contains("packages") || keys.iter().any(|k| k.starts_with("packages:"))
}

pub struct Info {
    pub os: String,
    pub kernel: String,
    pub host_name: String,
    pub shell: String,
    pub terminal: String,
    pub cpu: String,
    pub cpu_temperature: String,
    pub cpu_power: String,
    pub gpu: Vec<String>,
    pub memory: String,
    pub swap: String,
    pub disks: Vec<String>,
    pub disk_health: String,
    pub disk_io: String,
    pub disk_inodes: String,
    pub battery: String,
    pub uptime: String,
    pub packages: String,
    pub packages_breakdown: Vec<(String, String)>,
    pub desktop: String,
    pub user: String,
    pub datetime: String,
    pub local_ip: String,
    pub local_ip_v6: String,
    pub public_ip: String,
    pub network_interfaces: String,
    pub dns_servers: String,
    pub wifi: String,
    pub plugin_info: HashMap<String, Vec<String>>,
    pub extra: ExtraInfo,
}
