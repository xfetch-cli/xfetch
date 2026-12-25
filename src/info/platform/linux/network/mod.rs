//! Network probing on Linux.
//!
//! `get_local_ip_info` in `crate::info::system` picks the first non-loopback
//! IPv4 address in HashMap order, which on Linux tends to surface virtual
//! interfaces (docker0/veth, br-, tun/tap, Tailscale) instead of the physical
//! NIC. This module prefers a physical interface and only falls back to the
//! generic behavior when every address is virtual.

mod probe;

pub use probe::get_local_ip_info;

#[cfg(test)]
use probe::is_virtual;

#[cfg(test)]
mod tests;
