use super::super::util::{join_limited, sanitize};
use sinf::network::{Neighbor, Networks};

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

pub(super) fn format_neighbor(neighbor: &Neighbor) -> String {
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
