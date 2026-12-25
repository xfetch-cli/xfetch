use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::addons::receipt::InstallReceipt;
use crate::addons::update::receipt_helpers::title;
use crate::addons::update::rollback::backup_installed;

use super::super::status::TargetStatus;
use super::install::install_resolved;

pub(crate) fn try_prebuilt(
    kind: AddonKind,
    target: &str,
    entry: Option<&CatalogEntry>,
    receipt: Option<&InstallReceipt>,
    strict_prebuilt: bool,
    from: &str,
    to: &str,
) -> Result<Option<TargetStatus>, String> {
    let Some(entry) = entry else {
        if strict_prebuilt {
            eprintln!(
                "{} '{}' is not in the catalog; cannot install a prebuilt artifact. \
                 Keeping the previous installation; use --source to rebuild from source.",
                title(kind),
                target
            );
            return Ok(Some(TargetStatus::Failed));
        }
        return Ok(None);
    };
    match crate::addons::prebuilt::resolve(kind, entry) {
        Ok(Some(artifact)) => {
            backup_installed(kind, target)?;
            Ok(Some(install_resolved(
                kind, target, &artifact, receipt, entry, from, to,
            )))
        }
        Ok(None) => {
            if strict_prebuilt {
                eprintln!(
                    "{} '{}' has no published prebuilt artifact for this platform. \
                     Keeping the previous installation; use --source to rebuild \
                     from source.",
                    title(kind),
                    target
                );
                return Ok(Some(TargetStatus::Failed));
            }
            Ok(None)
        }
        Err(err) => {
            eprintln!(
                "{} '{}' prebuilt lookup failed: {}. Keeping the previous \
                 installation; use --source to rebuild from source.",
                title(kind),
                target,
                err
            );
            Ok(Some(TargetStatus::Failed))
        }
    }
}
