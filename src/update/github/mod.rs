//! GitHub Releases client for the updater.
//!
//! Only two endpoints are used: the release metadata for the latest tag and
//! the assets it points to (the tarball and `SHA256SUMS`). An optional token
//! (`GH_TOKEN` or `GITHUB_TOKEN`) raises the rate limit of the public API.

mod assets;
mod client;
mod release;
mod types;

#[allow(unused_imports)]
pub use assets::{asset_name, checksums_asset, choose_asset, parse_checksum, signature_asset};
pub use client::Client;
#[allow(unused_imports)]
pub use release::{fetch_latest, parse_release};
#[allow(unused_imports)]
pub use types::{Asset, Release};

#[cfg(test)]
mod tests;
