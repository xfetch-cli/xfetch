use super::*;

fn paths() -> InstallPaths {
    InstallPaths {
        home: Some(PathBuf::from("C:\\Users\\u")),
        local_app_data: Some(PathBuf::from("C:\\Users\\u\\AppData\\Local")),
        program_files: Some(PathBuf::from("C:\\Program Files")),
        program_files_x86: Some(PathBuf::from("C:\\Program Files (x86)")),
    }
}

fn classify_path(path: &str) -> InstallSource {
    classify(Path::new(path), &paths())
}

// Detects winget links and packages.
#[test]
fn detects_winget_links_and_packages() {
    assert_eq!(
        classify_path("C:\\Users\\u\\AppData\\Local\\Microsoft\\WinGet\\Links\\xfetch.exe"),
        InstallSource::Winget
    );
    assert_eq!(
        classify_path(
            "C:\\Users\\u\\AppData\\Local\\Microsoft\\WinGet\\Packages\\Xfetch-cli.Xfetch_Microsoft.Winget.Source_8wekyb3d8bbwe\\xfetch.exe"
        ),
        InstallSource::Winget
    );
    assert_eq!(
        classify_path("C:\\Program Files\\WinGet\\Links\\xfetch.exe"),
        InstallSource::Winget
    );
    assert_eq!(
        classify_path("C:\\Program Files\\WinGet\\Packages\\Xfetch-cli.Xfetch_foo\\xfetch.exe"),
        InstallSource::Winget
    );
}

// Detects cargo installs.
#[test]
fn detects_cargo_installs() {
    assert_eq!(
        classify_path("C:\\Users\\u\\.cargo\\bin\\xfetch.exe"),
        InstallSource::Cargo
    );
}

// Does not guess for prebuilt directories without a receipt.
#[test]
fn does_not_guess_for_prebuilt_directories_without_a_receipt() {
    assert_eq!(
        classify_path("C:\\Users\\u\\AppData\\Local\\Programs\\xfetch\\bin\\xfetch.exe"),
        InstallSource::Unknown
    );
    assert_eq!(
        classify_path("C:\\Users\\u\\.local\\bin\\xfetch.exe"),
        InstallSource::Unknown
    );
}

// Leaves local and manual builds unknown.
#[test]
fn leaves_local_and_manual_builds_unknown() {
    assert_eq!(
        classify_path("C:\\Users\\u\\Documents\\repos\\xfetch\\target\\release\\xfetch.exe"),
        InstallSource::Unknown
    );
    assert_eq!(
        classify_path("C:\\Users\\u\\Downloads\\xfetch.exe"),
        InstallSource::Unknown
    );
}

// Path matching is case insensitive and handles verbatim paths.
#[test]
fn path_matching_is_case_insensitive_and_handles_verbatim_paths() {
    assert_eq!(
        classify_path("c:\\users\\U\\appdata\\local\\microsoft\\winget\\links\\XFETCH.EXE"),
        InstallSource::Winget
    );
    assert_eq!(
        classify_path("\\\\?\\C:\\Users\\u\\.cargo\\bin\\xfetch.exe"),
        InstallSource::Cargo
    );
    assert_eq!(
        classify_path("C:/Users/u/AppData/Local/Microsoft/WinGet/Links/xfetch.exe"),
        InstallSource::Winget
    );
}
