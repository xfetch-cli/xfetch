use super::cosign::{cosign_args, require_signature};
use super::temp::temp_dir;
use crate::runtime;
use crate::update::github::{self, Client, Release};
use std::fs;
use std::path::Path;
use std::process::Command;

const MAX_BUNDLE: usize = 4 * 1024 * 1024;

/// Verifies `sums` against the release signature bundle when the asset exists.
pub fn verify_checksums(client: &Client, release: &Release, sums: &str) -> Result<(), String> {
    let Some(asset) = github::signature_asset(release) else {
        runtime::warn(format!(
            "Release {} does not publish SHA256SUMS.bundle; checksum signature not verified.",
            release.tag
        ));
        return Ok(());
    };

    let bundle = client.get_bytes(&asset.url, MAX_BUNDLE)?;
    let dir = temp_dir()?;
    let result = verify_with_cosign(&dir, sums, &bundle);
    let _ = fs::remove_dir_all(&dir);
    result
}

fn verify_with_cosign(dir: &Path, sums: &str, bundle: &[u8]) -> Result<(), String> {
    let sums_path = dir.join("SHA256SUMS");
    let bundle_path = dir.join("SHA256SUMS.bundle");
    fs::write(&sums_path, sums)
        .map_err(|err| format!("Cannot write temporary checksums: {}", err))?;
    fs::write(&bundle_path, bundle)
        .map_err(|err| format!("Cannot write temporary signature bundle: {}", err))?;

    let child = match Command::new("cosign")
        .args(cosign_args(&bundle_path, &sums_path))
        .output()
    {
        Ok(output) => output,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            if require_signature() {
                return Err(
                    "cosign is required (XFETCH_REQUIRE_SIGNATURE=1) but was not found in PATH"
                        .to_string(),
                );
            }
            runtime::warn("cosign not found in PATH; skipping SHA256SUMS signature verification.");
            return Ok(());
        }
        Err(err) => return Err(format!("Cannot run cosign: {}", err)),
    };

    if !child.status.success() {
        let stderr = String::from_utf8_lossy(&child.stderr);
        let stdout = String::from_utf8_lossy(&child.stdout);
        return Err(format!(
            "SHA256SUMS signature verification failed: {}{}",
            stderr.trim(),
            if stdout.trim().is_empty() {
                String::new()
            } else {
                format!(" ({})", stdout.trim())
            }
        ));
    }
    runtime::info("Verified the release checksum signature with cosign.");
    Ok(())
}
