use crate::addons::model::AddonKind;
use crate::hash::verify_sha256;
use std::fs;
use std::time::Duration;

use super::executable::looks_like_executable;

const ARTIFACT_LIMIT: u64 = 64 * 1024 * 1024;
const ARTIFACT_TIMEOUT_SECS: u64 = 120;

pub(super) fn install_native(
    kind: AddonKind,
    name: &str,
    url: &str,
    sha256: &str,
    target: &str,
    directory: &std::path::Path,
) -> Result<(), String> {
    crate::runtime::info(format!(
        "Downloading native {} '{}' from {}...",
        kind.label(),
        name,
        url
    ));
    let bytes = crate::net::fetch_bytes(
        url,
        ARTIFACT_LIMIT,
        Duration::from_secs(ARTIFACT_TIMEOUT_SECS),
    )?;
    verify_sha256(&bytes, sha256).map_err(|err| {
        format!(
            "Refusing to install native {} '{}' from '{}': {}",
            kind.label(),
            name,
            url,
            err
        )
    })?;
    if !looks_like_executable(&bytes) {
        return Err(format!(
            "Downloaded file from '{}' is not a native executable",
            url
        ));
    }
    crate::runtime::info(format!("Verified SHA-256 {}", sha256));

    fs::create_dir_all(directory).map_err(|err| {
        format!(
            "Failed to create {} directory '{}': {}",
            kind.label(),
            directory.display(),
            err
        )
    })?;
    let destination = directory.join(kind.binary_name(name));
    crate::atomic_fs::write_atomic(&destination, &bytes)
        .map_err(|err| format!("Failed to write '{}': {}", destination.display(), err))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o755)).map_err(|err| {
            format!(
                "Failed to make '{}' executable: {}",
                destination.display(),
                err
            )
        })?;
    }

    crate::runtime::info(format!(
        "Installed native {} '{}' ({}) to {}",
        kind.label(),
        name,
        target,
        destination.display()
    ));
    Ok(())
}
