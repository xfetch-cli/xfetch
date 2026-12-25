//! Per-module presentation overrides edited by the TUI.

mod field;
mod merge;
mod state;

#[cfg(test)]
mod tests;

#[cfg(test)]
use crate::config::Config;

pub(crate) use field::StyleField;
pub(crate) use state::ModuleStyleState;
