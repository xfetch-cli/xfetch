//! Optional Sigstore/cosign verification of `SHA256SUMS`.
//!
//! Releases publish `SHA256SUMS.bundle` next to `SHA256SUMS`. The updater
//! verifies the signature with the `cosign` CLI when it is available, using
//! the release workflow identity and GitHub's OIDC issuer. Verification is
//! skipped with a warning when cosign is not installed; set
//! `XFETCH_REQUIRE_SIGNATURE=1` to fail closed instead.

use super::github::{self, Client, Release};
use crate::runtime;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_BUNDLE: usize = 4 * 1024 * 1024;
const IDENTITY_REGEXP: &str =
    "https://github.com/xfetch-cli/xfetch/.github/workflows/release.yml@.*";
const OIDC_ISSUER: &str = "https://token.actions.githubusercontent.com";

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

fn cosign_args(bundle: &Path, sums: &Path) -> Vec<OsString> {
    vec![
        "verify-blob".into(),
        "--bundle".into(),
        bundle.as_os_str().to_os_string(),
        "--certificate-identity-regexp".into(),
        IDENTITY_REGEXP.into(),
        "--certificate-oidc-issuer".into(),
        OIDC_ISSUER.into(),
        sums.as_os_str().to_os_string(),
    ]
}

fn require_signature() -> bool {
    std::env::var("XFETCH_REQUIRE_SIGNATURE")
        .ok()
        .is_some_and(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes"
            )
        })
}

fn temp_dir() -> Result<PathBuf, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("xfetch-cosign-{}-{}", std::process::id(), stamp));
    #[cfg(unix)]
    let created = {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&dir)
    };
    #[cfg(not(unix))]
    let created = fs::create_dir(&dir);
    created.map_err(|err| {
        format!(
            "Cannot create temporary directory '{}': {}",
            dir.display(),
            err
        )
    })?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cosign_arguments_pin_the_release_identity() {
        let args = cosign_args(Path::new("bundle"), Path::new("sums"));
        let text: Vec<String> = args
            .iter()
            .map(|value| value.to_string_lossy().to_string())
            .collect();
        assert_eq!(text[0], "verify-blob");
        assert!(text.contains(&"--bundle".to_string()));
        assert!(text.contains(&IDENTITY_REGEXP.to_string()));
        assert!(text.contains(&OIDC_ISSUER.to_string()));
    }
}
