use crate::config::ModuleConfig;
use std::collections::HashSet;

pub(crate) fn collect_module_keys(modules: &[ModuleConfig]) -> HashSet<String> {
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
pub(crate) fn needs_system(keys: &HashSet<String>) -> bool {
    keys.contains("cpu")
        || keys.contains("memory")
        || keys.contains("swap")
        || keys.contains("cgroup")
        || needs_cpu_details(keys)
}

/// Whether any extended CPU detail key is requested.
fn needs_cpu_details(keys: &HashSet<String>) -> bool {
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
pub(crate) fn needs_disks(keys: &HashSet<String>) -> bool {
    keys.contains("disk")
        || keys.contains("disk:health")
        || keys.contains("disk:io")
        || keys.contains("disk:inodes")
        || keys.contains("disk:partitions")
}

pub(crate) fn needs_network_snapshot(keys: &HashSet<String>) -> bool {
    keys.contains("interfaces:link")
        || keys.contains("neighbors")
        || keys.contains("dns")
        || keys.contains("wifi")
}

pub(crate) fn needs_network(keys: &HashSet<String>) -> bool {
    needs_network_snapshot(keys)
        || keys.contains("local_ip")
        || keys.contains("local_ip:v6")
        || keys.contains("interfaces")
}

pub(crate) fn needs_any_packages(keys: &HashSet<String>) -> bool {
    keys.contains("packages") || keys.iter().any(|k| k.starts_with("packages:"))
}
