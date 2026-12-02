use super::*;

fn release(version: &str) -> Release {
    Release {
        tag: format!("v{}", version),
        version: Version::parse(version).expect("version"),
        assets: Vec::new(),
    }
}

fn detected(source: InstallSource, path: Option<&str>) -> DetectedInstall {
    DetectedInstall {
        source,
        source_path: path.map(PathBuf::from),
    }
}

// Recommended command matches the install source.
#[test]
fn recommended_command_matches_the_install_source() {
    let release = release("9.9.9");
    assert!(
        recommended_command(&detected(InstallSource::Cargo, None), &release)
            .contains("cargo install")
    );
    assert!(
        recommended_command(
            &detected(InstallSource::SourceBuild, Some("/src/xfetch")),
            &release
        )
        .contains("--path")
    );
    #[cfg(windows)]
    assert!(
        recommended_command(&detected(InstallSource::Winget, None), &release)
            .contains("winget upgrade")
    );
    #[cfg(unix)]
    assert!(
        recommended_command(&detected(InstallSource::PackageManager, None), &release)
            .contains("package manager")
    );
    assert!(
        recommended_command(&detected(InstallSource::Prebuilt, None), &release)
            .contains("xfetch update")
    );
}

// Parses version output.
#[test]
fn parses_version_output() {
    assert_eq!(
        parse_version_output("xfetch 1.2.3\n"),
        Some(Version::parse("1.2.3").expect("version"))
    );
    assert_eq!(
        parse_version_output("xfetch v1.2.3\n"),
        Some(Version::parse("1.2.3").expect("version"))
    );
    assert_eq!(parse_version_output("not a version"), None);
}

// Package managed sources refuse forced prebuilt.
#[test]
fn package_managed_sources_refuse_forced_prebuilt() {
    for source in [InstallSource::Cargo, InstallSource::SourceBuild] {
        assert!(source.is_package_managed(), "{source:?}");
    }
    #[cfg(windows)]
    assert!(InstallSource::Winget.is_package_managed());
    #[cfg(unix)]
    assert!(!InstallSource::PackageManager.is_package_managed());
    assert!(!InstallSource::Prebuilt.is_package_managed());
    assert!(!InstallSource::Unknown.is_package_managed());
}
