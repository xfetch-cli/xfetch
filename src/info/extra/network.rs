//! Network link details and neighbour discovery.

use super::util::{human_bandwidth, join_limited, sanitize};
use sinf::network::{Neighbor, Networks};

pub(crate) fn links_probe(networks: Option<&Networks>) -> String {
    let Some(networks) = networks else {
        return "N/A".to_string();
    };
    let items: Vec<String> = networks
        .iter()
        .map(|(name, data)| format_link(&name.to_string_lossy(), data))
        .collect();
    if items.is_empty() {
        "N/A".to_string()
    } else {
        join_limited(items, 4)
    }
}

fn format_link(name: &str, data: &sinf::network::NetworkData) -> String {
    let mut parts = vec![
        sanitize(name),
        format!("state {}", data.operational_state()),
    ];
    if let Some(duplex) = data.duplex() {
        parts.push(format!("duplex {}", duplex));
    }
    if let Some(carrier) = data.carrier() {
        parts.push(format!("carrier {}", if carrier { "on" } else { "off" }));
    }
    if let Some(speed) = link_speed(data) {
        parts.push(human_bandwidth(speed));
    }
    if let Some(changes) = data.carrier_changes() {
        parts.push(format!("{changes} carrier changes"));
    }
    let drops = data.rx_dropped() + data.tx_dropped();
    if drops > 0 {
        parts.push(format!("{drops} drops"));
    }
    let errors = data.errors_on_received() + data.errors_on_transmitted();
    if errors > 0 {
        parts.push(format!("{errors} errors"));
    }
    parts.join(" · ")
}

fn link_speed(data: &sinf::network::NetworkData) -> Option<u64> {
    match (data.receive_link_speed(), data.transmit_link_speed()) {
        (Some(rx), Some(tx)) if rx == tx => Some(rx),
        (Some(rx), _) => Some(rx),
        (_, Some(tx)) => Some(tx),
        _ => None,
    }
}

pub(crate) fn neighbors_probe(networks: Option<&Networks>) -> String {
    let Some(networks) = networks else {
        return "N/A".to_string();
    };
    let neighbors: Vec<_> = networks
        .neighbors()
        .into_iter()
        .filter(|neighbor| !neighbor.ip.is_multicast())
        .collect();
    if neighbors.is_empty() {
        return "N/A".to_string();
    }
    let items = neighbors.iter().map(format_neighbor).collect();
    join_limited(items, 6)
}

fn format_neighbor(neighbor: &Neighbor) -> String {
    let mut parts = vec![sanitize(&neighbor.ip.to_string())];
    if let Some(mac) = &neighbor.mac_address {
        parts.push(sanitize(&mac.to_string()));
    }
    if let Some(interface) = &neighbor.interface {
        parts.push(sanitize(interface));
    }
    parts.push(sanitize(&neighbor.state.to_string()));
    if neighbor.is_router {
        parts.push("router".to_string());
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use sinf::network::{LinkDuplex, MacAddr, NeighborState};
    use std::net::IpAddr;

    #[test]
    fn formats_neighbor() {
        let neighbor = Neighbor {
            ip: "192.168.1.1".parse::<IpAddr>().unwrap(),
            mac_address: Some(MacAddr([0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff])),
            interface: Some("eth0".to_string()),
            state: NeighborState::Reachable,
            is_router: true,
        };
        assert_eq!(
            format_neighbor(&neighbor),
            "192.168.1.1 aa:bb:cc:dd:ee:ff eth0 reachable router"
        );
    }

    #[test]
    fn formats_speed_and_duplex() {
        assert_eq!(LinkDuplex::Full.to_string(), "full");
        assert_eq!(human_bandwidth(1_000_000_000), "1.0 Gb/s");
    }
}
