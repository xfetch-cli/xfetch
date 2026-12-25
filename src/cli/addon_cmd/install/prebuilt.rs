use crate::addons;
use crate::addons::model::AddonKind;
use crate::error::XFetchError;

pub(crate) fn install_prebuilt_catalog(
    kind: AddonKind,
    name: &str,
    entry: &addons::catalog::CatalogEntry,
    artifact: &addons::prebuilt::PrebuiltArtifact,
    sha256: Option<&str>,
    json: bool,
) -> Result<(), XFetchError> {
    addons::prebuilt::install(kind, name, entry, artifact, sha256).map_err(XFetchError::Addon)?;
    if json {
        return crate::cli::output::print_json(&serde_json::json!({
            "schema_version": crate::cli::output::JSON_SCHEMA_VERSION,
            "status": "installed",
            "kind": kind.label(),
            "name": name,
            "path": kind
                .installed_path(name)
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            "source": "catalog",
            "runtime": artifact.runtime(),
        }));
    }
    addons::report::print_install_guidance(kind, name);
    Ok(())
}
