use crate::addons::install::infer_name;
use crate::addons::model::AddonKind;
use crate::addons::{self};
use crate::effects::install_effect;
use crate::error::XFetchError;
use crate::extensions::install_extension;
use crate::plugins::install_plugin;
use crate::runtime;

use super::source::{catalog_entry, detect_source, is_url};

fn install_prebuilt_catalog(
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

/// Prints the final `install --all` report for prebuilt and source installs.
///
/// A single failing addon never stops the run: the report always lists what
/// was installed, what was already present and what could not be installed.
fn print_all_report(
    kind: AddonKind,
    report: &addons::report::InstallReport,
    json: bool,
    prebuilt: bool,
) -> Result<(), XFetchError> {
    if json {
        let installed: Vec<serde_json::Value> = report
            .installed
            .iter()
            .map(|name| {
                serde_json::json!({
                    "name": name,
                    "path": kind
                        .installed_path(name)
                        .map(|path| path.display().to_string())
                        .unwrap_or_default(),
                })
            })
            .collect();
        let skipped: Vec<serde_json::Value> = report
            .skipped
            .iter()
            .map(|skipped| {
                serde_json::json!({
                    "name": skipped.name,
                    "reason": skipped.reason,
                })
            })
            .collect();
        crate::cli::output::print_json(&serde_json::json!({
            "schema_version": crate::cli::output::JSON_SCHEMA_VERSION,
            "status": "installed",
            "kind": kind.label(),
            "installed": installed,
            "skipped": skipped,
            "failed": report.failure_count(),
        }))?;
    } else if report.installed.is_empty() && report.skipped.is_empty() {
        runtime::info(format!(
            "No {} available in the catalog.",
            kind.plural_label()
        ));
    } else {
        addons::report::print_install_summary(kind, report);
    }

    if report.installed.is_empty() && report.failure_count() > 0 {
        let hint = if prebuilt {
            "Publish the missing artifacts or run with --source to build from source."
        } else {
            "Check the errors above."
        };
        return Err(XFetchError::Addon(format!(
            "No {} could be installed. {}",
            kind.plural_label(),
            hint
        )));
    }
    Ok(())
}

pub(super) struct AddonInstallRequest {
    pub(super) path: Option<String>,
    pub(super) repo: Option<String>,
    pub(super) sha256: Option<String>,
    pub(super) name: Option<String>,
    pub(super) manifest: Option<String>,
    pub(super) all: bool,
    pub(super) force: bool,
    pub(super) prebuilt: bool,
    pub(super) source: bool,
    pub(super) sequential: bool,
}

pub(super) fn install_addon(
    kind: AddonKind,
    request: AddonInstallRequest,
    json: bool,
) -> Result<(), XFetchError> {
    let AddonInstallRequest {
        path,
        mut repo,
        sha256,
        name,
        manifest,
        all,
        force,
        prebuilt,
        source,
        sequential,
    } = request;
    if runtime::offline()
        && (all
            || repo.is_some()
            || path
                .as_deref()
                .is_some_and(|value| is_url(value) || !std::path::Path::new(value).exists()))
    {
        return Err(XFetchError::Network(
            "network access is disabled by --offline".to_string(),
        ));
    }
    if all {
        if repo.is_some() {
            return Err(XFetchError::Usage(
                "--all cannot be combined with --repo; set the family catalog index or install \
                 addons individually"
                    .to_string(),
            ));
        }
        if path.is_some() || name.is_some() || manifest.is_some() || sha256.is_some() {
            return Err(XFetchError::Usage(
                "--all cannot be combined with a path, --name, --manifest or --sha256".to_string(),
            ));
        }
        if source {
            let report = addons::update::install_all(kind, force, json, sequential)
                .map_err(XFetchError::Addon)?;
            return print_all_report(kind, &report, json, false);
        }

        let report =
            addons::prebuilt::install_all(kind, force, sequential).map_err(XFetchError::Addon)?;
        return print_all_report(kind, &report, json, true);
    }

    let path = path.ok_or_else(|| {
        XFetchError::Usage(format!(
            "Specify a {} path/name or use --all.",
            kind.label()
        ))
    })?;
    let direct = name.is_some() || manifest.is_some();

    // A bare catalog name is resolved to a published artifact before falling
    // back to the source build. Local paths, URLs and explicit repositories
    // keep their existing behavior.
    let catalog_name =
        !direct && repo.is_none() && !is_url(&path) && !std::path::Path::new(&path).exists();
    let mut reference = None;
    if prebuilt && !catalog_name {
        return Err(XFetchError::Usage(
            "--prebuilt requires a catalog name and cannot be used with a local path, URL \
             or --repo"
                .to_string(),
        ));
    }
    if !source && catalog_name && kind != AddonKind::Layer {
        match addons::catalog::find(kind, &path) {
            Ok(Some(entry)) => {
                reference = entry.reference.clone();
                match addons::prebuilt::resolve(kind, &entry) {
                    Ok(Some(artifact)) => {
                        return install_prebuilt_catalog(
                            kind,
                            &path,
                            &entry,
                            &artifact,
                            sha256.as_deref(),
                            json,
                        );
                    }
                    Ok(None) if prebuilt => {
                        return Err(XFetchError::Addon(format!(
                            "No prebuilt {} artifact is published for '{}' on this platform. \
                         Run without --prebuilt to build from source.",
                            kind.label(),
                            path
                        )));
                    }
                    Ok(None) => {}
                    Err(err) if prebuilt => return Err(XFetchError::Addon(err)),
                    Err(err) => {
                        runtime::warn(format!(
                            "Prebuilt {} lookup failed: {}. Building from source.",
                            kind.label(),
                            err
                        ));
                    }
                }
            }
            Ok(None) if prebuilt => {
                return Err(XFetchError::Addon(format!(
                    "{} '{}' is not in the catalog; --prebuilt needs a catalog name.",
                    kind.label(),
                    path
                )));
            }
            Ok(None) => {}
            Err(err) if prebuilt => return Err(XFetchError::Network(err)),
            Err(err) => {
                runtime::warn(format!(
                    "Catalog lookup failed: {}. Building from source.",
                    err
                ));
            }
        }
    }

    // Layer names are resolved through the ordered xfetch-layers routing
    // catalog. The matching entry supplies the repository, so a single
    // install works across category repositories. `--repo`, local paths,
    // files and URLs bypass routing.
    let mut resolved_catalog = None;
    if kind == AddonKind::Layer
        && repo.is_none()
        && !direct
        && !is_url(&path)
        && !std::path::Path::new(&path).exists()
    {
        match addons::catalog::find(AddonKind::Layer, &path) {
            Ok(Some(entry)) => {
                if entry.repo.is_some() {
                    repo = entry.repo.clone();
                }
                reference = entry.reference.clone();
                resolved_catalog = Some(entry);
            }
            Ok(None) if prebuilt => {
                return Err(XFetchError::Addon(format!(
                    "{} '{}' is not in the catalog; --prebuilt needs a catalog name.",
                    kind.label(),
                    path
                )));
            }
            Ok(None) => {}
            Err(err) if prebuilt => return Err(XFetchError::Network(err)),
            Err(err) => runtime::warn(format!(
                "Layer catalog unavailable; using the default layer repository: {err}"
            )),
        }
    }

    if kind == AddonKind::Layer
        && !source
        && let Some(entry) = resolved_catalog.as_ref()
    {
        match addons::prebuilt::resolve(AddonKind::Layer, entry) {
            Ok(Some(artifact)) => {
                return install_prebuilt_catalog(
                    kind,
                    &path,
                    entry,
                    &artifact,
                    sha256.as_deref(),
                    json,
                );
            }
            Ok(None) if prebuilt => {
                return Err(XFetchError::Addon(format!(
                    "No prebuilt {} artifact is published for '{}' on this platform. \
                     Run without --prebuilt to build from source.",
                    kind.label(),
                    path
                )));
            }
            Ok(None) => {}
            Err(err) if prebuilt => return Err(XFetchError::Addon(err)),
            Err(err) => runtime::warn(format!(
                "Prebuilt {} lookup failed: {}. Building from source.",
                kind.label(),
                err
            )),
        }
    }

    let install_method = if direct || is_url(&path) || std::path::Path::new(&path).is_file() {
        addons::receipt::InstallMethod::Prebuilt
    } else {
        addons::receipt::InstallMethod::Source
    };
    let installed = if direct {
        if repo.is_some() {
            return Err(XFetchError::Usage(
                "--name/--manifest apply to direct wasm files or URLs; omit --repo".to_string(),
            ));
        }
        addons::install::install_direct(
            kind,
            &path,
            sha256.as_deref(),
            name.as_deref(),
            manifest.as_deref(),
        )
        .map_err(XFetchError::Addon)?
    } else {
        match kind {
            AddonKind::Plugin => install_plugin(
                &path,
                repo.as_deref(),
                sha256.as_deref(),
                reference.as_deref(),
            ),
            AddonKind::Effect => install_effect(
                &path,
                repo.as_deref(),
                sha256.as_deref(),
                reference.as_deref(),
            ),
            AddonKind::Extension => install_extension(
                &path,
                repo.as_deref(),
                sha256.as_deref(),
                reference.as_deref(),
            ),
            AddonKind::Command => crate::commands::install_command(
                &path,
                repo.as_deref(),
                sha256.as_deref(),
                reference.as_deref(),
            ),
            AddonKind::Layer => {
                crate::layers::install_layer(&path, repo.as_deref(), sha256.as_deref())
            }
        }
        .map_err(XFetchError::Addon)?;
        infer_name(kind, &path, None).map_err(XFetchError::Addon)?
    };

    let source = if resolved_catalog.is_some() {
        "catalog"
    } else {
        detect_source(kind, &path, &installed, direct)
    };
    let catalog_entry = resolved_catalog.or_else(|| catalog_entry(kind, source, &installed));
    if let Err(err) = addons::receipt::record(
        kind,
        &installed,
        addons::receipt::RecordInfo {
            source,
            repo: repo.as_deref(),
            source_path: Some(&path),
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
                .installed_path(&installed)
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            "source": source,
        }));
    }
    addons::report::print_install_guidance(kind, &installed);
    Ok(())
}
