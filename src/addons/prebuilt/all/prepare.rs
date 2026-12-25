use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;

use super::state::{JobOutcome, JobResult};

pub(super) fn prepare_entries(
    kind: AddonKind,
    entries: &[CatalogEntry],
    force: bool,
) -> (Vec<Option<JobResult>>, Vec<usize>) {
    let mut results: Vec<Option<JobResult>> = entries.iter().map(|_| None).collect();
    let mut pending = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for (index, entry) in entries.iter().enumerate() {
        let name = entry.install_name().to_string();
        if let Err(err) = crate::install_support::validate_guest_name(&name) {
            results[index] = Some(JobResult {
                outcome: JobOutcome::Failed(format!("invalid addon name: {}", err)),
                logs: Vec::new(),
            });
            continue;
        }
        if !seen.insert(name.clone()) {
            results[index] = Some(JobResult {
                outcome: JobOutcome::Failed(format!("duplicate addon name '{}' in catalog", name)),
                logs: Vec::new(),
            });
            continue;
        }
        if !force && kind.installed_path(&name).is_some() {
            results[index] = Some(JobResult {
                outcome: JobOutcome::AlreadyInstalled,
                logs: Vec::new(),
            });
            continue;
        }
        pending.push(index);
    }
    (results, pending)
}
