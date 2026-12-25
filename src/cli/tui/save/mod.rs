//! JSONC persistence for the TUI.

mod apply;
mod edit;
mod insert;
mod segments;
mod values;

#[cfg(test)]
mod tests;

pub(crate) use apply::save;
