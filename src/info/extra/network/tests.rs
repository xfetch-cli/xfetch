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
