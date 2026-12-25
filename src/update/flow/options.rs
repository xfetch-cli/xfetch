use semver::Version;
use std::path::PathBuf;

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
