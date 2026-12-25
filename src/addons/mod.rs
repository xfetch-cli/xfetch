//! Shared addon metadata and user-facing guidance.
//!
//! Plugins, effects, extensions, commands and layers use different directories
//! and binary prefixes, but they share the same guest manifest format and the
//! same install/list/info workflow. This module keeps the cross-cutting
//! pieces in one place so the addon families stay consistent.

pub mod catalog;
pub mod install;
pub mod model;
pub mod prebuilt;
pub mod receipt;
pub mod report;
pub mod runtime;
pub mod update;
