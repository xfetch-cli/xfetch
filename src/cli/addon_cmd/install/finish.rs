use crate::addons;
use crate::addons::model::AddonKind;
use crate::error::XFetchError;
use crate::runtime;

use super::super::source::{catalog_entry, detect_source};

#[allow(clippy::too_many_arguments)]
pub(crate) fn finish_install(
    kind: AddonKind,
    path: &str,
    direct: bool,
    installed: &str,
    repo: Option<&str>,
    resolved_catalog: Option<addons::catalog::CatalogEntry>,
    install_method: addons::receipt::InstallMethod,
    json: bool,
) -> Result<(), XFetchError> {
    let source = if resolved_catalog.is_some() {
        "catalog"
    } else {
        detect_source(kind, path, installed, direct)
    };
    let catalog_entry = resolved_catalog.or_else(|| catalog_entry(kind, source, installed));
    if let Err(err) = addons::receipt::record(
        kind,
        installed,
        addons::receipt::RecordInfo {
            source,
            repo,
            source_path: Some(path),
            reference: None,
            catalog: catalog_entry.as_ref(),
            method: install_method,
        },
    ) {
        runtime::warn(format!(
            "Installed {} '{}' but the install receipt could not be written: {}",
            kind.label(),
            installed,
            err
        ));
    }
    if json {
        return crate::cli::output::print_json(&serde_json::json!({
            "schema_version": crate::cli::output::JSON_SCHEMA_VERSION,
            "status": "installed",
            "kind": kind.label(),
            "name": installed,
            "path": kind
                .installed_path(installed)
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            "source": source,
        }));
    }
    addons::report::print_install_guidance(kind, installed);
    Ok(())
}
