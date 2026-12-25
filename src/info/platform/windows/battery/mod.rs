mod probe;

pub use probe::get_battery_info;

#[cfg(test)]
use crate::info::platform::shared::NA;
#[cfg(test)]
use probe::{AC_OFFLINE, AC_ONLINE, BATTERY_FLAG_CHARGING, battery_label};

#[cfg(test)]
mod tests;
