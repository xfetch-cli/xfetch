mod allowed;
mod config;
mod filter;
mod report;

pub(crate) use allowed::args_allowed;
pub(crate) use filter::{is_hidden, matches_hidden};
pub(crate) use report::run;

#[cfg(test)]
mod tests;
