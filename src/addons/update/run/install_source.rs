use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::addons::receipt::{self, InstallReceipt};
use crate::addons::update::receipt_helpers::title;
use crate::addons::update::rollback::{backup_installed, rollback};
use crate::runtime;

use super::resolve::resolve_source;
use super::status::TargetStatus;

pub(super) fn install_from_source(
    kind: AddonKind,
    target: &str,
    entry: Option<&CatalogEntry>,
    receipt: Option<&InstallReceipt>,
    from: &str,
    to: &str,
) -> Result<TargetStatus, String> {
    let source = match resolve_source(kind, target, receipt, entry) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("{} '{}' skipped: {}", title(kind), target, err);
            return Ok(TargetStatus::Failed);
        }
    };

    backup_installed(kind, target)?;
    if let Err(err) = source.install(kind, target) {
        let _ = rollback(kind, target);
        eprintln!(
            "{} '{}' update failed: {}. Keeping the previous installation.",
            title(kind),
            target,
            err
        );
        return Ok(TargetStatus::Failed);
    }

    if let Err(err) = receipt::record(
        kind,
        target,
        receipt::RecordInfo {
            source: source.label(),
            repo: source.repo(),
            source_path: source.path(),
            reference: source.reference(),
            catalog: entry,
            method: source.method(),
        },
    ) {
        let restored = match rollback(kind, target) {
            Ok(()) => "Restored the previous installation.".to_string(),
            Err(rollback_err) => format!("Rollback also failed: {rollback_err}"),
        };
        eprintln!(
            "{} '{}' update failed: could not write the install receipt: {}. {}",
            title(kind),
            target,
            err,
            restored
        );
        return Ok(TargetStatus::Failed);
    }
    runtime::info(format!(
        "Updated {} '{}' ({} -> {}).",
        kind.label(),
        target,
        from,
        to
    ));
    Ok(TargetStatus::Available)
}
