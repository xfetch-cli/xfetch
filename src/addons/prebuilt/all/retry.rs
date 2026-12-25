use super::state::{JobOutcome, JobResult};

pub(super) fn retry_indices(results: &[Option<JobResult>], pending: &[usize]) -> Vec<usize> {
    pending
        .iter()
        .copied()
        .filter(|index| {
            matches!(
                results[*index].as_ref().map(|result| &result.outcome),
                Some(JobOutcome::Failed(err)) if is_transient_error(err)
            )
        })
        .collect()
}

pub(crate) fn is_transient_error(error: &str) -> bool {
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
        "invalid manifest",
        "invalid artifact index",
    ];
    if permanent_status.iter().any(|needle| lower.contains(needle)) {
        return false;
    }
    let transient = [
        "http 5",
        "http 429",
        "status: 5",
        "status: 429",
        "timed out",
        "timeout",
        "connection",
        "temporarily",
        "reset by peer",
        "dns error",
        "failed to download",
        "failed to fetch",
        "failed to read",
    ];
    transient.iter().any(|needle| lower.contains(needle))
}
