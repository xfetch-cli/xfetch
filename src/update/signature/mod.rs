//! Optional Sigstore/cosign verification of `SHA256SUMS`.
//!
//! Releases publish `SHA256SUMS.bundle` next to `SHA256SUMS`. The updater
//! verifies the signature with the `cosign` CLI when it is available, using
//! the release workflow identity and GitHub's OIDC issuer. Verification is
//! skipped with a warning when cosign is not installed; set
//! `XFETCH_REQUIRE_SIGNATURE=1` to fail closed instead.

mod cosign;
mod temp;
mod verify;

pub use verify::verify_checksums;

#[cfg(test)]
mod tests;
