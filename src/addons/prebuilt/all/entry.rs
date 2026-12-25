use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;

use super::super::install::install;
use super::super::resolve::resolve;
use super::state::JobOutcome;

pub(super) fn install_prebuilt_entry(kind: AddonKind, entry: &CatalogEntry) -> JobOutcome {
    let name = entry.install_name();
    match resolve(kind, entry) {
        Ok(Some(artifact)) => match install(kind, name, entry, &artifact, None) {
            Ok(()) => JobOutcome::Installed,
            Err(err) => JobOutcome::Failed(err),
        },
        Ok(None) => JobOutcome::NoArtifact,
        Err(err) => JobOutcome::Failed(err),
    }
}
