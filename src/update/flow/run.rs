use super::api::api_base;
use super::command::recommended_command;
use super::options::{UpdateOptions, UpdateOutcome};
use crate::update::cargo::run_cargo_update;
use crate::update::github::{self, fetch_latest};
use crate::update::prebuilt::install_prebuilt;
use crate::update::provenance::InstallSource;
use semver::Version;

/// Checks for updates and, when allowed, installs the new release.
pub fn run(options: UpdateOptions) -> Result<UpdateOutcome, String> {
    if crate::runtime::offline() {
        return Err("network access is disabled by --offline".to_string());
    }
    let current = Version::parse(env!("CARGO_PKG_VERSION"))
        .map_err(|err| format!("Invalid built-in version: {}", err))?;
    let client = github::Client::new()?;
    let latest = fetch_latest(&client, &api_base())?;

    if latest.version <= current {
        return Ok(UpdateOutcome::UpToDate {
            current,
            latest: latest.version.clone(),
        });
    }

    let executable = std::env::current_exe()
        .map_err(|err| format!("Cannot locate the running xfetch binary: {}", err))?;
    let detected = crate::update::provenance::detect(&executable);

    if options.check {
        let command = recommended_command(&detected, &latest);
        return Ok(UpdateOutcome::UpdateAvailable {
            current,
            latest: latest.version.clone(),
            method: detected.source.label(),
            command,
        });
    }

    if options.prebuilt {
        if detected.source.is_package_managed() {
            return Ok(UpdateOutcome::Manual {
                message: format!(
                    "xfetch {} is available, but this binary is managed by {}.\n\
                     Refusing to replace it with --prebuilt. Use:\n  {}",
                    latest.version,
                    detected.source.label(),
                    recommended_command(&detected, &latest)
                ),
            });
        }
        return install_prebuilt(&client, &latest, current, &executable, &options);
    }

    match detected.source {
        InstallSource::Prebuilt => {
            install_prebuilt(&client, &latest, current, &executable, &options)
        }
        InstallSource::Cargo => run_cargo_update(&latest, current, &options, None),
        InstallSource::SourceBuild => match detected.source_path.as_deref() {
            Some(path) => run_cargo_update(&latest, current, &options, Some(path)),
            None => Ok(UpdateOutcome::Manual {
                message: format!(
                    "xfetch {} is available, but this is a source build and the checkout is unknown.\n\
                     Re-run the installer or rebuild with:\n  cargo install --path <directory> --force --locked",
                    latest.version
                ),
            }),
        },
        #[cfg(windows)]
        InstallSource::Winget => {
            crate::update::platform::run_winget_update(&latest, current, &executable, &options)
        }
        #[cfg(unix)]
        InstallSource::PackageManager => Ok(UpdateOutcome::Manual {
            message: format!(
                "xfetch {} is available, but this binary is managed by a package manager.\n\
                 Update it with your package manager (pacman, apt, brew, ...).",
                latest.version
            ),
        }),
        InstallSource::Unknown => Ok(UpdateOutcome::Manual {
            message: format!(
                "xfetch {} is available, but this binary is not a recognized prebuilt install.\n\
                 Update it your way, or run:\n  xfetch update --prebuilt --bin-dir <directory>",
                latest.version
            ),
        }),
    }
}
