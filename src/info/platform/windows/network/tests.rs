use super::*;

// Is virtual.
#[test]
fn test_is_virtual() {
    assert!(is_virtual("vEthernet (WSL (Hyper-V firewall))"));
    assert!(is_virtual("vEthernet (Default Switch)"));
    assert!(is_virtual("Loopback Pseudo-Interface"));
    assert!(is_virtual("Tailscale"));
    assert!(!is_virtual("Ethernet"));
    assert!(!is_virtual("Wi-Fi"));
}
