//! Android battery naming.
//!
//! Android exposes the system battery as `battery` in `/sys/class/power_supply`
//! on many devices, alongside the desktop `BAT*` names.

use crate::info::platform::linux::battery;

const BATT_PREFIXES: [&str; 7] = [
    "BAT",
    "bat",
    "battery",
    "hidpp_battery",
    "ucsi_battery",
    "C22C",
    "ps-battery",
];

pub fn get_battery_info() -> String {
    battery::get_battery_info_with_prefixes(&BATT_PREFIXES)
}
