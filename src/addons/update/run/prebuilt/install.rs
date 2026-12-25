use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::addons::prebuilt::PrebuiltArtifact;
use crate::addons::receipt::{self, InstallMethod, InstallReceipt};
use crate::addons::update::receipt_helpers::title;
use crate::addons::update::rollback::rollback;
use crate::runtime;

use super::super::origin::prebuilt_origin;
use super::super::status::TargetStatus;

pub(super) fn install_resolved(
    kind: AddonKind,
    target: &str,
    artifact: &PrebuiltArtifact,
    receipt: Option<&InstallReceipt>,
    entry: &CatalogEntry,
    from: &str,
    to: &str,
) -> TargetStatus {
    match crate::addons::prebuilt::install_artifact(kind, target, artifact, None) {
        Ok(()) => {
            let origin = prebuilt_origin(receipt, entry);
            if let Err(err) = receipt::record(
                kind,
                target,
                receipt::RecordInfo {
                    source: origin.source,
                    repo: origin.repo.as_deref(),
                    source_path: origin.path.as_deref(),
                    reference: origin.reference.as_deref(),
                    catalog: Some(entry),
                    method: InstallMethod::Prebuilt,
                },
            ) {
                let restored = match rollback(kind, target) {
                    Ok(()) => "Restored the previous installation.".to_string(),
                    Err(rollback_err) => format!("Rollback also failed: {rollback_err}"),
                };
                eprintln!(
                    "{} '{}' prebuilt update failed: could not write the \
                     install receipt: {}. {}",
                    title(kind),
                    target,
                    err,
                    restored
                );
                return TargetStatus::Failed;
            }
            runtime::info(format!(
                "Updated {} '{}' from prebuilt artifact ({} -> {}).",
                kind.label(),
                target,
                from,
                to
            ));
            TargetStatus::Available
        }
        Err(err) => {
            let _ = rollback(kind, target);
            eprintln!(
                "{} '{}' prebuilt update failed: {}. Keeping the previous \
                 installation; use --source to rebuild from source.",
                title(kind),
                target,
                err
            );
            TargetStatus::Failed
        }
    }
}
