use super::*;

// Get os info.
#[test]
fn test_get_os_info() {
    let os = get_os_info();
    assert!(!os.is_empty(), "OS info should not be empty");
}

// Get kernel info.
#[test]
fn test_get_kernel_info() {
    let kernel = get_kernel_info();
    assert!(!kernel.is_empty(), "kernel info should not be empty");
}

// Get uptime info.
#[test]
fn test_get_uptime_info() {
    let uptime = get_uptime_info();
    assert!(
        uptime.contains("hour") || uptime.contains("min"),
        "uptime '{}' should contain hour or min",
        uptime
    );
}

// Parse public ip valid v4.
#[test]
fn test_parse_public_ip_valid_v4() {
    assert_eq!(
        parse_public_ip("203.0.113.42\n"),
        Some("203.0.113.42".parse().unwrap())
    );
}

// Parse public ip valid v6.
#[test]
fn test_parse_public_ip_valid_v6() {
    assert_eq!(
        parse_public_ip("  2001:db8::1  "),
        Some("2001:db8::1".parse().unwrap())
    );
}

// Parse public ip rejects html.
#[test]
fn test_parse_public_ip_rejects_html() {
    assert_eq!(parse_public_ip("<!DOCTYPE html><html>..."), None);
    assert_eq!(parse_public_ip("<html>203.0.113.42</html>"), None);
}

// Parse public ip rejects junk.
#[test]
fn test_parse_public_ip_rejects_junk() {
    assert_eq!(parse_public_ip(""), None);
    assert_eq!(parse_public_ip("   "), None);
    assert_eq!(parse_public_ip("not-an-ip"), None);
    assert_eq!(parse_public_ip("999.999.999.999"), None);
    assert_eq!(parse_public_ip("garbage\n203.0.113.42"), None);
    assert_eq!(parse_public_ip(&"1".repeat(46)), None);
}

// Parse public ip takes first line.
#[test]
fn test_parse_public_ip_takes_first_line() {
    assert_eq!(
        parse_public_ip("203.0.113.42\ngarbage"),
        Some("203.0.113.42".parse().unwrap())
    );
}
