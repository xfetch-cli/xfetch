use crate::update::provenance::{CargoInstallKind, parse_cargo_install_list};
use std::path::PathBuf;

// Parses registry and path cargo installs.
#[test]
fn parses_registry_and_path_cargo_installs() {
    let registry = "xfetch-cli v1.0.3:\n    xfetch\n";
    assert_eq!(
        parse_cargo_install_list(registry),
        Some(CargoInstallKind::Registry)
    );

    let source = "xfetch-cli v1.0.3 (C:\\Users\\u\\repos\\xfetch):\n    xfetch.exe\n";
    assert_eq!(
        parse_cargo_install_list(source),
        Some(CargoInstallKind::Source(PathBuf::from(
            "C:\\Users\\u\\repos\\xfetch"
        )))
    );

    assert_eq!(parse_cargo_install_list("other v1.0.0:\n"), None);
}
