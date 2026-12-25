//! Shell detection on Windows.
//!
//! Environment variables are unreliable here: `PSModulePath` is a persistent
//! system/user variable that also exists in plain `cmd.exe` sessions, so the
//! generic env-based logic in `crate::info::software` cannot tell cmd from
//! PowerShell. The real shell is found by walking the parent process chain
//! and mapping the first known shell executable (terminal hosts such as
//! conhost/WindowsTerminal are skipped).

mod detect;
mod labels;

pub use detect::detect_shell_name;

#[cfg(test)]
use labels::{SHELL_NAMES, shell_label};

#[cfg(test)]
mod tests;
