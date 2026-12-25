//! Platform-agnostic machinery shared by all OS implementations.
//!
//! This module holds the *mechanism* (command runner, package-check runner,
//! timeouts, helpers) but never the *commands* themselves — each OS keeps its
//! own probe tables in its own folder.

pub mod commands;
mod constants;
pub mod datetime;
pub mod gpu;
pub mod packages;

pub use constants::{NA, UNKNOWN_GPU};
