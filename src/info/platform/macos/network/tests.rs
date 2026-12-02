use super::*;

// Is virtual.
#[test]
fn test_is_virtual() {
    assert!(is_virtual("utun4"));
    assert!(is_virtual("tun0"));
    assert!(is_virtual("bridge0"));
    assert!(is_virtual("awdl0"));
    assert!(is_virtual("ipsec0"));
    assert!(is_virtual("ppp0"));
    assert!(is_virtual("Tailscale"));
    assert!(!is_virtual("en0"));
    assert!(!is_virtual("en1"));
}
