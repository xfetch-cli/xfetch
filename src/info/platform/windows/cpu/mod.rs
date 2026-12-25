//! Native Windows CPU probe.
//!
//! sinf's CPU refresh opens PDH counters for every logical processor
//! (`\Processor(n)\% Idle Time`) even when only the brand and frequency are
//! read, which costs ~270 ms per fetch on a 16-thread machine. xfetch only
//! renders brand, logical count and current clock, so those values are read
//! directly from the Win32 API (registry + `CallNtPowerInformation`) in under
//! a millisecond.

mod clock;
mod probe;
mod registry;

pub use probe::get_cpu_info;

#[cfg(test)]
use registry::{BRAND_VALUE, CPU_KEY, reg_string};

#[cfg(test)]
mod tests;
