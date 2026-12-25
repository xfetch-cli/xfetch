use crate::update::provenance::InstallSource;

// Package managed sources are flagged.
#[test]
fn package_managed_sources_are_flagged() {
    assert!(InstallSource::Cargo.is_package_managed());
    assert!(InstallSource::SourceBuild.is_package_managed());
    #[cfg(windows)]
    assert!(InstallSource::Winget.is_package_managed());
    #[cfg(unix)]
    assert!(!InstallSource::PackageManager.is_package_managed());
    assert!(!InstallSource::Prebuilt.is_package_managed());
    assert!(!InstallSource::Unknown.is_package_managed());
}
