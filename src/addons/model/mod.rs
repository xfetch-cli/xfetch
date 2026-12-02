//! Addon identity, installed metadata and configuration snippets.

mod entry;
mod kind;
mod snippet;

pub use entry::AddonEntry;
pub use kind::AddonKind;
#[allow(unused_imports)]
pub use kind::AddonRuntime;
#[allow(unused_imports)]
pub use snippet::config_snippet;

#[cfg(test)]
pub(crate) use entry::is_enabled;

#[cfg(test)]
mod tests;
