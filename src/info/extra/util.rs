//! Small pure helpers shared by the extended sinf probes.

const MAX_ITEMS: usize = 6;
const MAX_TEXT: usize = 256;

/// Bounds count and joins list entries with a stable separator.
pub(crate) fn join_limited(items: Vec<String>, max: usize) -> String {
    let limit = max.min(MAX_ITEMS);
    let total = items.len();
    let mut joined = items
        .into_iter()
        .take(limit)
        .collect::<Vec<_>>()
        .join(" · ");
    if total > limit {
        if !joined.is_empty() {
            joined.push_str(" · ");
        }
        joined.push_str(&format!("+{} more", total - limit));
    }
    joined
}

/// Strips control and bidi-override characters and caps display text.
pub(crate) fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            let code = ch as u32;
            if ch.is_control() || matches!(code, 0x202A..=0x202E | 0x2066..=0x2069) {
                '?'
            } else {
                ch
            }
        })
        .take(MAX_TEXT)
        .collect()
}

pub(crate) fn human_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const TIB: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
    let value = bytes as f64;
    if value >= TIB {
        format!("{:.2} TiB", value / TIB)
    } else if value >= GIB {
        format!("{:.2} GiB", value / GIB)
    } else if value >= MIB {
        format!("{:.1} MiB", value / MIB)
    } else if value >= KIB {
        format!("{:.1} KiB", value / KIB)
    } else {
        format!("{bytes} B")
    }
}

pub(crate) fn cache_size(bytes: u64) -> String {
    let mib = 1024.0 * 1024.0;
    if bytes >= 1024 * 1024 {
        let value = bytes as f64 / mib;
        if value >= 10.0 {
            format!("{value:.0} MiB")
        } else {
            format!("{value:.2} MiB")
        }
    } else {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    }
}

pub(crate) fn human_bandwidth(bits_per_second: u64) -> String {
    const MBIT: f64 = 1_000_000.0;
    const GBIT: f64 = 1_000_000_000.0;
    let value = bits_per_second as f64;
    if value >= GBIT {
        format!("{:.1} Gb/s", value / GBIT)
    } else if value >= MBIT {
        format!("{:.0} Mb/s", value / MBIT)
    } else {
        format!("{bits_per_second} b/s")
    }
}

pub(crate) fn opt(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(sanitize)
}
