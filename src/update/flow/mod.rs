//! Update decision flow: version check, install-source routing and rollback.

mod api;
mod command;
mod confirm;
mod options;
mod rollback;
mod run;

#[allow(unused_imports)]
pub(crate) use api::api_base;
#[allow(unused_imports)]
pub(crate) use command::recommended_command;
pub(crate) use confirm::confirm;
pub use options::{UpdateOptions, UpdateOutcome};
pub use rollback::rollback;
pub use run::run;
