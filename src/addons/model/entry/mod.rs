//! Installed addon entry model and enablement checks.

mod enabled;
mod load;
mod model;

pub(crate) use enabled::is_enabled;
pub use model::AddonEntry;
