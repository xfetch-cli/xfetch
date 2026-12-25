use super::super::util::{human_bandwidth, join_limited, sanitize};
use sinf::network::Networks;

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
