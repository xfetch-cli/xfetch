//! Concurrent prebuilt installation for `install --all`.

mod entry;
mod parallel;
mod prepare;
mod retry;
mod run;
mod state;
mod summary;
mod worker;

pub use run::install_all;

#[cfg(test)]
pub(super) use parallel::run_parallel_jobs;
#[cfg(test)]
pub(super) use retry::is_transient_error;
