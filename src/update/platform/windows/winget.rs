use crate::update::github::Release;
use crate::update::version::installed_version;
use crate::update::{UpdateOptions, UpdateOutcome, WINGET_PACKAGE_ID};
use semver::Version;
use std::io::IsTerminal;
use std::path::Path;
use std::process::Command;

/// Delegates a winget install to the package manager.
pub(crate) fn run_winget_update(
    release: &Release,
    current: Version,
    executable: &Path,
    options: &UpdateOptions,
) -> Result<UpdateOutcome, String> {
    let command = format!(
        "winget upgrade --id {} --exact --silent --accept-package-agreements --accept-source-agreements",
        WINGET_PACKAGE_ID
    );

    if !options.yes {
        if !std::io::stdin().is_terminal() {
            return Ok(UpdateOutcome::Manual {
                message: format!(
                    "xfetch {} is available; this is a winget install.\n  {}",
                    release.version, command
                ),
            });
        }
        if !crate::update::flow::confirm(&release.version, options)? {
            return Ok(UpdateOutcome::Manual {
                message: "Update cancelled.".to_string(),
            });
        }
    }

    let status = Command::new("winget")
        .args([
            "upgrade",
            "--id",
            WINGET_PACKAGE_ID,
            "--exact",
            "--silent",
            "--accept-package-agreements",
            "--accept-source-agreements",
        ])
        .status();

    match status {
        Ok(status) if status.success() => {
            if installed_version(executable).is_some_and(|version| version >= release.version) {
                Ok(UpdateOutcome::Updated {
                    from: current,
                    to: release.version.clone(),
                    path: executable.to_path_buf(),
                })
            } else {
                Ok(UpdateOutcome::Manual {
                    message: format!(
                        "winget reported success, but xfetch is still {}.\n\
                         The winget manifest may not include {} yet. Try again later:\n  {}",
                        current, release.version, command
                    ),
                })
            }
        }
        Ok(_) => Ok(UpdateOutcome::Manual {
            message: format!(
                "winget could not upgrade xfetch. Close other xfetch processes and run:\n  {}",
                command
            ),
        }),
        Err(err) => Ok(UpdateOutcome::Manual {
            message: format!(
                "winget is not available ({}). Update it manually:\n  {}",
                err, command
            ),
        }),
    }
}
