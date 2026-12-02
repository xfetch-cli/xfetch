use super::*;

// Battery label mapping.
#[test]
fn test_battery_label_mapping() {
    assert_eq!(battery_label(AC_OFFLINE, 0, 42), "Discharging");
    assert_eq!(battery_label(AC_ONLINE, 0, 100), "Charged");
    assert_eq!(
        battery_label(AC_ONLINE, BATTERY_FLAG_CHARGING, 80),
        "Charging"
    );
    assert_eq!(battery_label(AC_ONLINE, 0, 80), "Charging");
    assert_eq!(battery_label(255, 0, 80), "Unknown");
}

// Get battery info format.
#[test]
fn test_get_battery_info_format() {
    let battery = get_battery_info();
    assert!(battery.contains('%') || battery == NA);
}
