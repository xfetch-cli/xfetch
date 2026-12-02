use super::*;

// Is virtual.
#[test]
fn test_is_virtual() {
    assert!(is_virtual("docker0"));
    assert!(is_virtual("veth8f3a2b"));
    assert!(is_virtual("br-7e9a1c2d"));
    assert!(is_virtual("virbr0"));
    assert!(is_virtual("tun0"));
    assert!(is_virtual("tailscale0"));
    assert!(!is_virtual("enp2s0"));
    assert!(!is_virtual("wlp3s0"));
    assert!(!is_virtual("eth0"));
}
