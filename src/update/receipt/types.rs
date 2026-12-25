use serde::Deserialize;
use std::path::PathBuf;

/// Receipt schema accepted by this version of xfetch.
pub const SCHEMA_VERSION: u32 = 1;

/// How the binary was installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    /// Installed by `install-prebuilt.ps1` or `install-prebuilt.sh`.
    Prebuilt,
    /// Built from a source checkout, usually by `install.ps1`.
    Source,
    /// Installed with `cargo install xfetch-cli`.
    Cargo,
    /// Installed with winget.
    Winget,
    /// Copied manually by the user.
    Manual,
}

/// Contents of `install.json`.
///
/// Installers may write extra diagnostic fields (version, source, repo,
/// commit, installed_at); unknown fields are intentionally ignored so the
/// receipt schema can grow without breaking older binaries.
#[derive(Debug, Clone, Deserialize)]
pub struct InstallReceipt {
    /// Must match [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// Installation method recorded by the installer.
    pub method: Method,
    /// Path of the installed executable.
    pub path: PathBuf,
    /// Source checkout when `method` is `source`.
    #[serde(default)]
    pub source_path: Option<PathBuf>,
}
