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

// Wireless output includes SSID, signal and frequency.
#[test]
fn test_format_wireless() {
    let info = WirelessInfo {
        ssid: Some("HomeNet".to_string()),
        signal_dbm: Some(-52),
        link_quality: Some(70),
        frequency_mhz: Some(5180),
    };
    assert_eq!(
        format_wireless("wlan0", &info),
        "wlan0: HomeNet · -52 dBm · 5180 MHz"
    );
}

// Hidden SSID is labelled instead of rendered empty.
#[test]
fn test_format_wireless_hidden_ssid() {
    let info = WirelessInfo {
        ssid: None,
        signal_dbm: None,
        link_quality: None,
        frequency_mhz: None,
    };
    assert_eq!(format_wireless("wlan0", &info), "wlan0: hidden SSID");
}

// Control and bidi characters are sanitized.
#[test]
fn test_sanitize_display() {
    assert_eq!(sanitize_display("evil\x1b[31m"), "evil?[31m");
    assert_eq!(sanitize_display("a\u{202e}b"), "a?b");
    assert_eq!(sanitize_display("normal"), "normal");
}
