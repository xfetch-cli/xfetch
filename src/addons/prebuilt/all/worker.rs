use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;

use super::entry::install_prebuilt_entry;
use super::parallel::run_parallel_jobs;
use super::state::{JobOutcome, JobResult, PREBUILT_JOB_LIMIT};

pub(super) fn prebuilt_worker_limit() -> usize {
    std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(4)
        .clamp(2, PREBUILT_JOB_LIMIT)
}

pub(super) fn run_prebuilt_sequential(
    kind: AddonKind,
    entries: &[CatalogEntry],
    results: &mut [Option<JobResult>],
    indices: &[usize],
) {
    for &index in indices {
        let outcome = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            install_prebuilt_entry(kind, &entries[index])
        })) {
            Ok(outcome) => outcome,
            Err(_) => {
                JobOutcome::Failed("internal panic while installing prebuilt addon".to_string())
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

pub(super) fn run_prebuilt_wave(
    kind: AddonKind,
    entries: &[CatalogEntry],
    results: &mut [Option<JobResult>],
    indices: &[usize],
    workers: usize,
) {
    if indices.is_empty() {
        return;
    }
    let jobs = run_parallel_jobs(indices, workers, |_, &index| {
        let entry = &entries[index];
        let captured = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            crate::runtime::capture_output(|| install_prebuilt_entry(kind, entry))
        }));
        match captured {
            Ok((outcome, logs)) => JobResult { outcome, logs },
            Err(_) => JobResult {
                outcome: JobOutcome::Failed(
                    "internal panic while installing prebuilt addon".to_string(),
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
