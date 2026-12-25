use super::super::util::{cache_size, join_limited, sanitize};
use sinf::system::CpuDetails;

pub(super) fn format_topology(details: &CpuDetails) -> String {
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

pub(super) fn format_caches(details: &CpuDetails) -> String {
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
