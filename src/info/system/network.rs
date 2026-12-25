use sinf::network::Networks;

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
