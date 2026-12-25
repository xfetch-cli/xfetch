//! Hardware inventory summaries built from one `Hardware` snapshot.

mod displays;
mod firmware;
mod memory;
mod model;
mod pci;
mod probe;
mod storage;

#[allow(unused_imports)]
pub(crate) use model::HardwareReport;
pub(crate) use probe::{needed, probe};

#[cfg(test)]
mod tests;
