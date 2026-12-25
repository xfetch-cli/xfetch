use super::super::detect::detect_with;
use super::super::{InstallPaths, InstallSource};
use crate::update::receipt::InstallReceipt;
use std::path::{Path, PathBuf};

// Receipt wins over path heuristics.
#[test]
fn receipt_wins_over_path_heuristics() {
    let receipt = InstallReceipt {
        schema_version: 1,
        method: crate::update::receipt::Method::Prebuilt,
        path: PathBuf::from("/home/u/.cargo/bin/xfetch"),
        source_path: None,
    };
    let paths = InstallPaths {
        home: Some(PathBuf::from("/home/u")),
        #[cfg(windows)]
        local_app_data: None,
        #[cfg(windows)]
        program_files: None,
        #[cfg(windows)]
        program_files_x86: None,
    };
    let detected = detect_with(
        Path::new("/home/u/.cargo/bin/xfetch"),
        &paths,
        Some(receipt),
    );
    assert_eq!(detected.source, InstallSource::Prebuilt);
}
