//! Human-readable output for addon commands.

mod guidance;
mod info;
mod list;
mod model;
mod summary;

#[cfg(test)]
mod tests;

pub use guidance::print_install_guidance;
pub use info::print_info;
pub use list::print_list;
#[allow(unused_imports)]
pub use model::{ALREADY_INSTALLED, InstallReport, SkippedAddon};
pub use summary::print_install_summary;
