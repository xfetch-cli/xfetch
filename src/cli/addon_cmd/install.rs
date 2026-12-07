use crate::addons::install::infer_name;
use crate::addons::model::AddonKind;
use crate::addons::{self};
use crate::effects::install_effect;
use crate::error::XFetchError;
use crate::extensions::install_extension;
use crate::plugins::install_plugin;
use crate::runtime;

use super::source::{catalog_entry, detect_source, is_url};

pub(super) struct AddonInstallRequest {
    pub(super) path: Option<String>,
    pub(super) repo: Option<String>,
    pub(super) sha256: Option<String>,
    pub(super) name: Option<String>,
    pub(super) manifest: Option<String>,
    pub(super) all: bool,
    pub(super) force: bool,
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
        if path.is_some() || name.is_some() || manifest.is_some() || sha256.is_some() {
            return Err(XFetchError::Usage(
                "--all cannot be combined with a path, --name, --manifest or --sha256".to_string(),
            ));
        }
        let names = addons::update::install_all(kind, force, json).map_err(XFetchError::Addon)?;
        if json {
            let installed: Vec<serde_json::Value> = names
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
            return crate::cli::output::print_json(&serde_json::json!({
                "schema_version": crate::cli::output::JSON_SCHEMA_VERSION,
                "status": "installed",
                "kind": kind.label(),
                "installed": installed,
            }));
        }
        return Ok(());
    }

    let path = path.ok_or_else(|| {
        XFetchError::Usage(format!(
            "Specify a {} path/name or use --all.",
            kind.label()
        ))
    })?;
    let direct = name.is_some() || manifest.is_some();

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
                resolved_catalog = Some(entry);
            }
            Ok(None) => {}
            Err(err) => runtime::warn(format!(
                "Layer catalog unavailable; using the default layer repository: {err}"
            )),
        }
    }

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
            AddonKind::Plugin => install_plugin(&path, repo.as_deref(), sha256.as_deref()),
            AddonKind::Effect => install_effect(&path, repo.as_deref(), sha256.as_deref()),
            AddonKind::Extension => install_extension(&path, repo.as_deref(), sha256.as_deref()),
            AddonKind::Command => {
                crate::commands::install_command(&path, repo.as_deref(), sha256.as_deref())
            }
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
    addons::receipt::record(
        kind,
        &installed,
        source,
        repo.as_deref(),
        Some(&path),
        catalog_entry.as_ref(),
    )
    .map_err(XFetchError::Addon)?;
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
