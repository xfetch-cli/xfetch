//! Extended CPU details from one `System::cpu_details()` call.

mod identity;
mod model;
mod probe;
mod topology;

pub(crate) use model::CpuExtras;
pub(crate) use probe::{needed, probe};

#[cfg(test)]
use identity::{format_microcode, format_power, format_temperature, format_vendor};
#[cfg(test)]
use sinf::system::CpuDetails;
#[cfg(test)]
use topology::{format_caches, format_topology};

#[cfg(test)]
mod tests;
