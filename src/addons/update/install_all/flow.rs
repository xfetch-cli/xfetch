use crate::addons::catalog;
use crate::addons::model::AddonKind;
use crate::addons::report::InstallReport;

use super::job::JobResult;
use super::parallel::source_worker_limit;
use super::prepare::prepare_jobs;
use super::report::build_report;
use super::retry::retry_indices;
use super::source::{run_source_sequential, run_source_wave};

/// Installs every addon advertised by the catalog, skipping installed ones
/// unless `force` is set.
///
/// A failure installing one addon never aborts the rest of the run: the error
/// is recorded in the report and the loop continues with the next addon. The
/// caller prints the final installed/not-installed summary.
///
/// Source jobs run concurrently with a bounded worker pool. Output is captured
/// per job and replayed in catalog order after the pool finishes, so the
/// terminal stays sequential. Transient failures get one retry at the end.
pub fn install_all(
    kind: AddonKind,
    force: bool,
    json: bool,
    sequential: bool,
) -> Result<InstallReport, String> {
    let entries = catalog::all(kind)?;
    let mut results: Vec<Option<JobResult>> = entries.iter().map(|_| None).collect();
    let pending = prepare_jobs(kind, &entries, force, json, &mut results);

    if sequential {
        run_source_sequential(kind, &entries, &mut results, &pending, json);
        let retry = retry_indices(&results, &pending);
        if !retry.is_empty() {
            run_source_sequential(kind, &entries, &mut results, &retry, json);
        }
    } else {
        let workers = source_worker_limit();
        run_source_wave(kind, &entries, &mut results, &pending, workers, json);
        let retry = retry_indices(&results, &pending);
        if !retry.is_empty() {
            run_source_wave(
                kind,
                &entries,
                &mut results,
                &retry,
                workers.min(retry.len()),
                json,
            );
        }
    }

    Ok(build_report(&entries, &mut results))
}
