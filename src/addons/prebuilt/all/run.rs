use crate::addons::catalog;
use crate::addons::model::AddonKind;
use crate::addons::report::InstallReport;

use super::prepare::prepare_entries;
use super::retry::retry_indices;
use super::summary::build_report;
use super::worker::{prebuilt_worker_limit, run_prebuilt_sequential, run_prebuilt_wave};

/// Installs every catalog addon from its prebuilt artifact.
///
/// Addons that already exist are skipped unless `force` is set. Addons without
/// an artifact for this platform are reported instead of falling back to a
/// source build, so `--all` never invokes a compiler.
///
/// Jobs run concurrently with a bounded worker pool. Each job captures its
/// output per thread; once every job finishes, output is replayed in catalog
/// order so the terminal stays sequential and deterministic. A failing job
/// never cancels the others, and transient failures get one retry at the end.
pub fn install_all(
    kind: AddonKind,
    force: bool,
    sequential: bool,
) -> Result<InstallReport, String> {
    let entries = catalog::all(kind)?;
    let (mut results, pending) = prepare_entries(kind, &entries, force);

    if sequential {
        run_prebuilt_sequential(kind, &entries, &mut results, &pending);
        let retry = retry_indices(&results, &pending);
        if !retry.is_empty() {
            run_prebuilt_sequential(kind, &entries, &mut results, &retry);
        }
    } else {
        let workers = prebuilt_worker_limit();
        run_prebuilt_wave(kind, &entries, &mut results, &pending, workers);
        let retry = retry_indices(&results, &pending);
        if !retry.is_empty() {
            run_prebuilt_wave(
                kind,
                &entries,
                &mut results,
                &retry,
                workers.min(retry.len()),
            );
        }
    }

    Ok(build_report(&entries, &mut results))
}
