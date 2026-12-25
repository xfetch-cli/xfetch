use crate::addons;
use crate::addons::model::AddonKind;
use crate::error::XFetchError;

use super::super::source::is_url;
use super::all::handle_all_and_offline;
use super::catalog::try_catalog_prebuilt;
use super::finish::finish_install;
use super::installer::install_selected;
use super::layer::{LayerOutcome, resolve_layer};
use super::request::AddonInstallRequest;

pub(crate) fn install_addon(
    kind: AddonKind,
    request: AddonInstallRequest,
    json: bool,
) -> Result<(), XFetchError> {
    if handle_all_and_offline(kind, &request, json)? {
        return Ok(());
    }

    let path = request.path.clone().ok_or_else(|| {
        XFetchError::Usage(format!(
            "Specify a {} path/name or use --all.",
            kind.label()
        ))
    })?;
    let direct = request.name.is_some() || request.manifest.is_some();

    let catalog_name = !direct
        && request.repo.is_none()
        && !is_url(&path)
        && !std::path::Path::new(&path).exists();
    if request.prebuilt && !catalog_name {
        return Err(XFetchError::Usage(
            "--prebuilt requires a catalog name and cannot be used with a local path, URL \
             or --repo"
                .to_string(),
        ));
    }

    let mut reference = None;
    if try_catalog_prebuilt(
        kind,
        &path,
        direct,
        request.repo.as_deref(),
        request.prebuilt,
        request.source,
        request.sha256.as_deref(),
        json,
        &mut reference,
    )? {
        return Ok(());
    }

    let outcome = resolve_layer(
        kind,
        &path,
        request.repo.clone(),
        reference,
        direct,
        request.prebuilt,
        request.source,
        request.sha256.as_deref(),
        json,
    )?;
    let (repo, reference, resolved_catalog) = match outcome {
        LayerOutcome::Installed => return Ok(()),
        LayerOutcome::Continue(resolved) => {
            (resolved.repo, resolved.reference, resolved.resolved_catalog)
        }
    };

    let install_method = if direct || is_url(&path) || std::path::Path::new(&path).is_file() {
        addons::receipt::InstallMethod::Prebuilt
    } else {
        addons::receipt::InstallMethod::Source
    };
    let installed = install_selected(kind, &path, direct, &request, reference.as_deref())?;
    finish_install(
        kind,
        &path,
        direct,
        &installed,
        repo.as_deref(),
        resolved_catalog,
        install_method,
        json,
    )
}
