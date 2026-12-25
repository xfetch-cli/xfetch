use crate::addons;
use crate::addons::model::AddonKind;
use crate::cli::addon_cmd::source::is_url;
use crate::error::XFetchError;
use crate::runtime;

use super::report::print_all_report;
use super::request::AddonInstallRequest;

pub(crate) fn handle_all_and_offline(
    kind: AddonKind,
    request: &AddonInstallRequest,
    json: bool,
) -> Result<bool, XFetchError> {
    if runtime::offline()
        && (request.all
            || request.repo.is_some()
            || request
                .path
                .as_deref()
                .is_some_and(|value| is_url(value) || !std::path::Path::new(value).exists()))
    {
        return Err(XFetchError::Network(
            "network access is disabled by --offline".to_string(),
        ));
    }
    if !request.all {
        return Ok(false);
    }
    if request.repo.is_some() {
        return Err(XFetchError::Usage(
            "--all cannot be combined with --repo; set the family catalog index or install \
             addons individually"
                .to_string(),
        ));
    }
    if request.path.is_some()
        || request.name.is_some()
        || request.manifest.is_some()
        || request.sha256.is_some()
    {
        return Err(XFetchError::Usage(
            "--all cannot be combined with a path, --name, --manifest or --sha256".to_string(),
        ));
    }
    if request.source {
        let report = addons::update::install_all(kind, request.force, json, request.sequential)
            .map_err(XFetchError::Addon)?;
        print_all_report(kind, &report, json, false)?;
        return Ok(true);
    }
    let report = addons::prebuilt::install_all(kind, request.force, request.sequential)
        .map_err(XFetchError::Addon)?;
    print_all_report(kind, &report, json, true)?;
    Ok(true)
}
