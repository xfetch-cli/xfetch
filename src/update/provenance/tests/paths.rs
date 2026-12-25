use super::support::{classify, detect_with_home};
use crate::update::provenance::InstallSource;
use std::path::Path;

// Detects cargo installs.
#[test]
fn detects_cargo_installs() {
    assert_eq!(
        classify("/home/u/.cargo/bin/xfetch", "/home/u"),
        InstallSource::Cargo
    );
}

#[cfg(unix)]
// Detects prebuilt installs.
#[test]
fn detects_prebuilt_installs() {
    assert_eq!(
        classify("/home/u/.local/bin/xfetch", "/home/u"),
        InstallSource::Prebuilt
    );
}

// Detects local builds.
#[test]
fn detects_local_builds() {
    assert_eq!(
        classify("/home/u/repos/xfetch/target/release/xfetch", "/home/u"),
        InstallSource::Unknown
    );
}

#[cfg(unix)]
// Detects package manager paths.
#[test]
fn detects_package_manager_paths() {
    assert_eq!(
        classify("/usr/bin/xfetch", "/home/u"),
        InstallSource::PackageManager
    );
    assert_eq!(
        classify("/bin/xfetch", "/home/u"),
        InstallSource::PackageManager
    );
    assert_eq!(
        classify("/opt/homebrew/bin/xfetch", "/home/u"),
        InstallSource::PackageManager
    );
}

// Missing home falls back to unknown.
#[test]
fn missing_home_falls_back_to_unknown() {
    assert_eq!(
        detect_with_home(Path::new("/random/xfetch"), None).source,
        InstallSource::Unknown
    );
}
