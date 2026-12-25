//! Generic external guest-runtime seam.
//!
//! Guest artifacts are recognized and handled by installed layer manifests
//! that declare a `guest_runtime` block. The core stays agnostic of any
//! concrete guest format: providers advertise their magic prefix and file
//! extensions in their sidecar manifest and answer operations over the JSON
//! stdio protocol implemented in the `protocol` module.

mod operations;
mod protocol;
mod provider;
mod types;

#[cfg(test)]
mod tests;

pub use operations::{
    PrebuiltExternal, artifact_runtime, artifact_version, describe_artifact, download_install,
    execute, install_file, install_source, is_guest_artifact, name_from_path, prebuilt_install,
    prebuilt_resolve,
};
pub use types::{GuestArtifactInfo, GuestKind};
