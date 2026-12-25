//! Windows implementations of the "software" probes (`get_shell_info`,
//! `get_desktop_info`). The cross-platform module `crate::info::software`
//! dispatches here on Windows; everything Windows-specific lives in this
//! folder.

mod probe;

pub use probe::{get_desktop_info, get_shell_info};

#[cfg(test)]
mod tests;
