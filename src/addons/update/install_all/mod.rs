//! Install every addon advertised by the catalog.

mod dispatch;
mod flow;
mod install_entry;
mod job;
mod parallel;
mod prepare;
mod report;
mod retry;
mod source;

#[cfg(test)]
mod tests;

pub(super) use dispatch::install_one;
pub use flow::install_all;
