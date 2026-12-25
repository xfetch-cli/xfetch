use super::dispatch::{extract_binary, replace_binary};
use crate::hash::sha256_hex;
use crate::update::github::{self, Client, Release};
use crate::update::{platform, signature};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Upper bound for a release asset (the binaries are a few MiB).
pub(crate) const MAX_ASSET: usize = 200 * 1024 * 1024;
/// Upper bound for the `SHA256SUMS` file.
const MAX_SUMS: usize = 1024 * 1024;

/// Downloads, verifies and installs the release for this platform.
pub fn update_prebuilt(
    client: &Client,
    release: &Release,
    target_dir: &Path,
) -> Result<PathBuf, String> {
    let target = platform::release_target()
        .ok_or_else(|| "Prebuilt updates are not available for this platform".to_string())?;

    let asset = github::choose_asset(release, target).ok_or_else(|| {
        format!(
            "Release {} does not publish a prebuilt binary for {}",
            release.tag, target
        )
    })?;
    let sums = github::checksums_asset(release)
        .ok_or_else(|| format!("Release {} does not publish SHA256SUMS", release.tag))?;

    let sums_text = client.get_text(&sums.url, MAX_SUMS, Duration::from_secs(30))?;
    signature::verify_checksums(client, release, &sums_text)?;
    let expected = github::parse_checksum(&sums_text, &asset.name).ok_or_else(|| {
        format!(
            "SHA256SUMS does not list {}; refusing to install an unverified binary",
            asset.name
        )
    })?;

    let bytes = client.get_bytes(&asset.url, MAX_ASSET)?;
    let actual = sha256_hex(&bytes);
    if actual != expected {
        return Err(format!(
            "Checksum mismatch for {}: expected {}, got {}",
            asset.name, expected, actual
        ));
    }

    fs::create_dir_all(target_dir)
        .map_err(|err| format!("Cannot create '{}': {}", target_dir.display(), err))?;

    let new_binary = extract_binary(&bytes, target_dir)?;
    match replace_binary(target_dir, &new_binary) {
        Ok(path) => Ok(path),
        Err(err) => {
            let _ = fs::remove_file(&new_binary);
            Err(err)
        }
    }
}
