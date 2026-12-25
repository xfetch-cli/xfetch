use super::source::InstallSource;
use std::path::PathBuf;

/// Result of provenance detection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedInstall {
    /// Detected installation channel.
    pub source: InstallSource,
    /// Source checkout for [`InstallSource::SourceBuild`], when known.
    pub source_path: Option<PathBuf>,
}

impl DetectedInstall {
    pub(super) fn new(source: InstallSource) -> Self {
        Self {
            source,
            source_path: None,
        }
    }
}

/// Paths used by the platform classifiers.
pub(crate) struct InstallPaths {
    pub home: Option<PathBuf>,
    #[cfg(windows)]
    pub local_app_data: Option<PathBuf>,
    #[cfg(windows)]
    pub program_files: Option<PathBuf>,
    #[cfg(windows)]
    pub program_files_x86: Option<PathBuf>,
}

impl InstallPaths {
    pub(super) fn from_env() -> Self {
        Self {
            home: dirs::home_dir(),
            #[cfg(windows)]
            local_app_data: dirs::data_local_dir(),
            #[cfg(windows)]
            program_files: std::env::var_os("ProgramFiles").map(PathBuf::from),
            #[cfg(windows)]
            program_files_x86: std::env::var_os("ProgramFiles(x86)").map(PathBuf::from),
        }
    }
}
