//! Addon families, artifact naming and runtime identity.

mod artifacts;
mod family;
mod naming;
mod runtime;

pub use family::AddonKind;
pub use runtime::AddonRuntime;
pub(super) use runtime::fallback_kind;
