//! Installed-addon metadata used by `plugin/effects/extension update`.
//!
//! Native addons are built from source and have no embedded version, so the
//! installer records how they were installed in a sidecar receipt. The updater
//! uses that receipt to decide where to rebuild from and which version is
//! currently installed.

mod info;
mod model;
mod record;
mod store;

#[cfg(test)]
mod tests;

pub use info::RecordInfo;
#[allow(unused_imports)]
pub use model::{InstallMethod, InstallReceipt, SCHEMA_VERSION};
pub use record::record;
