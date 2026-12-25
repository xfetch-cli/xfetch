use super::super::detect::detect_with;
use super::super::{DetectedInstall, InstallPaths, InstallSource};
use std::path::Path;

pub(super) fn detect_with_home(executable: &Path, home: Option<&Path>) -> DetectedInstall {
    let paths = InstallPaths {
        home: home.map(Path::to_path_buf),
        #[cfg(windows)]
        local_app_data: None,
        #[cfg(windows)]
        program_files: None,
        #[cfg(windows)]
        program_files_x86: None,
    };
    detect_with(executable, &paths, None)
}

pub(super) fn classify(path: &str, home: &str) -> InstallSource {
    detect_with_home(Path::new(path), Some(Path::new(home))).source
}
