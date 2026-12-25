//! Discovery and matching of installed guest-runtime layer providers.

mod hex;
mod manifest;
mod registry;

#[cfg(test)]
pub(super) use hex::decode_hex;
pub(super) use manifest::GuestRuntimeProvider;
#[cfg(test)]
pub(super) use manifest::parse_manifest_value;
#[cfg(test)]
pub(super) use registry::layer_from_manifest_filename;
pub(super) use registry::{path_extension, provider_for_path, providers};
