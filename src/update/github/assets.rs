use super::types::{Asset, Release};
use semver::Version;

/// Release asset name for one target, as produced by the release workflow.
///
/// Unix targets are published as `.tar.gz`; the Windows target is a `.zip`.
pub fn asset_name(version: &Version, target: &str) -> String {
    let extension = if target.contains("windows") {
        "zip"
    } else {
        "tar.gz"
    };
    format!("xfetch-{}-{}.{}", version, target, extension)
}

/// Finds the prebuilt asset for `target`.
pub fn choose_asset<'a>(release: &'a Release, target: &str) -> Option<&'a Asset> {
    let name = asset_name(&release.version, target);
    release.assets.iter().find(|asset| asset.name == name)
}

/// Finds the `SHA256SUMS` asset.
pub fn checksums_asset(release: &Release) -> Option<&Asset> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == "SHA256SUMS")
}

/// Finds the Sigstore bundle that signs `SHA256SUMS`.
pub fn signature_asset(release: &Release) -> Option<&Asset> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == "SHA256SUMS.bundle")
}

/// Parses one hash out of a `sha256sum`-style file.
pub fn parse_checksum(sums: &str, file: &str) -> Option<String> {
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == file && hash.len() == 64 {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}
