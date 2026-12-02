//! In-place prebuilt update flow.

use crate::update::github::{self, Release};
use crate::update::install;
use crate::update::{UpdateOptions, UpdateOutcome, flow::confirm};
use semver::Version;
use std::path::Path;

/// Updates a prebuilt install in place.
pub(super) fn install_prebuilt(
    client: &github::Client,
    release: &Release,
    current: Version,
    executable: &Path,
    options: &UpdateOptions,
) -> Result<UpdateOutcome, String> {
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (client, release, current, executable, options);
        return Err(format!(
            "Prebuilt updates are not supported on this platform. \
             Install xfetch {} with: cargo install xfetch-cli --force",
            release.version
        ));
    }

    #[cfg(any(unix, windows))]
    {
        if !confirm(&release.version, options)? {
            return Ok(UpdateOutcome::Manual {
                message: "Update cancelled.".to_string(),
            });
        }

        let target_dir = match &options.bin_dir {
            Some(dir) => dir.clone(),
            None => executable
                .parent()
                .map(Path::to_path_buf)
                .ok_or_else(|| "Cannot determine the binary directory".to_string())?,
        };
        let target = install::update_prebuilt(client, release, &target_dir)
            .map_err(|err| format!("Update failed: {}", err))?;

        Ok(UpdateOutcome::Updated {
            from: current,
            to: release.version.clone(),
            path: target,
        })
    }
}
