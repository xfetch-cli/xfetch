use crate::update::github::Release;
use crate::update::provenance::{DetectedInstall, InstallSource};

/// Suggested command for `--check` output, tailored to the install source.
pub(crate) fn recommended_command(detected: &DetectedInstall, release: &Release) -> String {
    match detected.source {
        InstallSource::Cargo => "cargo install xfetch-cli --force --locked".to_string(),
        InstallSource::SourceBuild => detected.source_path.as_deref().map_or_else(
            || {
                "rebuild from the source checkout: cargo install --path <directory> --force --locked"
                    .to_string()
            },
            |path| {
                format!(
                    "cargo install --path \"{}\" --force --locked",
                    path.display()
                )
            },
        ),
        #[cfg(windows)]
        InstallSource::Winget => {
            format!(
                "winget upgrade --id {} --exact",
                crate::update::WINGET_PACKAGE_ID
            )
        }
        #[cfg(unix)]
        InstallSource::PackageManager => {
            "update through your package manager (pacman, apt, brew, ...)".to_string()
        }
        InstallSource::Prebuilt => format!("xfetch update  (installs {})", release.version),
        InstallSource::Unknown => {
            "run the prebuilt installer or: xfetch update --prebuilt --bin-dir <directory>"
                .to_string()
        }
    }
}
