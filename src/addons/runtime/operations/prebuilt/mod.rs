//! Prebuilt resolution and installation through runtime providers.

mod external;
mod install;
mod resolve;

pub use external::PrebuiltExternal;
pub use install::prebuilt_install;
pub use resolve::prebuilt_resolve;
