use super::cargo::refine_cargo_install;
use super::detected::{DetectedInstall, InstallPaths};
use super::source::InstallSource;
use crate::update::receipt::InstallReceipt;
use std::path::Path;

/// Classifies `executable` using the real home directory and environment.
pub fn detect(executable: &Path) -> DetectedInstall {
    detect_with(
        executable,
        &InstallPaths::from_env(),
        InstallReceipt::load(),
    )
}

pub(super) fn detect_with(
    executable: &Path,
    paths: &InstallPaths,
    receipt: Option<InstallReceipt>,
) -> DetectedInstall {
    if let Some(receipt) = receipt
        && receipt.matches_executable(executable)
    {
        let source = match receipt.method {
            crate::update::receipt::Method::Prebuilt => InstallSource::Prebuilt,
            crate::update::receipt::Method::Source => InstallSource::SourceBuild,
            crate::update::receipt::Method::Cargo => InstallSource::Cargo,
            #[cfg(windows)]
            crate::update::receipt::Method::Winget => InstallSource::Winget,
            #[cfg(not(windows))]
            crate::update::receipt::Method::Winget => InstallSource::Unknown,
            crate::update::receipt::Method::Manual => InstallSource::Unknown,
        };
        return DetectedInstall {
            source,
            source_path: receipt.source_path,
        };
    }

    let source = classify_path(executable, paths);
    if source == InstallSource::Cargo {
        return refine_cargo_install();
    }
    DetectedInstall::new(source)
}

fn classify_path(executable: &Path, paths: &InstallPaths) -> InstallSource {
    #[cfg(unix)]
    {
        super::unix::classify(executable, paths)
    }
    #[cfg(windows)]
    {
        super::windows::classify(executable, paths)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (executable, paths);
        InstallSource::Unknown
    }
}
