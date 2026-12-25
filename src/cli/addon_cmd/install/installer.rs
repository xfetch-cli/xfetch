use crate::addons;
use crate::addons::install::infer_name;
use crate::addons::model::AddonKind;
use crate::effects::install_effect;
use crate::error::XFetchError;
use crate::extensions::install_extension;
use crate::plugins::install_plugin;

use super::request::AddonInstallRequest;

pub(crate) fn install_selected(
    kind: AddonKind,
    path: &str,
    direct: bool,
    request: &AddonInstallRequest,
    reference: Option<&str>,
) -> Result<String, XFetchError> {
    if direct {
        if request.repo.is_some() {
            return Err(XFetchError::Usage(
                "--name/--manifest apply to direct guest artifacts or URLs; omit --repo"
                    .to_string(),
            ));
        }
        return addons::install::install_direct(
            kind,
            path,
            request.sha256.as_deref(),
            request.name.as_deref(),
            request.manifest.as_deref(),
        )
        .map_err(XFetchError::Addon);
    }
    match kind {
        AddonKind::Plugin => install_plugin(
            path,
            request.repo.as_deref(),
            request.sha256.as_deref(),
            reference,
        ),
        AddonKind::Effect => install_effect(
            path,
            request.repo.as_deref(),
            request.sha256.as_deref(),
            reference,
        ),
        AddonKind::Extension => install_extension(
            path,
            request.repo.as_deref(),
            request.sha256.as_deref(),
            reference,
        ),
        AddonKind::Command => crate::commands::install_command(
            path,
            request.repo.as_deref(),
            request.sha256.as_deref(),
            reference,
        ),
        AddonKind::Layer => {
            crate::layers::install_layer(path, request.repo.as_deref(), request.sha256.as_deref())
        }
    }
    .map_err(XFetchError::Addon)?;
    infer_name(kind, path, None).map_err(XFetchError::Addon)
}
