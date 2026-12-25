use sinf::network::{Networks, WirelessInfo};

pub fn get_wifi_info(networks: &Networks) -> String {
    let mut hidden = None;
    for (name, data) in networks {
        if let Some(info) = data.wireless() {
            let line = format_wireless(&name.to_string_lossy(), &info);
            if info.ssid.as_deref().is_some_and(|ssid| !ssid.is_empty()) {
                return line;
            }
            hidden.get_or_insert(line);
        }
    }
    hidden.unwrap_or_else(|| "N/A".to_string())
}

pub(super) fn format_wireless(name: &str, info: &WirelessInfo) -> String {
    let mut parts = Vec::new();
    match info.ssid.as_deref() {
        Some(ssid) if !ssid.is_empty() => parts.push(sanitize_display(ssid)),
        _ => parts.push("hidden SSID".to_string()),
    }
    if let Some(signal) = info.signal_dbm {
        parts.push(format!("{signal} dBm"));
    }
    if let Some(frequency) = info.frequency_mhz {
        parts.push(format!("{frequency} MHz"));
    }
    format!("{}: {}", sanitize_display(name), parts.join(" · "))
}

/// SSIDs and interface names are attacker-controlled: strip control and
/// bidirectional-override characters before rendering them in a terminal.
pub(super) fn sanitize_display(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            let code = c as u32;
            if c.is_control() || matches!(code, 0x202A..=0x202E | 0x2066..=0x2069) {
                '?'
            } else {
                c
            }
        })
        .take(64)
        .collect()
}
