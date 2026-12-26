//! Hardware inventory summaries built from one `Hardware` snapshot.

mod displays;
mod firmware;
mod memory;
mod model;
mod pci;
mod probe;
mod refresh;
mod storage;

#[allow(unused_imports)]
pub(crate) use model::HardwareReport;
pub(crate) use probe::probe;
pub(crate) use refresh::{needed, refresh_kind};

#[cfg(test)]
mod tests;
