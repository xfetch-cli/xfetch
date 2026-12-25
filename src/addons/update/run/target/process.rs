use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::addons::receipt::InstallReceipt;
use crate::addons::update::receipt_helpers::{
    installed_manifest_version, is_newer, meets_min_core, title,
};
use crate::runtime;

use super::super::install_source::install_from_source;
use super::super::method::planned_method;
use super::super::options::UpdateOptions;
use super::super::prebuilt;
use super::super::status::TargetStatus;
use super::policy::install_policy;

pub(crate) fn process_target(
    kind: AddonKind,
    target: &str,
    entry: Option<&CatalogEntry>,
    options: &UpdateOptions,
) -> Result<TargetStatus, String> {
    let receipt = InstallReceipt::load(kind, target);
    let installed_version = receipt
        .as_ref()
        .and_then(|receipt| receipt.version.clone())
        .or_else(|| installed_manifest_version(kind, target));
    let available_version = entry.and_then(|entry| entry.version.as_deref());
    if !options.force && !is_newer(installed_version.as_deref(), available_version) {
        runtime::info(format!(
            "{} '{}' is up to date ({}).",
            title(kind),
            target,
            installed_version.as_deref().unwrap_or("unknown")
        ));
        return Ok(TargetStatus::Unavailable);
    }
    if let Some(entry) = entry
        && !meets_min_core(entry)
    {
        runtime::info(format!(
            "{} '{}' requires xfetch {}, skipping.",
            title(kind),
            target,
            entry.min_xfetch_version.as_deref().unwrap_or("?")
        ));
        return Ok(TargetStatus::Unavailable);
    }
    let from = installed_version.as_deref().unwrap_or("unknown");
    let to = available_version.unwrap_or("unknown");
    if options.check {
        runtime::info(format!(
            "{} '{}': {} -> {} ({})",
            title(kind),
            target,
            from,
            to,
            planned_method(receipt.as_ref(), entry, options)
        ));
        return Ok(TargetStatus::Available);
    }
    if receipt.is_none() && !options.force {
        eprintln!(
            "{} '{}' has no install receipt; re-run with --force to rebuild it.",
            title(kind),
            target
        );
        return Ok(TargetStatus::Available);
    }

    let policy = install_policy(receipt.as_ref(), options);
    if policy.allow_prebuilt
        && let Some(status) = prebuilt::try_prebuilt(
            kind,
            target,
            entry,
            receipt.as_ref(),
            policy.strict_prebuilt,
            from,
            to,
        )?
    {
        return Ok(status);
    }

    install_from_source(kind, target, entry, receipt.as_ref(), from, to)
}
