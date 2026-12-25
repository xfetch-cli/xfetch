use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::runtime;

use super::job::{JobOutcome, JobResult};

pub(super) fn prepare_jobs(
    kind: AddonKind,
    entries: &[CatalogEntry],
    force: bool,
    json: bool,
    results: &mut [Option<JobResult>],
) -> Vec<usize> {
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
            let logs = if json {
                Vec::new()
            } else {
                let ((), logs) = runtime::capture_output(|| {
                    runtime::info(format!(
                        "Skipping {} '{}' (already installed).",
                        kind.label(),
                        name
                    ));
                });
                logs
            };
            results[index] = Some(JobResult {
                outcome: JobOutcome::AlreadyInstalled,
                logs,
            });
            continue;
        }
        pending.push(index);
    }
    pending
}
