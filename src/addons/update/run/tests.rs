use super::method::planned_method;
use super::options::UpdateOptions;
use super::origin::prebuilt_origin;
use crate::addons::catalog::CatalogEntry;
use crate::addons::receipt::{self, InstallMethod, InstallReceipt};

fn receipt(source: &str, method: Option<InstallMethod>) -> InstallReceipt {
    InstallReceipt {
        schema_version: receipt::SCHEMA_VERSION,
        kind: "plugin".to_string(),
        name: "demo".to_string(),
        runtime: "native".to_string(),
        version: Some("0.1.0".to_string()),
        sdk_version: None,
        source: source.to_string(),
        method,
        repo: Some("https://github.com/example/plugins.git".to_string()),
        path: Some("plugins/demo".to_string()),
        reference: Some("dev".to_string()),
        installed_at: 1,
        sha256: None,
    }
}

fn entry() -> CatalogEntry {
    CatalogEntry {
        name: "demo".to_string(),
        description: String::new(),
        version: Some("0.2.0".to_string()),
        kind: None,
        runtime: None,
        path: Some("plugins/demo".to_string()),
        install: None,
        guest_runtime: None,
        capabilities: None,
        repo: Some("https://github.com/example/plugins.git".to_string()),
        reference: Some("main".to_string()),
        sdk_version: None,
        min_xfetch_version: None,
        category: None,
    }
}

// Update plans follow the recorded method unless flags override it.
#[test]
fn planned_method_prefers_recorded_method_unless_forced() {
    let mut options = UpdateOptions::default();
    let recorded = receipt("catalog", Some(InstallMethod::Source));
    assert_eq!(
        planned_method(Some(&recorded), Some(&entry()), &options),
        "source"
    );
    let recorded = receipt("catalog", Some(InstallMethod::Prebuilt));
    assert_eq!(
        planned_method(Some(&recorded), Some(&entry()), &options),
        "prebuilt"
    );
    options.source = true;
    assert_eq!(
        planned_method(
            Some(&receipt("catalog", Some(InstallMethod::Prebuilt))),
            Some(&entry()),
            &options
        ),
        "source"
    );
    options.source = false;
    options.prebuilt = true;
    assert_eq!(
        planned_method(
            Some(&receipt("catalog", Some(InstallMethod::Source))),
            Some(&entry()),
            &options
        ),
        "prebuilt"
    );
}

// Prebuilt updates preserve the original repo origin and reference.
#[test]
fn prebuilt_update_preserves_repo_origin() {
    let previous = receipt("repo", Some(InstallMethod::Source));
    let origin = prebuilt_origin(Some(&previous), &entry());
    assert_eq!(origin.source, "repo");
    assert_eq!(
        origin.repo.as_deref(),
        Some("https://github.com/example/plugins.git")
    );
    assert_eq!(origin.path.as_deref(), Some("plugins/demo"));
    assert_eq!(origin.reference.as_deref(), Some("dev"));
}
