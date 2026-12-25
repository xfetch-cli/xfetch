/// Maximum concurrent prebuilt addon downloads during `install --all`.
pub(super) const PREBUILT_JOB_LIMIT: usize = 8;

#[derive(Debug)]
pub(super) enum JobOutcome {
    Installed,
    AlreadyInstalled,
    NoArtifact,
    Failed(String),
}

#[derive(Debug)]
pub(super) struct JobResult {
    pub(super) outcome: JobOutcome,
    pub(super) logs: Vec<crate::runtime::CapturedOutput>,
}
