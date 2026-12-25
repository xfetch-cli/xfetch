use crate::addons;
use crate::addons::model::AddonKind;
use crate::cli::addon_cmd::source::is_url;
use crate::error::XFetchError;
use crate::runtime;

use super::prebuilt::install_prebuilt_catalog;

#[allow(clippy::too_many_arguments)]
pub(crate) fn try_catalog_prebuilt(
    kind: AddonKind,
    path: &str,
    direct: bool,
    repo: Option<&str>,
    prebuilt: bool,
    source: bool,
    sha256: Option<&str>,
    json: bool,
    reference: &mut Option<String>,
) -> Result<bool, XFetchError> {
    let catalog_name =
        !direct && repo.is_none() && !is_url(path) && !std::path::Path::new(path).exists();
    if source || !catalog_name || kind == AddonKind::Layer {
        return Ok(false);
    }
    match addons::catalog::find(kind, path) {
        Ok(Some(entry)) => {
            *reference = entry.reference.clone();
            match addons::prebuilt::resolve(kind, &entry) {
                Ok(Some(artifact)) => {
                    install_prebuilt_catalog(kind, path, &entry, &artifact, sha256, json)?;
                    Ok(true)
                }
                Ok(None) if prebuilt => Err(XFetchError::Addon(format!(
                    "No prebuilt {} artifact is published for '{}' on this platform. \
                     Run without --prebuilt to build from source.",
                    kind.label(),
                    path
                ))),
                Ok(None) => Ok(false),
                Err(err) if prebuilt => Err(XFetchError::Addon(err)),
                Err(err) => {
                    runtime::warn(format!(
                        "Prebuilt {} lookup failed: {}. Building from source.",
                        kind.label(),
                        err
                    ));
                    Ok(false)
                }
            }
        }
        Ok(None) if prebuilt => Err(XFetchError::Addon(format!(
            "{} '{}' is not in the catalog; --prebuilt needs a catalog name.",
            kind.label(),
            path
        ))),
        Ok(None) => Ok(false),
        Err(err) if prebuilt => Err(XFetchError::Network(err)),
        Err(err) => {
            runtime::warn(format!(
                "Catalog lookup failed: {}. Building from source.",
                err
            ));
            Ok(false)
        }
    }
}
