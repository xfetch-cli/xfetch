use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::addons::receipt;
use crate::runtime;

use super::install_one;
use super::job::JobOutcome;

pub(super) fn install_source_entry(
    kind: AddonKind,
    entry: &CatalogEntry,
    json: bool,
) -> JobOutcome {
    let name = entry.install_name();
    match install_one(
        kind,
        name,
        entry.repo.as_deref(),
        None,
        entry.reference.as_deref(),
    ) {
        Ok(()) => {
            if let Err(err) = receipt::record(
                kind,
                name,
                receipt::RecordInfo {
                    source: "catalog",
                    repo: entry.repo.as_deref(),
                    source_path: entry.path.as_deref(),
                    reference: None,
                    catalog: Some(entry),
                    method: receipt::InstallMethod::Source,
                },
            ) {
                runtime::warn(format!(
                    "Installed {} '{}' but the install receipt could not be written: {}",
                    kind.label(),
                    name,
                    err
                ));
            }
            if !json {
                runtime::info(format!("Installed {} '{}'.", kind.label(), name));
            }
            JobOutcome::Installed
        }
        Err(err) => {
            if !json {
                runtime::warn(format!(
                    "Failed to install {} '{}': {}",
                    kind.label(),
                    name,
                    err
                ));
            }
            JobOutcome::Failed(err)
        }
    }
}
