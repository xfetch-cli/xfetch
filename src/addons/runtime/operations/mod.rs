//! Public runtime operations and provider operation routing.

mod confirm;
mod detect;
mod execute;
mod install;
mod name;
mod prebuilt;

pub use detect::{artifact_runtime, artifact_version, describe_artifact, is_guest_artifact};
pub use execute::execute;
pub use install::{download_install, install_file, install_source};
pub use name::name_from_path;
pub use prebuilt::{PrebuiltExternal, prebuilt_install, prebuilt_resolve};

#[cfg(test)]
pub(super) use name::fallback_name_from_path;
