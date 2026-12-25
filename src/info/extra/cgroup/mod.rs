//! Cgroup details for the current process via sinf.

mod probe;
mod render;

pub(crate) use probe::probe;

#[cfg(test)]
use render::{format_details, format_pressure};
#[cfg(test)]
use sinf::system::{CGroupDetails, MemoryPressure, Pressure};

#[cfg(test)]
mod tests;
