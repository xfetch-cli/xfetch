use super::*;

// Windows live modules exclude battery.
#[test]
fn test_windows_live_modules_exclude_battery() {
    assert!(
        !LIVE_MODULES.contains(&"battery"),
        "battery is heavy on Windows and must be opt-in"
    );
}
