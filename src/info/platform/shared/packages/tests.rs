use super::*;

#[cfg(target_os = "linux")]
// Run package check missing cmd.
#[test]
fn test_run_package_check_missing_cmd() {
    let check = PackageCheck {
        binary: "nonexistent_cmd_xyz",
        args: &["--version"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: "nonexistent_cmd_xyz",
    };
    assert_eq!(run_package_check_with_timeout(&check), None);
}

// Format package count.
#[test]
fn test_format_package_count() {
    assert_eq!(format_package_count(42, "pacman"), "42 (pacman)");
    assert_eq!(format_package_count(0, "brew"), "0 (brew)");
}

// Count scoop output.
#[test]
fn test_count_scoop_output() {
    let stdout = "\nInstalled apps:\n\nName Version Source Updated Info\n---- ------- ------ ------- ----\nfoo 1.0     main\ngit 2.45.0  main\n";
    assert_eq!(count_scoop_output(stdout), 2);
    assert_eq!(count_scoop_output(""), 0);
}

// Count winget output.
#[test]
fn test_count_winget_output() {
    let stdout = "Name             Id                       Version\n-----------------------------------------------------\ngit              Git.Git                  2.45.0\nPowerShell       Microsoft.PowerShell    7.5.0\n";
    assert_eq!(count_winget_output(stdout), 2);
    assert_eq!(count_winget_output("Name Id Version\n"), 0);
}

// Count winget output localized header.
#[test]
fn test_count_winget_output_localized_header() {
    let stdout = "Nombre        Id                  Version\n-----------------------------------------------\ngit           Git.Git             2.45.0\n";
    assert_eq!(count_winget_output(stdout), 1);
}

// Count winget output source flag.
#[test]
fn test_count_winget_output_source_flag() {
    let stdout = "Nombre                                                             Id                                     Versión              Disponible\n--------------------------------------------------------------------------------------------------------------------------------------------------\nBrave Beta                                                         Brave.Brave.Beta                       151.1.94.112         \nCPUID CPU-Z 2.19                                                   CPUID.CPU-Z                            2.19                 2.21\n";
    assert_eq!(count_winget_output(stdout), 2);
}

// Count winget output no results message.
#[test]
fn test_count_winget_output_no_results_message() {
    let stdout_en = "No installed package found matching input criteria.\n";
    assert_eq!(count_winget_output(stdout_en), 0);
    let stdout_es =
        "No se encontró ningún paquete instalado que coincida con los criterios de entrada.\n";
    assert_eq!(count_winget_output(stdout_es), 0);
    let stdout_with_table = "Nombre        Id                  Version\n-----------------------------------------------\ngit           Git.Git             2.45.0\n";
    assert_eq!(count_winget_output(stdout_with_table), 1);
}

// Count brew output ignores noise.
#[test]
fn test_count_brew_output_ignores_noise() {
    let stdout = "\n==> Updating Homebrew...\n\nvim\n\npython@3.12\ngh\n";
    assert_eq!(count_brew_output(stdout), 3);
    assert_eq!(count_brew_output("==> notice only\n\n"), 0);
}

#[cfg(target_os = "linux")]
// Multi manager format.
#[test]
fn test_multi_manager_format() {
    let checks: &[PackageCheck] = &[
        PackageCheck {
            binary: "pacman",
            args: &["-Qn"],
            timeout: PACKAGE_CHECK_TIMEOUT,
            label: "pacman",
        },
        PackageCheck {
            binary: "dpkg",
            args: &["--get-selections"],
            timeout: PACKAGE_CHECK_TIMEOUT,
            label: "dpkg",
        },
    ];
    let results = run_package_checks(checks);

    if results.len() > 1 {
        let joined: Vec<String> = results.iter().map(|(_, v)| v.clone()).collect();
        let combined = joined.join(" + ");
        assert!(combined.contains(" + "));
        assert!(combined.contains("pacman") || combined.contains("dpkg"));
    }
}
