use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::runtime;

use super::install_entry::install_source_entry;
use super::job::{JobOutcome, JobResult};
use super::parallel::run_parallel_jobs;

pub(super) fn run_source_sequential(
    kind: AddonKind,
    entries: &[CatalogEntry],
    results: &mut [Option<JobResult>],
    indices: &[usize],
    json: bool,
) {
    for &index in indices {
        let outcome = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            install_source_entry(kind, &entries[index], json)
        })) {
            Ok(outcome) => outcome,
            Err(_) => {
                JobOutcome::Failed("internal panic while installing addon from source".to_string())
            }
        };
        let result = JobResult {
            outcome,
            logs: Vec::new(),
        };
        match results[index].as_mut() {
            Some(existing) => {
                existing.logs.extend(result.logs);
                existing.outcome = result.outcome;
            }
            None => results[index] = Some(result),
        }
    }
}

pub(super) fn run_source_wave(
    kind: AddonKind,
    entries: &[CatalogEntry],
    results: &mut [Option<JobResult>],
    indices: &[usize],
    workers: usize,
    json: bool,
) {
    if indices.is_empty() {
        return;
    }
    let jobs = run_parallel_jobs(indices, workers, |_, &index| {
        let entry = &entries[index];
        let captured = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            runtime::capture_output(|| install_source_entry(kind, entry, json))
        }));
        match captured {
            Ok((outcome, logs)) => JobResult { outcome, logs },
            Err(_) => JobResult {
                outcome: JobOutcome::Failed(
                    "internal panic while installing addon from source".to_string(),
                ),
                logs: Vec::new(),
            },
        }
    });
    for (position, result) in jobs {
        let index = indices[position];
        match results[index].as_mut() {
            Some(existing) => {
                existing.logs.extend(result.logs);
                existing.outcome = result.outcome;
            }
            None => results[index] = Some(result),
        }
    }
}
