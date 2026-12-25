use crate::addons::catalog;
use crate::addons::model::AddonKind;
use crate::addons::receipt;
use crate::addons::report::{InstallReport, SkippedAddon};
use crate::runtime;

/// Maximum concurrent source builds during `install --all --source`.
const SOURCE_JOB_LIMIT: usize = 4;

#[derive(Debug)]
enum JobOutcome {
    Installed,
    AlreadyInstalled,
    Failed(String),
}

#[derive(Debug)]
struct JobResult {
    outcome: JobOutcome,
    logs: Vec<runtime::CapturedOutput>,
}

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

    if sequential {
        run_source_sequential(kind, &entries, &mut results, &pending, json);
        let retry: Vec<usize> = pending
            .iter()
            .copied()
            .filter(|index| {
                matches!(
                    results[*index].as_ref().map(|result| &result.outcome),
                    Some(JobOutcome::Failed(err)) if is_transient_error(err)
                )
            })
            .collect();
        if !retry.is_empty() {
            run_source_sequential(kind, &entries, &mut results, &retry, json);
        }
    } else {
        let workers = source_worker_limit();
        run_source_wave(kind, &entries, &mut results, &pending, workers, json);

        let retry: Vec<usize> = pending
            .iter()
            .copied()
            .filter(|index| {
                matches!(
                    results[*index].as_ref().map(|result| &result.outcome),
                    Some(JobOutcome::Failed(err)) if is_transient_error(err)
                )
            })
            .collect();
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

    Ok(report)
}

fn source_worker_limit() -> usize {
    std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(2)
        .clamp(1, SOURCE_JOB_LIMIT)
}

fn run_source_sequential(
    kind: AddonKind,
    entries: &[catalog::CatalogEntry],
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

fn run_source_wave(
    kind: AddonKind,
    entries: &[catalog::CatalogEntry],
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

fn install_source_entry(kind: AddonKind, entry: &catalog::CatalogEntry, json: bool) -> JobOutcome {
    let name = entry.install_name();
    match install_one(
        kind,
        name,
        entry.repo.as_deref(),
        None,
        entry.reference.as_deref(),
    ) {
        Ok(()) => {
            if let Err(err) = receipt::record(
                kind,
                name,
                receipt::RecordInfo {
                    source: "catalog",
                    repo: entry.repo.as_deref(),
                    source_path: entry.path.as_deref(),
                    reference: None,
                    catalog: Some(entry),
                    method: receipt::InstallMethod::Source,
                },
            ) {
                runtime::warn(format!(
                    "Installed {} '{}' but the install receipt could not be written: {}",
                    kind.label(),
                    name,
                    err
                ));
            }
            if !json {
                runtime::info(format!("Installed {} '{}'.", kind.label(), name));
            }
            JobOutcome::Installed
        }
        Err(err) => {
            if !json {
                runtime::warn(format!(
                    "Failed to install {} '{}': {}",
                    kind.label(),
                    name,
                    err
                ));
            }
            JobOutcome::Failed(err)
        }
    }
}

fn is_transient_error(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    let permanent_status = [
        "http 400",
        "http 401",
        "http 403",
        "http 404",
        "status: 400",
        "status: 401",
        "status: 403",
        "status: 404",
        "not found in repository",
    ];
    if permanent_status.iter().any(|needle| lower.contains(needle)) {
        return false;
    }
    let transient = [
        "http 5",
        "http 429",
        "status: 5",
        "status: 429",
        "failed to clone",
        "failed to fetch",
        "failed to download",
        "failed to read",
        "timed out",
        "timeout",
        "connection",
        "temporarily",
        "reset by peer",
        "dns error",
    ];
    transient.iter().any(|needle| lower.contains(needle))
}

fn run_parallel_jobs<T, R>(
    items: &[T],
    workers: usize,
    f: impl Fn(usize, &T) -> R + Sync,
) -> Vec<(usize, R)>
where
    T: Sync,
    R: Send,
{
    use std::sync::atomic::{AtomicUsize, Ordering};

    if items.is_empty() {
        return Vec::new();
    }
    let worker_count = workers.max(1).min(items.len());
    let next = AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let tx = tx.clone();
            let next = &next;
            let f = &f;
            scope.spawn(move || {
                loop {
                    let position = next.fetch_add(1, Ordering::Relaxed);
                    if position >= items.len() {
                        break;
                    }
                    let result = f(position, &items[position]);
                    if tx.send((position, result)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
    });
    let mut collected = Vec::with_capacity(items.len());
    while let Ok(item) = rx.recv() {
        collected.push(item);
    }
    collected.sort_by_key(|(position, _)| *position);
    collected
}

pub(super) fn install_one(
    kind: AddonKind,
    source: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    match kind {
        AddonKind::Plugin => crate::plugins::install_plugin(source, repo, sha256, reference),
        AddonKind::Effect => crate::effects::install_effect(source, repo, sha256, reference),
        AddonKind::Extension => {
            crate::extensions::install_extension(source, repo, sha256, reference)
        }
        AddonKind::Command => crate::commands::install_command(source, repo, sha256, reference),
        AddonKind::Layer => crate::layers::install_layer(source, repo, sha256),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    // Parallel source jobs overlap, keep catalog order and isolate failures.
    #[test]
    fn parallel_jobs_run_concurrently_and_preserve_order() {
        let items = vec![0usize, 1, 2, 3, 4, 5];
        let active = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        let results = run_parallel_jobs(&items, 3, |_, &item| {
            let now = active.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(25));
            active.fetch_sub(1, Ordering::SeqCst);
            if item == 2 {
                Err(format!("failed {}", item))
            } else {
                Ok(item * 10)
            }
        });

        assert!(peak.load(Ordering::SeqCst) >= 2, "jobs did not overlap");
        assert_eq!(
            results,
            vec![
                (0, Ok(0)),
                (1, Ok(10)),
                (2, Err("failed 2".to_string())),
                (3, Ok(30)),
                (4, Ok(40)),
                (5, Ok(50)),
            ]
        );
    }

    // Network-like source failures are retried; compile errors are not.
    #[test]
    fn classifies_transient_source_errors() {
        assert!(is_transient_error("Failed to clone plugin repository"));
        assert!(is_transient_error(
            "Failed to fetch 'https://example.com': HTTP 500"
        ));
        assert!(!is_transient_error("Cargo build failed"));
        assert!(!is_transient_error("No Cargo.toml found"));
    }
}
