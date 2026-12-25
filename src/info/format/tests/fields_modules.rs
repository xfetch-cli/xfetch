use super::super::*;

// Uptime fields.
#[test]
fn test_uptime_fields() {
    let f = uptime_fields("3 hours, 12 mins");
    assert_eq!(f.get("days").unwrap(), "0");
    assert_eq!(f.get("hours").unwrap(), "3");
    assert_eq!(f.get("mins").unwrap(), "12");
    let f = uptime_fields("26 hours, 3 mins");
    assert_eq!(f.get("days").unwrap(), "1");
    assert_eq!(f.get("hours").unwrap(), "2");
    let f = uptime_fields("1 hour, 1 min");
    assert_eq!(f.get("hours").unwrap(), "1");
    assert_eq!(f.get("mins").unwrap(), "1");
    assert!(uptime_fields("Unknown").is_empty());
}

// Battery fields.
#[test]
fn test_battery_fields() {
    let f = battery_fields("85% [Charging]");
    assert_eq!(f.get("percent").unwrap(), "85");
    assert_eq!(f.get("state").unwrap(), "Charging");
    let f = battery_fields("40% [Discharging]");
    assert_eq!(f.get("state").unwrap(), "Discharging");
    assert!(battery_fields("N/A").is_empty());
}

// Datetime fields.
#[test]
fn test_datetime_fields() {
    let f = datetime_fields("2026-08-20 12:34:56");
    assert_eq!(f.get("date").unwrap(), "2026-08-20");
    assert_eq!(f.get("time").unwrap(), "12:34:56");
    assert!(datetime_fields("Unknown").is_empty());
}
