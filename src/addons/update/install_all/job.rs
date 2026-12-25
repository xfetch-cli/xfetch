use crate::runtime;

/// Maximum concurrent source builds during `install --all --source`.
pub(super) const SOURCE_JOB_LIMIT: usize = 4;

#[derive(Debug)]
pub(super) enum JobOutcome {
    Installed,
    AlreadyInstalled,
    Failed(String),
}

#[derive(Debug)]
pub(super) struct JobResult {
    pub(super) outcome: JobOutcome,
    pub(super) logs: Vec<runtime::CapturedOutput>,
}
