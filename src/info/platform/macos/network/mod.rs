//! Network probing on macOS.
//!
//! `get_local_ip_info` in `crate::info::system` picks the first non-loopback
//! IPv4 address in HashMap order, which on macOS tends to surface virtual
//! adapters (utun from VPNs, tunnel/bridge interfaces, Tailscale) instead of
//! the physical interface (en0/en1). This module prefers a physical interface
//! and only falls back to the generic behavior when every address is virtual.

mod probe;

pub use probe::get_local_ip_info;

#[cfg(test)]
use probe::is_virtual;

#[cfg(test)]
mod tests;
