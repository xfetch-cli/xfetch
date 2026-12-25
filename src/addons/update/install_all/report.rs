use crate::addons::catalog::CatalogEntry;
use crate::addons::report::{InstallReport, SkippedAddon};
use crate::runtime;

use super::job::{JobOutcome, JobResult};

pub(super) fn build_report(
    entries: &[CatalogEntry],
    results: &mut [Option<JobResult>],
) -> InstallReport {
    let mut report = InstallReport::default();
    for (index, entry) in entries.iter().enumerate() {
        let Some(result) = results[index].take() else {
            continue;
        };
        runtime::replay_output(&result.logs);
        let name = entry.install_name().to_string();
        match result.outcome {
            JobOutcome::Installed => report.installed.push(name),
            JobOutcome::AlreadyInstalled => {
                report.skipped.push(SkippedAddon::already_installed(name))
            }
            JobOutcome::Failed(err) => report.skipped.push(SkippedAddon::new(name, err)),
        }
    }
    report
}
