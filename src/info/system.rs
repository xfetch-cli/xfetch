use sinf::network::{Networks, WirelessInfo};
use sinf::system::System;
use std::net::IpAddr;
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;
use ureq::Agent;

const PUBLIC_IP_HOSTS: [&str; 3] = ["ifconfig.me", "api.ipify.org", "icanhazip.com"];

pub fn get_os_info() -> String {
    let name = System::name().unwrap_or_else(|_| super::unknown());
    let version = System::os_version().unwrap_or_default();
    let arch = std::env::consts::ARCH;
    if version.is_empty() {
        format!("{} {}", name, arch)
    } else {
        format!("{} {} {}", name, version, arch)
    }
}

pub fn get_kernel_info() -> String {
    System::kernel_version().unwrap_or_else(|_| super::unknown())
}

pub fn get_host_name() -> String {
    System::host_name().unwrap_or_else(|_| super::unknown())
}

pub fn get_uptime_info() -> String {
    let uptime = System::uptime().unwrap_or(0);
    let hours = uptime / 3600;
    let mins = (uptime % 3600) / 60;
    let hour_label = if hours == 1 { "hour" } else { "hours" };
    let min_label = if mins == 1 { "min" } else { "mins" };
    format!("{} {}, {} {}", hours, hour_label, mins, min_label)
}

/// First non-loopback IPv4 address. Each platform folder implements the probe
/// (`platform/linux/network.rs`, `platform/macos/network.rs`,
/// `platform/windows/network.rs`) so virtual adapters are skipped when a
/// physical interface exists; `platform` re-exports the active one.
pub fn get_local_ip_info(networks: &Networks) -> String {
    crate::info::platform::get_local_ip_info(networks)
}

pub fn get_ipv6_info(networks: &Networks) -> String {
    for (_name, data) in networks {
        for ip in data.ip_networks() {
            if let std::net::IpAddr::V6(ipv6) = ip.addr
                && !ipv6.is_loopback()
            {
                return ipv6.to_string();
            }
        }
    }
    "N/A".to_string()
}

/// Shared HTTPS agent: one TLS client for all hosts/threads.
/// No redirects: the IP endpoints serve the address directly, and a
/// redirect to plaintext HTTP would silently downgrade the request.
static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    let config = Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(3)))
        .timeout_per_read(Some(Duration::from_secs(5)))
        .max_redirects(0)
        .build();
    config.into()
});

/// Validates the response body is a real IP address. Stricter than the old
/// `contains('<')` heuristic: HTML error pages, empty bodies and arbitrary
/// text are all rejected instead of being surfaced as the public IP.
fn parse_public_ip(body: &str) -> Option<IpAddr> {
    let candidate = body.trim().lines().next()?.trim();
    if candidate.is_empty() || candidate.len() > 45 {
        return None;
    }
    candidate.parse::<IpAddr>().ok()
}

fn fetch_public_ip_from(host: &str) -> Option<String> {
    // Cap the body at 64 bytes: a public IP is at most 45 chars.
    let mut response = AGENT.get(&format!("https://{host}/")).call().ok()?;
    let body = response
        .body_mut()
        .with_config()
        .limit(64)
        .read_to_string()
        .ok()?;
    parse_public_ip(&body).map(|ip| ip.to_string())
}

pub fn get_public_ip_info(enabled: bool) -> String {
    if !enabled {
        return "N/A".to_string();
    }
    // All hosts in parallel: offline systems used to pay 3 s per host
    // sequentially (up to 9 s), now the timeout applies once.
    let ip = thread::scope(|s| {
        let handles: Vec<_> = PUBLIC_IP_HOSTS
            .iter()
            .map(|host| s.spawn(move || fetch_public_ip_from(host)))
            .collect();
        handles.into_iter().find_map(|h| h.join().ok().flatten())
    });
    ip.unwrap_or_else(|| "N/A".to_string())
}

fn is_link_local(ipv6: &std::net::Ipv6Addr) -> bool {
    ipv6.octets()[0] == 0xfe && ipv6.octets()[1] == 0x80
}

pub fn get_network_interfaces_info(networks: &Networks) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (name, data) in networks {
        let raw_mac = data.mac_address();
        let mac = if raw_mac.0.iter().any(|&b| b != 0) {
            format!(
                "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                raw_mac.0[0], raw_mac.0[1], raw_mac.0[2], raw_mac.0[3], raw_mac.0[4], raw_mac.0[5]
            )
        } else {
            String::new()
        };
        let ips: Vec<String> = data
            .ip_networks()
            .iter()
            .filter(|ip| match ip.addr {
                std::net::IpAddr::V4(ipv4) => !ipv4.is_loopback(),
                std::net::IpAddr::V6(ipv6) => !ipv6.is_loopback() && !is_link_local(&ipv6),
            })
            .map(|ip| format!("{}/{}", ip.addr, ip.prefix))
            .collect();
        if !ips.is_empty() {
            let label = if mac.is_empty() {
                format!("{} {}", name.to_string_lossy(), ips.join(", "))
            } else {
                format!("{} [{}] {}", name.to_string_lossy(), mac, ips.join(", "))
            };
            parts.push(label);
        }
    }
    if parts.is_empty() {
        "N/A".to_string()
    } else {
        parts.join(" / ")
    }
}

pub fn get_dns_info(networks: &Networks) -> String {
    let servers = networks.dns_servers();
    if servers.is_empty() {
        "N/A".to_string()
    } else {
        servers
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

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

fn format_wireless(name: &str, info: &WirelessInfo) -> String {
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
fn sanitize_display(value: &str) -> String {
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

#[cfg(test)]
mod tests;
