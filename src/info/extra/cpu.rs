//! Extended CPU details from one `System::cpu_details()` call.

use super::util::{cache_size, join_limited, opt, sanitize};
use sinf::system::{CpuDetails, System};
use std::collections::HashSet;

#[derive(Debug, Default)]
pub(crate) struct CpuExtras {
    pub temperature: String,
    pub power: String,
    pub vendor: String,
    pub microcode: String,
    pub topology: String,
    pub caches: String,
}

impl CpuExtras {
    pub(crate) fn unavailable(keys: &HashSet<String>) -> Self {
        let field = |key: &str| {
            if keys.contains(key) {
                "N/A".to_string()
            } else {
                String::new()
            }
        };
        Self {
            temperature: field("cpu:temp"),
            power: field("cpu:power"),
            vendor: field("cpu:vendor"),
            microcode: field("cpu:microcode"),
            topology: field("cpu:topology"),
            caches: field("cpu:caches"),
        }
    }
}

pub(crate) fn needed(keys: &HashSet<String>) -> bool {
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

pub(crate) fn probe(sys: &System, keys: &HashSet<String>) -> CpuExtras {
    let details = sys.cpu_details();
    CpuExtras {
        temperature: if keys.contains("cpu:temp") {
            format_temperature(&details)
        } else {
            String::new()
        },
        power: if keys.contains("cpu:power") {
            format_power(&details)
        } else {
            String::new()
        },
        vendor: if keys.contains("cpu:vendor") {
            format_vendor(&details)
        } else {
            String::new()
        },
        microcode: if keys.contains("cpu:microcode") {
            format_microcode(&details)
        } else {
            String::new()
        },
        topology: if keys.contains("cpu:topology") {
            format_topology(&details)
        } else {
            String::new()
        },
        caches: if keys.contains("cpu:caches") {
            format_caches(&details)
        } else {
            String::new()
        },
    }
}

fn format_temperature(details: &CpuDetails) -> String {
    details
        .temperature_celsius
        .filter(|value| value.is_finite())
        .map(|value| format!("{value:.1} °C"))
        .unwrap_or_else(|| "N/A".to_string())
}

fn format_power(details: &CpuDetails) -> String {
    details
        .power_watts
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(|value| format!("{value:.1} W"))
        .unwrap_or_else(|| "N/A".to_string())
}

fn format_vendor(details: &CpuDetails) -> String {
    let Some(vendor) = opt(details.vendor_id.as_deref()) else {
        return "N/A".to_string();
    };
    let mut parts = vec![vendor];
    let mut ids = Vec::new();
    if let Some(family) = details.family {
        ids.push(format!("family {family}"));
    }
    if let Some(model) = details.model {
        ids.push(format!("model {model}"));
    }
    if let Some(stepping) = details.stepping {
        ids.push(format!("stepping {stepping}"));
    }
    if !ids.is_empty() {
        parts.push(format!("({})", ids.join(", ")));
    }
    parts.join(" ")
}

fn format_microcode(details: &CpuDetails) -> String {
    opt(details.microcode.as_deref()).unwrap_or_else(|| "N/A".to_string())
}

fn format_topology(details: &CpuDetails) -> String {
    let sockets = details.sockets.len();
    let cores: usize = details
        .sockets
        .iter()
        .map(|socket| socket.cores.len())
        .sum();
    let threads: usize = if details.per_cpu.is_empty() {
        details
            .sockets
            .iter()
            .flat_map(|socket| &socket.cores)
            .map(|core| core.cpus.len())
            .sum()
    } else {
        details.per_cpu.len()
    };
    if sockets == 0 && cores == 0 && threads == 0 {
        return "N/A".to_string();
    }
    format!("{sockets} sockets, {cores} cores, {threads} threads")
}

fn format_caches(details: &CpuDetails) -> String {
    let mut seen = std::collections::HashSet::new();
    let mut items = Vec::new();
    for cache in details.caches.iter().filter(|cache| cache.size_bytes > 0) {
        let kind = sanitize(&cache.kind);
        if !seen.insert((cache.level, kind.clone(), cache.size_bytes)) {
            continue;
        }
        items.push(format!(
            "L{} {} {}",
            cache.level,
            kind,
            cache_size(cache.size_bytes)
        ));
    }
    if items.is_empty() {
        "N/A".to_string()
    } else {
        join_limited(items, 6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sinf::system::{CpuCache, CpuCore, CpuSocket, CpuState};

    fn sample_details() -> CpuDetails {
        CpuDetails {
            sockets: vec![CpuSocket {
                id: 0,
                cores: vec![CpuCore {
                    id: 0,
                    cpus: vec![0, 1],
                }],
            }],
            per_cpu: vec![CpuState::default(), CpuState::default()],
            caches: vec![CpuCache {
                level: 1,
                kind: "Data".to_string(),
                size_bytes: 48 * 1024,
                shared_cpus: vec![0],
            }],
            vendor_id: Some("GenuineIntel".to_string()),
            family: Some(6),
            model: Some(158),
            stepping: Some(13),
            microcode: Some("0xf8".to_string()),
            ..CpuDetails::default()
        }
    }

    #[test]
    fn formats_cpu_identity_and_topology() {
        let details = sample_details();
        assert_eq!(
            format_vendor(&details),
            "GenuineIntel (family 6, model 158, stepping 13)"
        );
        assert_eq!(format_microcode(&details), "0xf8");
        assert_eq!(format_topology(&details), "1 sockets, 1 cores, 2 threads");
        assert_eq!(format_caches(&details), "L1 Data 48 KiB");
    }

    #[test]
    fn formats_empty_cpu_details() {
        let empty = CpuDetails::default();
        assert_eq!(format_vendor(&empty), "N/A");
        assert_eq!(format_microcode(&empty), "N/A");
        assert_eq!(format_topology(&empty), "N/A");
        assert_eq!(format_caches(&empty), "N/A");
        assert_eq!(format_temperature(&empty), "N/A");
        assert_eq!(format_power(&empty), "N/A");
    }
}
