//! `cargo install` update flow, including source-checkout rebuilds.

use crate::update::github::Release;
use crate::update::platform;
use crate::update::version::installed_version;
use crate::update::{UpdateOptions, UpdateOutcome, flow::confirm};
use semver::Version;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs `cargo install` for registry installs, or rebuilds a source checkout.
pub(super) fn run_cargo_update(
    release: &Release,
    current: Version,
    options: &UpdateOptions,
    source_path: Option<&Path>,
) -> Result<UpdateOutcome, String> {
    let command = source_path.map_or_else(
        || "cargo install xfetch-cli --force --locked".to_string(),
        |path| {
            format!(
                "cargo install --path \"{}\" --force --locked",
                path.display()
            )
        },
    );

    if !options.yes {
        if !std::io::stdin().is_terminal() {
            return Ok(UpdateOutcome::Manual {
                message: format!(
                    "xfetch {} is available; this is a {} install.\n  {}",
                    release.version,
                    if source_path.is_some() {
                        "source"
                    } else {
                        "cargo"
                    },
                    command
                ),
            });
        }
        if !confirm(&release.version, options)? {
            return Ok(UpdateOutcome::Manual {
                message: "Update cancelled.".to_string(),
            });
        }
    }

    let status = match source_path {
        Some(path) => Command::new("cargo")
            .arg("install")
            .arg("--path")
            .arg(path)
            .args(["--force", "--locked"])
            .status(),
        None => Command::new("cargo")
            .args(["install", "xfetch-cli", "--force", "--locked"])
            .status(),
    };

    match status {
        Ok(status) if status.success() => {
            let path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("xfetch"));
            if installed_version(&path).is_some_and(|version| version >= release.version) {
                Ok(UpdateOutcome::Updated {
                    from: current,
                    to: release.version.clone(),
                    path,
                })
            } else {
                Ok(UpdateOutcome::Manual {
                    message: format!(
                        "cargo install reported success, but xfetch is still {}.\n\
                         Close any other xfetch processes and run:\n  {}",
                        current, command
                    ),
                })
            }
        }
        Ok(_) => platform::cargo_failure(&command),
        Err(err) => platform::cargo_spawn_failure(&command, &err.to_string()),
    }
}
