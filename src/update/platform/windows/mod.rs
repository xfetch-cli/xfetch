//! Windows self-update policy.

mod cargo;
mod target;
mod winget;

pub(crate) use cargo::{cargo_failure, cargo_spawn_failure};
pub(crate) use target::{binary_name, release_target};
pub(crate) use winget::run_winget_update;
