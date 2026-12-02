//! Shared install-all, update and rollback flow for the three addon families.
//!
//! Native addons are still built from source. Update reads the install receipt
//! written by the installer, compares the recorded version with the catalog and
//! rebuilds from the original source. The previous artifact is copied to
//! `<binary>.bak` before replacement; a failed build leaves it untouched.

mod check;
mod install_all;
mod receipt_helpers;
mod rollback;
mod run;

#[allow(unused_imports)]
pub use check::UpdateCheck;
pub use check::check;
pub use install_all::install_all;
pub use rollback::rollback;
pub use run::{UpdateOptions, run};

#[cfg(test)]
pub(crate) use receipt_helpers::is_newer;
#[cfg(test)]
pub(crate) use rollback::backup_path;

#[cfg(test)]
mod tests;
