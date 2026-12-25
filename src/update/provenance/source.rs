/// Where the current executable appears to come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallSource {
    /// Installed with `cargo install xfetch-cli` (`~/.cargo/bin`).
    Cargo,
    /// Built from a source checkout, usually by `install.ps1`.
    SourceBuild,
    /// Installed with winget on Windows.
    #[cfg(windows)]
    Winget,
    /// Owned by a Unix package manager (`/usr/bin`, Homebrew, ...).
    #[cfg(unix)]
    PackageManager,
    /// Installed by the prebuilt installer (`~/.local/bin`, `%LOCALAPPDATA%`).
    Prebuilt,
    /// A local build, a manual copy, or an unrecognized location.
    Unknown,
}

impl InstallSource {
    /// Short label used in reports.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cargo => "cargo install",
            Self::SourceBuild => "source build",
            #[cfg(windows)]
            Self::Winget => "winget",
            #[cfg(unix)]
            Self::PackageManager => "package manager",
            Self::Prebuilt => "prebuilt install",
            Self::Unknown => "local build or unknown",
        }
    }

    /// Sources whose files belong to a package manager or build tool.
    pub const fn is_package_managed(self) -> bool {
        match self {
            Self::Cargo | Self::SourceBuild => true,
            #[cfg(windows)]
            Self::Winget => true,
            #[cfg(unix)]
            Self::PackageManager => false,
            Self::Prebuilt | Self::Unknown => false,
        }
    }
}
