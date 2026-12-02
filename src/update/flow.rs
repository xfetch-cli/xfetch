//! Update decision flow: version check, install-source routing and rollback.

use crate::update::cargo::run_cargo_update;
use crate::update::github::{self, Release, fetch_latest};
use crate::update::prebuilt::install_prebuilt;
use crate::update::provenance::{DetectedInstall, InstallSource};
use semver::Version;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

/// GitHub API endpoint used to discover the latest release. Overridable for
/// mirrors and tests with `XFETCH_UPDATE_API`.
const DEFAULT_UPDATE_API: &str = "https://api.github.com/repos/xfetch-cli/xfetch/releases/latest";

/// Options collected from the CLI.
#[derive(Debug, Default)]
pub struct UpdateOptions {
    /// Only report; never install.
    pub check: bool,
    /// Force the in-place prebuilt update (Unix and Windows).
    pub prebuilt: bool,
    /// Directory that holds the xfetch binary (with `--prebuilt`).
    pub bin_dir: Option<PathBuf>,
    /// Answer yes to confirmation prompts.
    pub yes: bool,
}

/// What the command decided (and did).
#[derive(Debug, PartialEq, Eq)]
pub enum UpdateOutcome {
    /// The installed version is current.
    UpToDate { current: Version, latest: Version },
    /// A newer release exists; `command` is the recommended way to install it.
    UpdateAvailable {
        current: Version,
        latest: Version,
        method: &'static str,
        command: String,
    },
    /// The prebuilt binary was replaced.
    Updated {
        from: Version,
        to: Version,
        path: PathBuf,
    },
    /// Nothing was changed; the message explains what to do.
    Manual { message: String },
}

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

/// Restores the previous binary kept by an in-place update.
pub fn rollback(bin_dir: Option<PathBuf>) -> Result<PathBuf, String> {
    let dir = match bin_dir {
        Some(dir) => dir,
        None => std::env::current_exe()
            .map_err(|err| format!("Cannot locate the running xfetch binary: {err}"))?
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| "Cannot determine the xfetch binary directory".to_string())?,
    };
    let current = dir.join(crate::update::platform::binary_name());
    let backup = dir.join(format!("{}.bak", crate::update::platform::binary_name()));
    if !backup.is_file() {
        return Err(format!(
            "No previous binary found at '{}'; run an update first",
            backup.display()
        ));
    }

    #[cfg(unix)]
    {
        crate::atomic_fs::copy_atomic(&backup, &current)
            .map_err(|err| format!("Cannot restore '{}': {}", current.display(), err))?;
    }

    #[cfg(windows)]
    {
        if is_current_executable(&current) {
            self_replace::self_replace(&backup).map_err(|err| {
                format!(
                    "Cannot restore '{}': {}. Close other xfetch processes and try again",
                    current.display(),
                    err
                )
            })?;
        } else {
            crate::atomic_fs::copy_atomic(&backup, &current)
                .map_err(|err| format!("Cannot restore '{}': {}", current.display(), err))?;
        }
    }

    Ok(current)
}

#[cfg(windows)]
fn is_current_executable(path: &Path) -> bool {
    if !path.exists() {
        return false;
    }
    let Ok(current) = std::env::current_exe() else {
        return false;
    };
    let current = std::fs::canonicalize(&current).unwrap_or(current);
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    current == path
}

/// The API base, honoring the mirror override.
pub(crate) fn api_base() -> String {
    std::env::var("XFETCH_UPDATE_API").unwrap_or_else(|_| DEFAULT_UPDATE_API.to_string())
}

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

/// Asks for confirmation unless `--yes` was passed.
pub(crate) fn confirm(version: &Version, options: &UpdateOptions) -> Result<bool, String> {
    if options.yes {
        return Ok(true);
    }
    if !std::io::stdin().is_terminal() {
        return Err(format!(
            "Refusing to install xfetch {} without confirmation in a non-interactive shell; \
             re-run with --yes",
            version
        ));
    }

    print!("Update to xfetch {}? [Y/n] ", version);
    std::io::stdout()
        .flush()
        .map_err(|err| format!("Failed to write prompt: {}", err))?;

    let mut answer = String::new();
    std::io::stdin()
        .read_line(&mut answer)
        .map_err(|err| format!("Failed to read confirmation: {}", err))?;
    let answer = answer.trim().to_ascii_lowercase();
    Ok(answer.is_empty() || answer == "y" || answer == "yes")
}
