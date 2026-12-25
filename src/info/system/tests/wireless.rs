use super::super::*;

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
