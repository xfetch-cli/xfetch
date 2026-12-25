//! Network probing on Windows.
//!
//! `get_local_ip_info` in `crate::info::system` picks the first non-loopback
//! IPv4 address in HashMap order, which on Windows tends to surface virtual
//! adapters (vEthernet/WSL, Hyper-V, Docker, VPN) instead of the real
//! physical interface. This module prefers a physical interface and only
//! falls back to the generic behavior when every address is virtual.

mod probe;

pub use probe::get_local_ip_info;

#[cfg(test)]
use probe::is_virtual;

#[cfg(test)]
mod tests;
