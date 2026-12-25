use crate::addons;
use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::cli::addon_cmd::source::is_url;
use crate::error::XFetchError;
use crate::runtime;

use super::prebuilt::install_prebuilt_catalog;

pub(crate) struct LayerResolution {
    pub(crate) repo: Option<String>,
    pub(crate) reference: Option<String>,
    pub(crate) resolved_catalog: Option<CatalogEntry>,
}

pub(crate) enum LayerOutcome {
    Installed,
    Continue(Box<LayerResolution>),
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_layer(
    kind: AddonKind,
    path: &str,
    mut repo: Option<String>,
    mut reference: Option<String>,
    direct: bool,
    prebuilt: bool,
    source: bool,
    sha256: Option<&str>,
    json: bool,
) -> Result<LayerOutcome, XFetchError> {
    let mut resolved_catalog = None;
    if kind == AddonKind::Layer
        && repo.is_none()
        && !direct
        && !is_url(path)
        && !std::path::Path::new(path).exists()
    {
        match addons::catalog::find(AddonKind::Layer, path) {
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
                install_prebuilt_catalog(kind, path, entry, &artifact, sha256, json)?;
                return Ok(LayerOutcome::Installed);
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
    Ok(LayerOutcome::Continue(Box::new(LayerResolution {
        repo,
        reference,
        resolved_catalog,
    })))
}
