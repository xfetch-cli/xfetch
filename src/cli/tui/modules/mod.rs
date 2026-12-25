//! Core module plan shared by preview and save.
//!
//! The working tree keeps plugins and extension-added entries intact. Core
//! entries are toggled for the preview; plugin modules stay in the saved
//! config and are filtered out of the preview unless addon execution is on.

mod edit;
mod keys;
mod plan;
mod row;
mod tree;

#[allow(unused_imports)]
pub(crate) use keys::{flatten, is_core_key};
pub(crate) use plan::ModulePlan;
pub(crate) use row::ModuleRow;

#[cfg(test)]
mod tests;
