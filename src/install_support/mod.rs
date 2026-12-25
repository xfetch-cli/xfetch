//! Shared safety helpers for remote plugin/effect/extension installs.
//!
//! User-controlled names feed into temporary clone paths and user-controlled
//! repositories feed into `git clone`. Both are validated here so the three
//! installers cannot diverge: names may not escape the temp directory and
//! repositories may not be parsed as git options.

mod dirs;
mod git;
mod naming;
mod source;
mod validate;

#[cfg(test)]
mod tests;

pub use dirs::{find_local_source_dir, find_remote_source_dir, temp_work_dir};
pub use git::clone_repository;
pub use naming::{has_path_separator, is_url, name_from_wasm_file};
pub use source::install_guest_source;
#[allow(unused_imports)]
pub use validate::validate_reference;
pub use validate::{validate_guest_name, validate_repo};
