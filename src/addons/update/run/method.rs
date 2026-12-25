use crate::addons::catalog::CatalogEntry;
use crate::addons::receipt::{InstallMethod, InstallReceipt};

use super::options::UpdateOptions;

pub(super) fn planned_method(
    receipt: Option<&InstallReceipt>,
    entry: Option<&CatalogEntry>,
    options: &UpdateOptions,
) -> &'static str {
    if options.source {
        return InstallMethod::Source.as_str();
    }
    if options.prebuilt {
        return InstallMethod::Prebuilt.as_str();
    }
    if let Some(method) = receipt.and_then(|receipt| receipt.method) {
        return method.as_str();
    }
    match receipt.map(|receipt| receipt.source.as_str()) {
        Some("url") => InstallMethod::Prebuilt.as_str(),
        Some("local") => InstallMethod::Source.as_str(),
        _ if entry.is_some() => "auto",
        _ => InstallMethod::Source.as_str(),
    }
}
